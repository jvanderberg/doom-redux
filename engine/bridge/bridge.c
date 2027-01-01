// Bridge: platform layer for the vendored engine plus world snapshots for the renderer.
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "bridge.h"
#include "d_event.h"
#include "d_loop.h"
#include "d_main.h"
#include "doomgeneric.h"
#include "doomstat.h"
#include "g_game.h"
#include "i_sound.h"
#include "i_swap.h"
#include "i_system.h"
#include "i_video.h"
#include "m_argv.h"
#include "m_config.h"
#include "m_menu.h"
#include "m_misc.h"
#include "p_local.h"
#include "r_local.h"
#include "r_sky.h"
#include "v_video.h"
#include "w_wad.h"
#include "z_zone.h"

// ---------------------------------------------------------------- engine hooks
static unsigned char overlay_mask[SCREENWIDTH * SCREENHEIGHT];
unsigned char *dr_overlay_mask = overlay_mask;
int dr_aim_slope = 0;
int dr_level_serial = 0;
const char *dr_config_dir = ".";
static unsigned char palette_rgb[768];

void DR_ClearMask(int count) { memset(overlay_mask, 0, count); }

void DR_MarkSpan(const unsigned char *dest, int count)
{
    long off = dest - I_VideoBuffer;
    if (off >= 0 && off + count <= SCREENWIDTH * SCREENHEIGHT)
        memset(overlay_mask + off, 1, count);
}

// Everything outside the 3D window is opaque 2D; inside it only what gets drawn.
void DR_BeginOverlay(void)
{
    int rows = (gamestate == GS_LEVEL && gametic) ? viewheight : 0;
    memset(overlay_mask, 0, rows * SCREENWIDTH);
    memset(overlay_mask + rows * SCREENWIDTH, 1, (SCREENHEIGHT - rows) * SCREENWIDTH);
}

// ---------------------------------------------------------------- platform layer
byte *I_VideoBuffer = NULL;
boolean screensaver_mode = false;
boolean screenvisible = true;
float mouse_acceleration = 1.0f;
int mouse_threshold = 10;
int usegamma = 0;
int usemouse = 1;
int vanilla_keyboard_mapping = 1;
int use_libsamplerate = 0;
float libsamplerate_scale = 1.0f;
pixel_t *DG_ScreenBuffer = NULL;
static uint32_t fake_ms = 1;

void I_InitGraphics(void)
{
    if (!I_VideoBuffer)
        I_VideoBuffer = calloc(1, SCREENWIDTH * SCREENHEIGHT);
}
void I_ShutdownGraphics(void) {}
void I_StartFrame(void) {}
void I_StartTic(void) {}
void I_UpdateNoBlit(void) {}
void I_FinishUpdate(void) {}
void I_ReadScreen(byte *scr) { memcpy(scr, I_VideoBuffer, SCREENWIDTH * SCREENHEIGHT); }
void I_SetPalette(byte *palette) { memcpy(palette_rgb, palette, 768); }
int I_GetPaletteIndex(int r, int g, int b)
{
    int best = 0, best_d = 1 << 30;
    for (int i = 0; i < 256; i++) {
        int dr = r - palette_rgb[i * 3], dg = g - palette_rgb[i * 3 + 1], db = b - palette_rgb[i * 3 + 2];
        int d = dr * dr + dg * dg + db * db;
        if (d < best_d) { best_d = d; best = i; }
    }
    return best;
}
void I_BeginRead(void) {}
void I_EndRead(void) {}
void I_SetWindowTitle(char *title) { (void) title; }
void I_GraphicsCheckCommandLine(void) {}
void I_SetGrabMouseCallback(grabmouse_callback_t func) { (void) func; }
void I_EnableLoadingDisk(void) {}
void I_BindVideoVariables(void) {}
void I_DisplayFPSDots(boolean dots_on) { (void) dots_on; }
void I_CheckIsScreensaver(void) {}
uint32_t DG_GetTicksMs(void) { return fake_ms; }
void DG_SleepMs(uint32_t ms) { fake_ms += ms; } // nothing in the engine really waits

// ---------------------------------------------------------------- sound effects -> Rust mixer
extern void dr_rs_start_sound(int channel, const unsigned char *data, int len, int vol, int sep);
extern void dr_rs_update_sound(int channel, int vol, int sep);
extern void dr_rs_stop_sound(int channel);
extern int dr_rs_sound_playing(int channel);

static snddevice_t sfx_devices[] = {SNDDEVICE_SB, SNDDEVICE_PAS, SNDDEVICE_GUS, SNDDEVICE_WAVEBLASTER,
                                    SNDDEVICE_SOUNDCANVAS, SNDDEVICE_AWE32};
static boolean SfxInit(boolean prefix) { (void) prefix; return true; }
static void SfxShutdown(void) {}
static int SfxLump(sfxinfo_t *sfx)
{
    char name[9];
    if (sfx->link)
        sfx = sfx->link;
    snprintf(name, sizeof name, "ds%s", sfx->name);
    return W_CheckNumForName(name) >= 0 ? W_GetNumForName(name) : W_GetNumForName("dspistol");
}
static void SfxUpdate(void) {}
static int SfxStart(sfxinfo_t *sfx, int channel, int vol, int sep)
{
    int lump = sfx->lumpnum, len = W_LumpLength(lump);
    dr_rs_start_sound(channel, W_CacheLumpNum(lump, PU_STATIC), len, vol, sep);
    W_ReleaseLumpNum(lump);
    return channel;
}
static boolean SfxPlaying(int channel) { return dr_rs_sound_playing(channel); }
sound_module_t DG_sound_module = {sfx_devices, arrlen(sfx_devices), SfxInit, SfxShutdown, SfxLump, SfxUpdate,
                                  dr_rs_update_sound, SfxStart, dr_rs_stop_sound, SfxPlaying, NULL};

// ---------------------------------------------------------------- host API
#define F(x) ((float) (x) / 65536.0f)
#define ANG(a) ((float) ((double) (a) * (M_PI / 2147483648.0)))

extern boolean singletics;
extern void D_DoomMain(void);
extern void D_Display(void);
extern int ST_FaceIndex(void);
extern void M_FindResponseFile(void);
extern int screenblocks;
extern unsigned int opl_sample_rate;

static sector_t *old_sectors;
static float *old_heights;
static int old_count;
static float old_view[4];
static int next_id = 1, view_serial = -1;

void dr_init(int argc, char **argv, const char *config_dir, int sample_rate)
{
    setvbuf(stdout, NULL, _IOLBF, 0); // keep logs useful if the process dies
    myargc = argc;
    myargv = argv;
    dr_config_dir = strdup(config_dir);
    opl_sample_rate = sample_rate;
    singletics = true;
    M_FindResponseFile();
    D_DoomMain();
    if (screenblocks < 10)
        screenblocks = 10;
}

static void RememberPositions(void)
{
    if (gamestate != GS_LEVEL || !sectors)
        return;
    for (thinker_t *t = thinkercap.next; t && t != &thinkercap; t = t->next)
        if (t->function.acp1 == (actionf_p1) P_MobjThinker) {
            mobj_t *m = (mobj_t *) t;
            m->dr_ox = m->x; m->dr_oy = m->y; m->dr_oz = m->z;
        }
    if (old_count != numsectors) {
        old_heights = realloc(old_heights, sizeof(float) * 2 * numsectors);
        old_count = numsectors;
    }
    old_sectors = sectors;
    for (int i = 0; i < numsectors; i++) {
        old_heights[i * 2] = F(sectors[i].floorheight);
        old_heights[i * 2 + 1] = F(sectors[i].ceilingheight);
    }
    player_t *p = &players[displayplayer];
    if (p->mo) {
        old_view[0] = F(p->mo->x); old_view[1] = F(p->mo->y); old_view[2] = F(p->viewz); old_view[3] = ANG(p->mo->angle);
        view_serial = dr_level_serial;
    }
}

// Advance the simulation by exactly one 1/35 s tic.
void dr_tic(float aim_slope)
{
    RememberPositions();
    dr_aim_slope = (int) (aim_slope * 65536.0f);
    fake_ms += 29;
    doomgeneric_Tick();
    D_Display();
}

extern int detailLevel;
// Gives the whole screen to the view, leaving the numbers to the renderer. The saved setting stays as it was.
void dr_wide_view(int on) { R_SetViewSize(on ? 11 : screenblocks, detailLevel); }

// Testing aid: put the player somewhere else, facing `angle` degrees.
void dr_teleport(float x, float y, float angle)
{
    mobj_t *mo = players[displayplayer].mo;
    if (gamestate != GS_LEVEL || !mo || !P_TeleportMove(mo, (fixed_t) (x * FRACUNIT), (fixed_t) (y * FRACUNIT)))
        return;
    mo->z = mo->floorz;
    mo->angle = (angle_t) (angle / 360.0f * 4294967296.0);
    mo->player->viewz = mo->z + mo->player->viewheight;
}

int dr_tour = TOUR_OFF;
extern boolean netdemo;

// Whether the first episode is the one the tour was written for: not another game's, not replaced by an add-on.
boolean DR_TourFits(void)
{
    char name[] = "E1M0";
    if (gamemission != doom || gameversion == exe_chex || W_CheckNumForName("FREEDOOM") >= 0)
        return false;
    for (name[3] = '1'; name[3] <= '9'; name[3]++) {
        int lump = W_CheckNumForName(name);
        if (lump < 0 || lumpinfo[lump].wad_file != lumpinfo[0].wad_file)
            return false;
    }
    return true;
}

// The word "Tour" in the menu's own lettering, put together from other entries: the T of "Read This!" and
// the rest from "Hey, not too rough." Null if those look different in this WAD.
patch_t *DR_TourLabel(void)
{
    static const struct { const char *from; int width, first, end; } parts[] = {
        {"M_RDTHIS", 121, 64, 80}, {"M_ROUGH", 248, 181, 197}, {"M_ROUGH", 248, 197, 213}, {"M_ROUGH", 248, 167, 181}};
    static byte store[4096];
    static patch_t *label;
    static boolean tried;
    if (tried)
        return label;
    tried = true;
    patch_t *out = (patch_t *) store;
    int width = 0;
    for (size_t i = 0; i < arrlen(parts); i++)
        width += parts[i].end - parts[i].first;
    size_t at = 8 + 4 * (size_t) width, column = 0;
    for (size_t i = 0; i < arrlen(parts); i++) {
        int lump = W_CheckNumForName((char *) parts[i].from);
        if (lump < 0)
            return NULL;
        const byte *data = W_CacheLumpNum(lump, PU_CACHE);
        const patch_t *in = (const patch_t *) data;
        if (SHORT(in->width) != parts[i].width)
            return NULL;
        for (int x = parts[i].first; x < parts[i].end; x++) {
            const byte *from = data + LONG(in->columnofs[x]), *end = from;
            while (*end != 0xff)
                end += end[1] + 4;
            size_t size = (size_t) (end + 1 - from);
            if (at + size > sizeof store)
                return NULL;
            out->columnofs[column++] = LONG((int) at);
            memcpy(store + at, from, size);
            at += size;
        }
    }
    out->width = SHORT((short) width);
    out->height = SHORT(16);
    return label = out;
}

// A visitor's pass: go to a place in any level of the episode, with no monsters there and no harm done.
void dr_visit(int map, float x, float y, float angle, const char *message)
{
    static char shown[80];
    player_t *p = &players[consoleplayer];
    if (gamestate != GS_LEVEL || gameepisode != 1 || gamemap != map || !p->mo || p->playerstate != PST_LIVE) {
        nomonsters = true;
        demoplayback = netdemo = netgame = deathmatch = respawnparm = fastparm = false;
        playeringame[1] = playeringame[2] = playeringame[3] = false;
        consoleplayer = 0;
        p = &players[0];
        G_InitNew(sk_medium, 1, map);
        gameaction = ga_nothing;
    }
    dr_tour = TOUR_ON;
    p->cheats |= CF_GODMODE;
    p->mo->momx = p->mo->momy = p->mo->momz = 0;
    dr_teleport(x, y, angle);
    M_StringCopy(shown, message, sizeof shown);
    p->message = shown;
}

void dr_key(int down, int key, int typed)
{
    event_t ev = {down ? ev_keydown : ev_keyup, key, down ? typed : 0, 0};
    D_PostEvent(&ev);
}

void dr_mouse(int buttons, int dx)
{
    event_t ev = {ev_mouse, buttons, dx, 0};
    D_PostEvent(&ev);
}

extern int mouseSensitivity;
int dr_mouse_sensitivity(void) { return mouseSensitivity; }
int dr_gamma(void) { return usegamma; }
void dr_quit(void) { I_Quit(); }
void dr_save_settings(void) { M_SaveDefaults(); }

int dr_want_mouse(void) { return gamestate == GS_LEVEL && !menuactive && !paused && !demoplayback; }

void dr_frame(DrFrame *f)
{
    memset(f, 0, sizeof *f);
    f->gamestate = gametic ? (int) gamestate : -1;
    f->menu = menuactive; f->paused = paused; f->automap = automapactive; f->in_demo = demoplayback;
    f->episode = gameepisode; f->map = gamemap; f->level_serial = dr_level_serial; f->leveltime = leveltime;
    f->view_height = viewheight; f->sky_texture = skytexture; f->sky_flat = skyflatnum;
    f->tour = dr_tour;
    if (gamestate != GS_LEVEL)
        return;
    f->num_sectors = numsectors; f->num_sides = numsides; f->num_lines = numlines;
    for (thinker_t *t = thinkercap.next; t != &thinkercap; t = t->next)
        if (t->function.acp1 == (actionf_p1) P_MobjThinker)
            f->num_mobjs++;
}

void dr_world(DrSector *se, DrSide *si, DrLine *li)
{
    boolean have_old = old_sectors == sectors && old_count == numsectors && view_serial == dr_level_serial;
    for (int i = 0; i < numsectors; i++) {
        sector_t *s = &sectors[i];
        float fl = F(s->floorheight), ce = F(s->ceilingheight);
        se[i] = (DrSector) {fl, ce, have_old ? old_heights[i * 2] : fl, have_old ? old_heights[i * 2 + 1] : ce,
                            s->floorpic == skyflatnum ? skyflatnum : flattranslation[s->floorpic],
                            s->ceilingpic == skyflatnum ? skyflatnum : flattranslation[s->ceilingpic],
                            s->lightlevel, s->special};
    }
    for (int i = 0; i < numsides; i++) {
        side_t *s = &sides[i];
        si[i] = (DrSide) {F(s->textureoffset), F(s->rowoffset), texturetranslation[s->toptexture],
                          texturetranslation[s->bottomtexture], texturetranslation[s->midtexture],
                          (int) (s->sector - sectors)};
    }
    for (int i = 0; i < numlines; i++) {
        line_t *l = &lines[i];
        li[i] = (DrLine) {F(l->v1->x), F(l->v1->y), F(l->v2->x), F(l->v2->y), l->flags,
                          {l->sidenum[0], l->backsector ? l->sidenum[1] : -1}, l->special};
    }
}

int dr_mobjs(DrMobj *out, int max)
{
    int n = 0;
    for (thinker_t *t = thinkercap.next; t != &thinkercap && n < max; t = t->next) {
        if (t->function.acp1 != (actionf_p1) P_MobjThinker)
            continue;
        mobj_t *m = (mobj_t *) t;
        float dx = F(m->x - m->dr_ox), dy = F(m->y - m->dr_oy);
        if (!m->dr_id || dx * dx + dy * dy > 100.0f * 100.0f) { // new, or teleported
            if (!m->dr_id)
                m->dr_id = next_id++;
            m->dr_ox = m->x; m->dr_oy = m->y; m->dr_oz = m->z;
        }
        out[n++] = (DrMobj) {F(m->x), F(m->y), F(m->z), F(m->dr_ox), F(m->dr_oy), F(m->dr_oz), ANG(m->angle),
                             F(m->radius), F(m->height), F(m->floorz), m->dr_id, m->type, m->sprite,
                             m->frame, m->flags, m->health, m->tics};
    }
    return n;
}

void dr_player(DrPlayer *o)
{
    player_t *p = &players[displayplayer];
    memset(o, 0, sizeof *o);
    if (gamestate != GS_LEVEL || !p->mo)
        return;
    o->x = F(p->mo->x); o->y = F(p->mo->y); o->z = F(p->viewz); o->angle = ANG(p->mo->angle);
    float dx = o->x - old_view[0], dy = o->y - old_view[1];
    boolean ok = view_serial == dr_level_serial && dx * dx + dy * dy < 100.0f * 100.0f;
    o->ox = ok ? old_view[0] : o->x; o->oy = ok ? old_view[1] : o->y;
    o->oz = ok ? old_view[2] : o->z; o->old_angle = ok ? old_view[3] : o->angle;
    o->mobj_id = p->mo->dr_id; o->health = p->health; o->damage = p->damagecount; o->bonus = p->bonuscount;
    o->extralight = p->extralight; o->fixedcolormap = p->fixedcolormap;
    o->invuln = p->powers[pw_invulnerability]; o->invis = p->powers[pw_invisibility];
    o->ironfeet = p->powers[pw_ironfeet]; o->infrared = p->powers[pw_infrared]; o->strength = p->powers[pw_strength];
    o->sector = (int) (p->mo->subsector->sector - sectors); o->dead = p->playerstate == PST_DEAD;
    for (int i = 0; i < 2; i++) {
        pspdef_t *s = &p->psprites[i];
        if (s->state)
            o->psprites[i] = (DrPsprite) {1, s->state->sprite, s->state->frame, F(s->sx), F(s->sy)};
    }
    ammotype_t kind = weaponinfo[p->readyweapon].ammo;
    o->armor = p->armorpoints;
    o->ammo = kind == am_noammo ? -1 : p->ammo[kind];
    o->max_ammo = kind == am_noammo ? 0 : p->maxammo[kind];
    for (int i = 0; i < NUMCARDS; i++)
        o->keys |= p->cards[i] ? 1 << (i % 3) : 0;
    o->face = ST_FaceIndex();
    o->weapon = p->readyweapon;
    for (int i = 0; i < NUMWEAPONS; i++)
        o->weapons |= p->weaponowned[i] ? 1 << i : 0;
    for (int i = 0; i < NUMAMMO; i++) {
        o->stock[i] = p->ammo[i];
        o->limit[i] = p->maxammo[i];
    }
}

const unsigned char *dr_screen(void) { return I_VideoBuffer; }
const unsigned char *dr_mask(void) { return overlay_mask; }
const unsigned char *dr_palette(void) { return palette_rgb; }
const unsigned char *dr_base_palette(void) { return W_CacheLumpName("PLAYPAL", PU_STATIC); }

// ---------------------------------------------------------------- assets
void DR_TextureInfo(int num, char *name, int *width, int *height);
void DR_ComposeTexture(int num, byte *pixels, byte *alpha);
extern int numtextures, numflats;

int dr_num_textures(void) { return numtextures; }
int dr_num_flats(void) { return numflats; }
int dr_num_sprites(void) { return numspritelumps; }
int dr_num_sprite_defs(void) { return numsprites; }
void dr_texture_info(int i, char *name, int *w, int *h) { DR_TextureInfo(i, name, w, h); }
void dr_texture_pixels(int i, unsigned char *px, unsigned char *alpha) { DR_ComposeTexture(i, px, alpha); }
void dr_flat(int i, char *name, unsigned char *px)
{
    memcpy(name, lumpinfo[firstflat + i].name, 8);
    memset(px, 0, 4096);
    if (W_LumpLength(firstflat + i) >= 4096)
        memcpy(px, W_CacheLumpNum(firstflat + i, PU_CACHE), 4096);
}
void dr_sprite_info(int i, char *name, int *w, int *h, int *left, int *top)
{
    patch_t *p = W_CacheLumpNum(firstspritelump + i, PU_CACHE);
    memcpy(name, lumpinfo[firstspritelump + i].name, 8);
    *w = SHORT(p->width); *h = SHORT(p->height); *left = SHORT(p->leftoffset); *top = SHORT(p->topoffset);
}
void dr_sprite_pixels(int i, unsigned char *px, unsigned char *alpha)
{
    patch_t *p = W_CacheLumpNum(firstspritelump + i, PU_CACHE);
    int w = SHORT(p->width), h = SHORT(p->height);
    for (int x = 0; x < w; x++)
        for (column_t *c = (column_t *) ((byte *) p + LONG(p->columnofs[x])); c->topdelta != 0xff;
             c = (column_t *) ((byte *) c + c->length + 4))
            for (int j = 0; j < c->length && c->topdelta + j < h; j++) {
                px[(c->topdelta + j) * w + x] = ((byte *) c)[3 + j];
                alpha[(c->topdelta + j) * w + x] = 255;
            }
}
int dr_sprite_frame(int sprite, int frame, DrSpriteFrame *out)
{
    memset(out, 0, sizeof *out);
    if (sprite < 0 || sprite >= numsprites || frame < 0 || frame >= sprites[sprite].numframes)
        return 0;
    spriteframe_t *f = &sprites[sprite].spriteframes[frame];
    out->rotate = f->rotate;
    for (int i = 0; i < 8; i++) { out->lump[i] = f->lump[i]; out->flip[i] = f->flip[i]; }
    return 1;
}

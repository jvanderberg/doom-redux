// Interface between the original game engine and the Rust renderer.
#ifndef REDUX_BRIDGE_H
#define REDUX_BRIDGE_H

#include <stdint.h>

#include "doomtype.h"
#include "v_patch.h"

// ---- hooks used inside the vendored engine ----
extern unsigned char *dr_overlay_mask; // 320x200, 1 where 2D graphics were drawn
extern unsigned char *I_VideoBuffer;
extern int dr_aim_slope;    // 16.16 slope used when autoaim finds no target
extern int dr_level_serial; // bumped on every level load
extern const char *dr_config_dir;
enum { TOUR_OFF, TOUR_WANTED, TOUR_ON };
extern int dr_tour; // asked for in the menu, or going on

void DR_BeginOverlay(void);
void DR_MarkSpan(const unsigned char *dest, int count);
void DR_ClearMask(int count);
boolean DR_TourFits(void);
patch_t *DR_TourLabel(void);

#define DR_MARK(ptr)                                                        \
    do_mark(ptr)
static inline void do_mark(const unsigned char *p)
{
    long off = p - I_VideoBuffer;
    if (I_VideoBuffer && off >= 0 && off < 320 * 200)
        dr_overlay_mask[off] = 1;
}

// ---- snapshot structures shared with Rust (keep in sync with src/engine.rs) ----
typedef struct { float floor, ceil, old_floor, old_ceil; int32_t floor_pic, ceil_pic, light, special; } DrSector;
typedef struct { float xoff, yoff; int32_t top, bottom, mid, sector; } DrSide;
typedef struct { float x1, y1, x2, y2; int32_t flags, side[2], special; } DrLine;
typedef struct {
    float x, y, z, ox, oy, oz, angle, radius, height, floorz;
    int32_t id, type, sprite, frame, flags, health, tics;
} DrMobj;
typedef struct { int32_t active, sprite, frame; float sx, sy; } DrPsprite;
typedef struct {
    float x, y, z, ox, oy, oz, angle, old_angle;
    int32_t mobj_id, health, damage, bonus, extralight, fixedcolormap;
    int32_t invuln, invis, ironfeet, infrared, strength, sector, dead;
    DrPsprite psprites[2];
    int32_t armor, ammo, max_ammo, keys;
    int32_t face, weapon, weapons, stock[4], limit[4];
} DrPlayer;
typedef struct {
    int32_t gamestate, menu, paused, automap, in_demo, episode, map, level_serial, leveltime;
    int32_t view_height, sky_texture, sky_flat;
    int32_t num_sectors, num_sides, num_lines, num_mobjs;
    int32_t tour;
} DrFrame;
typedef struct { int32_t lump[8], flip[8], rotate; } DrSpriteFrame;

#endif

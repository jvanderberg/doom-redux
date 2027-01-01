//! Which recipe makes which surface.

use super::base::{self, BROWN, FOUR, GREEN, GREY, Hexes, LUGS, RED, TAN, WARM, WHITE};
use super::episode::{self, BLUE, Gravel, Masonry, SLATE, Show, courses, weave};
use super::slab::{Rect, Slab};
use super::{consoles, doors, idol};

pub type Recipe = Box<dyn Fn(&mut Slab) + Send + Sync>;

/// Size in map units and the steps to make it.
type Plan = (usize, usize, Recipe);

const PRESSED: [f32; 3] = [0.04, 0.16, 0.06];
const ALARM: [f32; 3] = [0.85, 0.06, 0.04];
const PALE: [f32; 3] = [0.40, 0.40, 0.39];

fn plan(w: usize, h: usize, recipe: impl Fn(&mut Slab) + Send + Sync + 'static) -> Option<Plan> {
    Some((w, h, Box::new(recipe)))
}

pub fn find(name: &str) -> Option<Plan> {
    if let Some(flat) = name.strip_prefix("F:") {
        return floor(flat);
    }
    if let Some(wall) = name.strip_prefix("SW1") {
        return switch(wall, false);
    }
    if let Some(wall) = name.strip_prefix("SW2") {
        return switch(wall, true);
    }
    wall(name).or_else(|| light(name)).or_else(|| machine(name))
}

#[rustfmt::skip]
fn wall(name: &str) -> Option<Plan> {
    let cut = [-99., 39., 999., 115.];
    let low = [-99., 14., 999., 54.];
    let screen = |w: usize, h: usize, header: f32, at: Rect| plan(w, h, move |s| episode::grille(s, header, |s| episode::slant(s, at)));
    match name {
        "STARTAN3" => plan(128, 128, |s| base::cladding(s, GREY, Some(TAN))),
        "STARG3" => plan(128, 128, episode::green_cladding),
        "STARGR1" => plan(64, 128, |s| base::cladding(s, GREY, None)),
        "STARTAN1" => plan(64, 128, |s| base::cladding(s, BROWN, None)),
        "STARTAN2" => plan(128, 128, episode::shot_up),
        "STARG1" => plan(64, 128, |s| base::cladding(s, GREEN, None)),
        "BROWN1" => plan(128, 128, episode::sheets),
        "BROWN96" => plan(128, 128, |s| base::corroded(s, &LUGS, 35.5, 0.0, 0.25)),
        "BROWN144" => plan(128, 128, |s| base::corroded(s, &[], -1.0, 0.0, 0.3)),
        "BROWNGRN" => plan(64, 128, episode::mossy_wall),
        "BROWNHUG" => plan(64, 128, episode::rusted),
        "NUKE24" => plan(64, 24, |s| { episode::rusted(s); episode::slime_foot(s, 13.) }),
        "NUKEDGE1" => plan(128, 128, |s| { episode::rusted(s); episode::slime_foot(s, 17.) }),
        "SLADWALL" => plan(64, 128, episode::scales),
        "NUKESLAD" => plan(64, 128, |s| { episode::scales(s); episode::slime_foot(s, 15.) }),
        "SLADPOIS" => plan(64, 128, |s| { episode::scales(s); episode::poison(s, 45.) }),
        "SLADRIP1" => plan(64, 128, |s| episode::outflow(s, 0)),
        "SLADRIP2" => plan(64, 128, |s| episode::outflow(s, 1)),
        "SLADRIP3" => plan(64, 128, |s| episode::outflow(s, 2)),
        "STONE" => plan(256, 128, episode::concrete_wall),
        "STONPOIS" => plan(64, 128, |s| { episode::concrete_wall(s); episode::poison(s, 45.) }),
        "STONE2" => plan(128, 128, |s| episode::masonry(s, &blocks(128., 0.7))),
        "STONE3" => plan(128, 128, |s| episode::masonry(s, &Masonry { moss: 0.85, ..blocks(128., 0.) })),
        "GRAYTALL" => plan(128, 128, episode::red_line),
        "GRAY5" => plan(64, 128, |s| episode::cast(s, PALE, &[[64., 71.5]], 0.4)),
        "GRAY4" => plan(64, 128, |s| episode::recessed(s, PALE)),
        "GRAY7" => plan(256, 128, |s| episode::banded(s, PALE)),
        "AASTINKY" => plan(24, 72, episode::runner),
        "METAL1" => plan(64, 128, episode::steel_hexes),
        "SHAWN2" => plan(64, 128, |s| episode::steel_wall(s, 64., false)),
        "BRNBIGC" => screen(128, 128, 34., cut),
        "BRNBIGL" => screen(32, 128, 34., [8., 39., 999., 115.]),
        "BRNBIGR" => screen(32, 128, 34., [-99., 39., 24., 115.]),
        "BRNSMALC" => screen(64, 64, 9., low),
        "BRNSMALL" => screen(32, 64, 9., [8., 14., 999., 54.]),
        "BRNSMALR" => screen(32, 64, 9., [-99., 14., 24., 54.]),
        "BRNSMAL1" => plan(64, 64, |s| episode::grille(s, 5., |s| episode::brace(s, 1.))),
        "BRNSMAL2" => plan(64, 64, |s| episode::grille(s, 5., |s| episode::brace(s, -1.))),
        "BRNPOIS" => plan(64, 128, |s| { episode::mossy_wall(s); episode::poison(s, 61.) }),
        "BRNPOIS2" => plan(64, 128, |s| { episode::lugged(s); episode::poison(s, 58.) }),
        "BROWNPIP" => plan(128, 128, episode::pipe_base),
        "PIPE2" => plan(256, 128, episode::service_wall),
        "STEP1" => plan(32, 8, |s| base::riser(s, BROWN)),
        "STEP2" => plan(32, 8, |s| base::riser(s, [0.42, 0.28, 0.16])),
        "STEP3" => plan(32, 8, |s| base::riser(s, [0.25, 0.18, 0.11])),
        "STEP4" => plan(32, 16, |s| base::riser(s, GREY)),
        "STEP5" => plan(32, 16, |s| base::riser(s, [0.30, 0.21, 0.13])),
        "STEP6" => plan(32, 16, |s| base::riser(s, BROWN)),
        "SUPPORT2" => plan(64, 128, base::ribs),
        _ => None,
    }
}

fn blocks(w: f32, polish: f32) -> Masonry {
    Masonry::new(courses(w, 128.0, [13.0, 32.0, 64.0], &[58.0, 12.0]), SLATE, polish)
}

/// Squares of light one above the other, leaving `rim` units at the sides.
fn ladder(w: f32, from: f32, step: f32, top: f32) -> Vec<Rect> {
    base::steps(0.0, top, step).map(|y| [1.0, y + from, w - 1.0, y + step - from]).collect()
}

#[rustfmt::skip]
fn light(name: &str) -> Option<Plan> {
    let lamps = |w: usize, h: usize, tubes: Vec<Rect>, rgb: [f32; 3]| plan(w, h, move |s| episode::lightwall(s, &tubes, rgb));
    match name {
        "LITE2" => plan(64, 128, episode::bay),
        "LITE3" => plan(32, 128, base::tubes),
        "LITE4" => lamps(16, 128, [ladder(16., 1., 8., 56.), vec![[1., 58., 15., 126.]]].concat(), WHITE),
        "LITE5" => lamps(16, 128, ladder(16., 1., 8., 128.), WHITE),
        "LITEBLU1" => lamps(8, 128, vec![[1., 2., 7., 62.], [1., 66., 7., 126.]], BLUE),
        "LITEBLU2" => lamps(16, 72, vec![[3., 6., 13., 33.], [3., 39., 13., 66.]], BLUE),
        "LITEBLU3" => lamps(16, 128, vec![[3.5, 1.5, 12.5, 57.], [3.5, 60., 12.5, 126.5]], BLUE),
        "LITEBLU4" => lamps(16, 128, ladder(16., 1., 8., 128.), BLUE),
        "DOORBLU" => lamps(8, 128, ladder(8., 2., 16., 128.), [0.26, 0.38, 1.0]),
        "DOORRED" => lamps(8, 128, ladder(8., 2., 16., 128.), RED),
        "DOORYEL" => lamps(8, 128, ladder(8., 2., 16., 128.), [1.0, 0.66, 0.08]),
        "REDWALL1" => plan(128, 128, episode::furnace),
        "EXITSIGN" => plan(64, 16, episode::exit_sign),
        _ => None,
    }
}

#[rustfmt::skip]
fn machine(name: &str) -> Option<Plan> {
    let works = |h: usize, tone: [f32; 3], least: f32| plan(128, h, move |s| episode::machinery(s, tone, least));
    match name {
        "BIGDOOR1" => plan(128, 96, doors::cargo),
        "BIGDOOR2" => plan(128, 128, |s| doors::blast(s, [0.42, 0.425, 0.43])),
        "BIGDOOR4" => plan(128, 128, |s| doors::blast(s, [0.40, 0.305, 0.225])),
        "DOOR1" => plan(64, 72, doors::crate_door),
        "DOOR3" => plan(64, 72, doors::shutter),
        "DOORSTOP" => plan(8, 128, base::doorstop),
        "DOORTRAK" => plan(8, 128, episode::track),
        "EXITDOOR" => plan(128, 72, doors::exit_lock),
        "PLAT1" => plan(128, 128, doors::lift),
        "COMPTALL" => plan(256, 128, consoles::console),
        "COMPUTE2" => plan(256, 56, consoles::shelves),
        "COMP2" => plan(256, 128, consoles::control_room),
        "COMPUTE1" => plan(128, 128, consoles::cabinet),
        "COMPUTE3" => plan(128, 128, consoles::bench),
        "COMPTILE" => plan(128, 128, base::blue_deck),
        "COMPSPAN" => plan(32, 128, |s| base::casing(s, &[[0., 0., 32., 64.], [0., 64., 32., 128.]])),
        "TEKWALL1" => works(128, [0.34, 0.345, 0.32], 9.),
        "TEKWALL2" => works(128, [0.36, 0.355, 0.30], 11.),
        "TEKWALL3" => works(112, [0.34, 0.33, 0.28], 9.),
        "TEKWALL4" => works(128, [0.37, 0.25, 0.165], 8.),
        "TEKWALL5" => works(128, [0.33, 0.345, 0.29], 12.),
        "PLANET1" => plan(256, 128, |s| episode::monitors(s, &[
            ([5., 8., 58., 60.], Show::Logo), ([69., 8., 122., 60.], Show::Giant), ([133., 8., 186., 60.], Show::Chart),
            ([5., 70., 58., 122.], Show::Moon), ([69., 70., 122., 122.], Show::Nebula), ([133., 70., 186., 122.], Show::Earth),
        ])),
        "COMPSTA1" => plan(128, 128, |s| episode::monitors(s, &[([6., 5., 52., 42.], Show::Logo), ([57., 5., 87., 42.], Show::Bars), ([94., 5., 123., 19.], Show::Trace), ([94., 26., 123., 42.], Show::Chart)])),
        "COMPSTA2" => plan(128, 128, |s| episode::monitors(s, &[([6., 5., 52., 42.], Show::Map), ([57., 5., 87., 42.], Show::Grid), ([92., 5., 123., 20.], Show::Trace), ([92., 27., 123., 42.], Show::Chart)])),
        _ => None,
    }
}

fn switch(wall: &str, on: bool) -> Option<Plan> {
    type Wall = fn(&mut Slab);
    let lever = move |w: usize, h: usize, wall: Wall, cx: f32, cy: f32| {
        plan(w, h, move |s| {
            wall(s);
            base::switch(s, on, cx, cy);
        })
    };
    let knife = move |w: usize, wall: Wall, cy: f32| {
        plan(w, 128, move |s| {
            wall(s);
            episode::knife(s, on, w as f32 / 2.0, cy);
        })
    };
    let button = move |wall: Wall, cy: f32, half: f32, dark: [f32; 3]| {
        plan(64, 128, move |s| {
            wall(s);
            episode::button(s, on, [32.0, cy], half, dark);
        })
    };
    match wall {
        "STRTN" => lever(64, 128, |s| base::cladding(s, BROWN, None), 32.0, 88.0),
        "BRCOM" => lever(128, 128, episode::lugged, 64.0, 88.0),
        "DIRT" => lever(64, 128, episode::rusted, 32.0, 36.0),
        "STON1" => lever(64, 128, episode::narrow_blocks, 32.0, 88.0),
        "STONE" => lever(64, 128, episode::concrete_wall, 32.0, 88.0),
        "COMP" => lever(64, 128, episode::panel, 32.0, 88.0),
        "COMM" => lever(64, 72, |s| episode::steel_wall(s, 72.0, false), 32.0, 34.0),
        "STARG" => knife(128, episode::green_cladding, 92.0),
        "BROWN" => knife(128, episode::lugged, 88.0),
        "PIPE" => knife(128, episode::service_wall, 92.0),
        "BRN1" => knife(64, episode::sheets, 91.0),
        "GRAY1" => button(|s| episode::cast(s, PALE, &[[64.0, 71.5]], 0.4), 91.0, 12.0, PRESSED),
        "BRNGN" => button(episode::rusted, 92.0, 12.0, PRESSED),
        "METAL" => button(episode::steel_hexes, 80.0, 12.0, PRESSED),
        "BRN2" => button(episode::sheets, 91.0, 12.0, PRESSED),
        "SLAD" => button(episode::scales, 84.0, 9.0, ALARM),
        "STON2" => button(episode::narrow_blocks, 84.0, 9.0, ALARM),
        "EXIT" => plan(32, 72, move |s| consoles::exit_switch(s, on)),
        "GRAY" => plan(64, 128, move |s| consoles::gray_switch(s, on)),
        _ => None,
    }
}

#[rustfmt::skip]
fn floor(name: &str) -> Option<Plan> {
    fn flat(recipe: impl Fn(&mut Slab) + Send + Sync + 'static) -> Option<Plan> {
        plan(64, 64, recipe)
    }
    fn slabs(base: [f32; 3], centre: [f32; 3], stain: f32, metal: f32, zoom: f32) -> Option<Plan> {
        flat(move |s| base::hexes(s, Hexes { base, centre, stain, metal, zoom }))
    }
    fn paving(wall: Masonry) -> Option<Plan> {
        flat(move |s| episode::masonry(s, &wall))
    }
    fn stones(across: usize, rgb: [f32; 3], soil: [f32; 3], buried: f32, spread: f32) -> Option<Plan> {
        flat(move |s| episode::gravel(s, Gravel { across, rgb, soil, buried, spread }))
    }
    let (ochre, worn) = ([0.30, 0.185, 0.085], [0.40, 0.26, 0.135]);
    match name {
        "FLOOR4_8" => slabs([0.235, 0.238, 0.245], [0.40, 0.405, 0.415], 0., 0.15, 1.),
        "FLOOR5_1" => slabs([0.195, 0.19, 0.185], [0.33, 0.325, 0.32], 0.45, 0.15, 1.),
        "FLOOR5_2" => slabs([0.33, 0.215, 0.115], [0.44, 0.295, 0.17], 0., 0., 1.),
        "FLOOR5_3" => slabs(ochre, worn, 0.1, 0., 1.),
        "FLAT5" => slabs(ochre, worn, 0., 0., 2.),
        "CEIL3_5" => flat(base::concrete),
        "CEIL5_1" => flat(base::dark_plate),
        "CEIL5_2" => flat(|s| base::plate(s, 0.35, false)),
        "FLOOR7_1" => flat(|s| base::plate(s, 0.35, true)),
        "DEM1_1" => flat(|s| idol::tile(s, 0., 0.)),
        "DEM1_2" => flat(|s| idol::tile(s, 1., 0.)),
        "DEM1_3" => flat(|s| idol::tile(s, 0., 1.)),
        "DEM1_4" => flat(|s| idol::tile(s, 1., 1.)),
        "FLAT1" => flat(episode::tarmac),
        "FLAT20" => flat(base::tiles),
        "FLAT14" => flat(|s| base::matting(s, [0.07, 0.085, 0.31])),
        "TLITE6_1" => flat(|s| base::lamps(s, WARM, &[[32., 32.]], 10., base::dark_plate)),
        "TLITE6_4" => flat(|s| base::lamps(s, WHITE, &FOUR, 5., base::dark_plate)),
        "TLITE6_5" => flat(|s| base::lamps(s, RED, &FOUR, 5., base::dark_plate)),
        "TLITE6_6" => flat(|s| base::lamps(s, WARM, &FOUR, 5., |s| base::plate(s, 0.35, false))),
        "FLAT22" => flat(|s| base::lamps(s, BLUE, &[[32., 32.]], 27., base::dark_plate)),
        "CEIL3_1" => flat(|s| episode::trays(s, [0.335, 0.20, 0.10])),
        "CEIL3_2" => flat(|s| episode::trays(s, [0.30, 0.215, 0.13])),
        "CEIL4_2" => flat(|s| episode::acoustic(s, false)),
        "CEIL4_3" => flat(|s| episode::acoustic(s, true)),
        "FLAT10" => stones(11, [0.255, 0.165, 0.09], [0.13, 0.082, 0.045], 0.35, 0.35),
        "FLOOR6_2" => stones(10, [0.17, 0.17, 0.175], [0.06, 0.06, 0.062], 0.1, 0.5),
        "FLOOR6_1" => stones(10, [0.44, 0.04, 0.03], [0.15, 0.01, 0.008], 0.1, 0.45),
        "FLOOR7_2" => flat(episode::cobbles),
        "FLAT5_4" => flat(|s| episode::screed(s, [0.315, 0.315, 0.31], &[0.])),
        "FLAT18" => flat(|s| episode::screed(s, [0.36, 0.36, 0.355], &[0., 32.])),
        "FLOOR3_3" => flat(episode::render_coat),
        "FLAT5_5" => flat(episode::sacking),
        "FLOOR5_4" => paving(Masonry::new([(0., 0.), (16., 14.), (32., 24.), (48., 7.)].into_iter().flat_map(|(x, o)| [0., 32.].map(|y| [x, y + o, x + 16., y + o + 32.])).collect(), [0.33, 0.205, 0.105], 0.5)),
        "FLOOR0_3" => paving(Masonry::new(weave(16.), [0.31, 0.31, 0.315], 0.6)),
        "FLOOR0_1" => paving(Masonry::new(weave(16.), [0.40, 0.28, 0.195], 0.6)),
        "FLOOR4_6" => paving(Masonry { r: 0.5, gap: 0.3, ..Masonry::new(weave(8.), [0.37, 0.26, 0.17], 0.4) }),
        "FLOOR0_6" => paving(Masonry { gap: 0.35, ..Masonry::new(courses(64., 64., [8., 32., 32.], &[8.]), [0.32, 0.32, 0.32], 0.6) }),
        "MFLR8_1" => paving(Masonry::new(courses(64., 64., [14., 32., 64.], &[58., 26.]), SLATE, 0.8)),
        "FLOOR4_1" => flat(|s| episode::slotted(s, [0.41, 0.285, 0.175], 0.)),
        "FLOOR4_5" => flat(|s| episode::slotted(s, [0.40, 0.29, 0.19], 0.5)),
        "STEP1" => flat(|s| episode::treads(s, true)),
        "STEP2" => flat(|s| episode::treads(s, false)),
        "FLAT23" => flat(|s| episode::steel_wall(s, 64., true)),
        "FLAT2" => flat(|s| { episode::screed_ceiling(s); episode::trough(s, WHITE, [16., 19., 48., 43.]) }),
        "FLOOR1_7" => flat(|s| { episode::dark_ceiling(s); episode::trough(s, RED, [3., 17., 61., 47.]) }),
        "FLOOR1_1" => flat(episode::carpet),
        "CONS1_1" => flat(|s| episode::console_top(s, 0)),
        "CONS1_5" => flat(|s| episode::console_top(s, 2)),
        "CONS1_7" => flat(|s| episode::console_top(s, 1)),
        "NUKAGE1" => flat(|s| episode::waste(s, 0)),
        "NUKAGE2" => flat(|s| episode::waste(s, 1)),
        "NUKAGE3" => flat(|s| episode::waste(s, 2)),
        _ => None,
    }
}

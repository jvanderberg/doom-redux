//! Finds the game data.

use std::path::PathBuf;

/// The games by preference; the shareware episode comes with the program, so anything else found was put there by the player.
const NAMES: [&str; 8] = ["doom2.wad", "doom.wad", "plutonia.wad", "tnt.wad", "doomu.wad", "freedoom2.wad", "freedoom1.wad", "doom1.wad"];

/// Places to look: `wads/` here, next to the executable and its parents (which covers running
/// `target/release/doom-redux` from anywhere) and inside the app, then the current directory,
/// `$DOOMWADDIR`, and the folder for the player's own.
fn places() -> Vec<PathBuf> {
    let mut places = vec![PathBuf::from("wads")];
    if let Ok(exe) = std::env::current_exe() {
        places.extend(exe.ancestors().skip(1).take(3).flat_map(|dir| [dir.join("wads"), dir.join("Resources/wads")]));
    }
    places.push(PathBuf::from("."));
    places.extend(std::env::var_os("DOOMWADDIR").map(PathBuf::from));
    places.extend(std::env::var_os("HOME").map(|home| PathBuf::from(home).join("Library/Application Support/doom-redux")));
    places
}

pub fn find() -> Option<PathBuf> {
    let places = places();
    NAMES.iter().flat_map(|name| places.iter().flat_map(move |dir| [dir.join(name), dir.join(name.to_uppercase())])).find(|path| path.is_file())
}

use std::path::Path;

fn c_files(dir: &str) -> Vec<std::path::PathBuf> {
    println!("cargo:rerun-if-changed={dir}");
    std::fs::read_dir(Path::new(dir))
        .expect("engine directory")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "c"))
        .collect()
}

fn main() {
    cc::Build::new()
        .files(c_files("engine/doom"))
        .files(c_files("engine/opl"))
        .files(c_files("engine/bridge"))
        .include("engine/doom")
        .include("engine/opl")
        .define("FEATURE_SOUND", None)
        .define("NORMALUNIX", None)
        // The 1993 code predates strict aliasing and relies on wrapping arithmetic.
        .flag("-fno-strict-aliasing")
        .flag("-fwrapv")
        .std("gnu11")
        .opt_level(2)
        .warnings(false)
        .flag_if_supported("-Wno-everything")
        .compile("doomengine");
}

use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    // The build date that "About" shows (`model::build_date`). Every
    // `npm run tauri build` writes `dist` anew, so this runs again and the
    // date is right also when no code changed.
    println!("cargo:rerun-if-changed=../dist");
    let now = SystemTime::now().duration_since(UNIX_EPOCH).expect("the clock is before 1970").as_secs();
    println!("cargo:rustc-env=DESKPEBBLE_BUILD_TIME={now}");

    tauri_build::build()
}

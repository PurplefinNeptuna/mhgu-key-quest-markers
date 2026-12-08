use std::env;
// Supply native linker flags, the build version and the quest lists.
fn main() {
    let dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    println!("cargo:rustc-link-arg=-T{dir}/link/switch32.ld");
    println!("cargo:rustc-link-arg=-Wl,--build-id=sha1");
    println!("cargo:rerun-if-changed=link/switch32.ld");
    println!("cargo:rerun-if-env-changed=KQM_VERSION");
    println!(
        "cargo:rustc-env=KQM_VERSION={}",
        env::var("KQM_VERSION").unwrap()
    );
    // scripts/build.py prepare derives these sorted ID lists from the pinned game inputs.
    let lists = env::var("KQM_QUEST_LISTS").unwrap();
    println!("cargo:rerun-if-env-changed=KQM_QUEST_LISTS");
    println!("cargo:rerun-if-changed={lists}");
    let out = env::var("OUT_DIR").unwrap();
    std::fs::copy(&lists, format!("{out}/quest_lists.rs")).unwrap();
}

fn main() {
    println!("cargo:rerun-if-env-changed=RUST_TREE");
    original();
    println!("cargo:rerun-if-env-changed=DIST_LIB");
    let dir = std::env::var("DIST_LIB").unwrap();
    println!("cargo:rerun-if-changed={dir}/libdistribution.a");
    println!("cargo:rustc-link-search=native={dir}");
    println!("cargo:rustc-link-lib=static=distribution");
}

fn original() {
    use std::{env, fs, path::PathBuf};
    let root = PathBuf::from(env::var_os("RUST_TREE").unwrap()).join("apple/tool/src/build");
    let read = |name: &str| {
        let path = root.join(name);
        println!("cargo:rerun-if-changed={}", path.display());
        fs::read_to_string(path).unwrap()
    };
    fn part<'a>(s: &'a str, a: &str, b: &str) -> &'a str {
        let tail = &s[s.find(a).unwrap()..];
        &tail[..tail.find(b).unwrap()]
    }
    let delivery = read("delivery.rs");
    let auth = read("auth.rs");
    let recipes = read("archive_recipes.rs");
    let catalogue = read("catalogue_recipe.rs");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::write(
        out.join("delivery.inc"),
        part(&delivery, "pub(super) fn link(", "#[cfg(test)]"),
    )
    .unwrap();
    fs::write(
        out.join("auth.inc"),
        part(&auth, "pub(super) const START:", "#[cfg(test)]"),
    )
    .unwrap();
    fs::write(
        out.join("recipe.inc"),
        part(&recipes, "fn rust_archive_in(", "fn catalogue_flags("),
    )
    .unwrap();
    fs::write(
        out.join("target.inc"),
        part(
            &catalogue,
            "pub(super) const RELEASE_CONFIG:",
            "pub(super) fn declared_build_environment(",
        ),
    )
    .unwrap();
}

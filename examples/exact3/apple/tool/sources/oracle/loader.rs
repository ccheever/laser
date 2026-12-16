mod links {
    include!(concat!(env!("RUST_TREE"), "/apple/tool/tests/images/links.rs"));
}

fn main() {
    let bytes = links::loader_links();
    let original = include_str!(concat!(
        env!("RUST_TREE"),
        "/apple/tool/tests/images/LoaderHost.swift"
    ));
    assert!(bytes.starts_with(original) && bytes.len() > original.len());
    print!("{bytes}");
}

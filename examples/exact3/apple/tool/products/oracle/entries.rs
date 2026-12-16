// Compile the original module with observable build and stamp boundaries.
// One request per process invocation. The provider answers never run an SDK.
#![allow(dead_code)]
use std::{
    env,
    path::{Path, PathBuf},
};
type Result<T> = std::result::Result<T, String>;
type Options = u32;
type Product = u32;
type ResidentKind = ();
mod canvas {
    pub struct CanvasProduct;
}
mod resident {
    pub type Publication = u32;
}
enum BuildAction<'a> {
    Compile,
    Link,
    LinkImageFieldProbe,
    Other(u32, &'a str),
}
fn root() -> PathBuf {
    "/root".into()
}
mod products {
    include!(concat!(
        env!("RUST_TREE"),
        "/apple/tool/src/build/products.rs"
    ));
}
fn answer() -> Result<Option<Product>> {
    match env::args().nth(3).unwrap().as_str() {
        "0" => Ok(Some(191)),
        "1" => Ok(None),
        _ => Err("provider error".into()),
    }
}
fn build_at(
    options: Options,
    (app, source): (&str, &Path),
    transport: bool,
    unused: bool,
    resident: Option<(&str, &Path, ResidentKind)>,
    action: BuildAction<'_>,
    canvas: Option<&canvas::CanvasProduct>,
) -> Result<Option<Product>> {
    let tag = match action {
        BuildAction::Compile => 0,
        BuildAction::Link => 1,
        BuildAction::LinkImageFieldProbe => 8,
        BuildAction::Other(tag, _) => tag,
    };
    let flags = tag
        | (transport as u32) << 4
        | (unused as u32) << 5
        | (resident.is_some() as u32) << 8
        | (canvas.is_some() as u32) << 9;
    print!("{options}\t{app}\t{}\t{flags}\t", source.display());
    answer()
}
mod prebuilt {
    use super::*;
    pub fn stamp(session: &str, out: &Path, source: &Path) -> Result<resident::Publication> {
        assert_eq!(out, Path::new("output"));
        print!("0\t{session}\t{}\t12\t", source.display());
        answer()?.ok_or("no stamp".into())
    }
}
fn main() {
    use products::*;
    let entry: u32 = env::args().nth(1).unwrap().parse().unwrap();
    let flags: u32 = env::args().nth(2).unwrap().parse().unwrap();
    let name = env::args().nth(4).unwrap();
    let app = name.as_str();
    let src = Path::new("custom");
    let out = Path::new("output");
    let t = flags & 16 != 0;
    let u = flags & 32 != 0;
    let result = match entry {
        0 => build(7),
        1 => build_app(7, app),
        2 => build_app_from(7, app, src),
        3 => build_image_field_probe(7, app, src),
        4 => build_resident(app, out),
        5 => build_resident_from(app, out, src),
        6 => compile_app(7, app).map(|_| 0),
        7 => compile_app_from(7, app, src).map(|_| 0),
        8 => app_product(7, app, t, u),
        _ => app_product_at(
            7,
            (app, src),
            t,
            u,
            (flags & 256 != 0).then_some(("session", out, ())),
            BuildAction::Other(flags & 15, "payload"),
            (flags & 512 != 0).then_some(&canvas::CanvasProduct),
        ),
    };
    match result {
        Ok(n) => println!("{n}"),
        Err(e) => println!("{e}"),
    }
}

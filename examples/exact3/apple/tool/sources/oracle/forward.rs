#![allow(dead_code, unused_imports)]
include!("images.in");
include!("faults.in");
use exact_apple_tool::Failure;
use views as source_views;
mod at_sources {
    include!("bridge.in");
}
mod joined {
    include!("joined.in");
    pub fn api(s: &str) -> Result<(String, String)> {
        image_api_from(s)
    }
    pub fn bits(x: ImageEvents) -> u8 {
        x.load as u8 | ((x.error as u8) << 1)
    }
}
mod scene {
    include!("catalogue.in");
    include!("scene.in");
}
fn main() {
    let plan = contract::compile("component App:\n  view:\n    text \"Test\"\n").unwrap();
    let compare = |key: &str, equal: bool| {
        if equal {
            println!("{key}")
        }
    };
    compare(
        "scene.scene_headers",
        scene::scene_headers(false, false, false, false, false, false)
            == exact_apple_tool::build::scene_headers(false, false, false, false, false, false),
    );
    compare(
        "images.uses_symbol_paint",
        joined::uses_symbol_paint(&plan) == images::uses_symbol_paint(&plan),
    );
    compare(
        "images.uses_edges",
        joined::uses_edges(&plan) == images::uses_edges(&plan),
    );
    let mut a = Vec::new();
    let mut b = Vec::new();
    joined::attach_sources(&mut a, true);
    images::attach_sources(&mut b, true);
    compare("images.attach_sources", a == b);
    compare(
        "images.select",
        joined::bits(joined::ImageEvents::select(&plan, false, false))
            == images::bits(images::ImageEvents::select(&plan, false, false)),
    );
    compare(
        "images.any",
        joined::ImageEvents::default().any() == images::ImageEvents::default().any(),
    );
    let mut a = String::new();
    let mut b = String::new();
    joined::ImageEvents::default().emit(&mut a);
    images::ImageEvents::default().emit(&mut b);
    compare("images.emit", a == b);
    compare(
        "images.plan_uses_image_load",
        joined::plan_uses_image_load(&plan) == images::plan_uses_image_load(&plan),
    );
    let text = include_str!(concat!(env!("RUST_TREE"), "/apple/include/Session.h"));
    compare(
        "images.image_api",
        joined::image_api().unwrap() == images::image_api().unwrap(),
    );
    compare(
        "images.image_api_from",
        joined::api(text).unwrap() == images::api(text).unwrap(),
    );
    let path = Path::new("control");
    let bundle = path.join("bundle");
    fs::create_dir_all(path.join("assets")).unwrap();
    let refusal = |x: Result<()>| x.err().map(|v| v.to_string());
    compare(
        "images.refresh_assets",
        refusal(joined::refresh_assets(&bundle, path, true))
            == refusal(images::refresh_assets(&bundle, path, true)),
    );
    compare(
        "images.copy_assets",
        refusal(joined::copy_assets(path, &bundle)) == refusal(images::copy_assets(path, &bundle)),
    );
    vector_provider::compare();
}

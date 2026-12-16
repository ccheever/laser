use exact_apple_tool::{build::product_directory,root};
use serde_json::json;
use std::path::Path;

fn main() {
    let override_value=std::env::var("EXACT_APPLE_ROW_RASTER").ok();
    let private=std::env::var("EXACT_HOURLY_PRODUCTS").ok();
    let shared=std::env::var("EXACT_HOURLY_SHARED_PRODUCTS").unwrap_or_default();
    for name in directory_inputs() {
        let output=product_directory(name);
        let relative=output.strip_prefix(root()).map(|p|Path::new("workspace").join(p))
            .unwrap_or_else(|_|output.clone());
        println!("{}",json!(["directory",name,private,shared,relative]));
    }
    for fixture in ["apps/apple-list","apple/tool/tests/nested_paging"] {
        let dir=root().join(fixture);
        let app=std::fs::read_to_string(dir.join("app.json")).unwrap();
        for reports in [false,true] {
            for (development,simulator) in [(true,true),(false,true),(false,false)] {
                let answer=row_raster_enabled(reports,development,simulator,&dir);
                println!("{}",json!(["raster",fixture,app,override_value,reports,development,simulator,answer]));
            }
        }
    }
}

use exact_apple_stamp::{host_manifest::*,manifest_impact::CORE_ADMISSION_DIGEST};
use std::path::Path;
type Result<T> = std::result::Result<T,String>;
fn strings(args:&[&str])->Vec<String>{args.iter().map(|s|s.to_string()).collect()}
fn run(tool:&str,args:&[String])->Result<String>{
    Ok(if tool=="xcodebuild" {"Xcode 26.2\nBuild version 17C52\n"}
        else if args[2]=="--show-sdk-version" {" 26.2\n"} else {" 23C5\n"}.into())
}
include!("detect.rs");
include!("template.rs");
fn main(){
    for sim in [true,false] {
        let spec=PackSpec{
            simulator:sim,
            id:if sim{"dev-sim"}else{"dev-device"},
            engine:if sim{"interim"}else{"core"},
            target:if sim{"aarch64-apple-ios-sim"}else{"aarch64-apple-ios"},
            core_admission_digest:(!sim).then(||CORE_ADMISSION_DIGEST.into()),
            bundle_src:Path::new(""),link_map_path:Path::new(""),
        };
        println!("{}",serde_json::to_string_pretty(&make(spec).unwrap()).unwrap());
    }
}

// Compiled only in a scratch copy of the pinned Rust workspace.
#![allow(dead_code,unused_imports)]
use exact_module_schema::*;
use std::{env,fs};
#[path="rows.inc"] mod rows;
use rows::Loan;
#[path="../../../apple/tool/src/build/native_views/calls.rs"] mod calls;
#[path="../../../apple/tool/src/build/native_views/views.rs"] mod views;
include!("hooks.inc");

fn hex(s:&[u8])->String { s.iter().map(|v|format!("{v:02x}")).collect() }
fn main() {
    let app=env::temp_dir().join("apple-provider");
    let manifest=r#"{"packages":["local/camera-kit","local/types"],"grants":["media.camera"],"apple":{"permissions":{"NSCameraUsageDescription":"Photos"}}}"#;
    let id="local/camera-kit";
    let src="use Packet from \"local/types\"\nmodule:\n  requires media.camera\n  async send(packets: Packet[]) -> option<Packet>\n  value ready: boolean\n  stream samples: Packet latest-value\n  stream queue: string lossless(10)\n  stream drop: bytes loss-tolerant(2)\n  view camera-panel:\n    prop title: string = \"Camera\"\n    prop image: bytes\n    event snap(data: Packet)\n    command show(packet: Packet) once\n";
    let types="type Packet = { data: option<bytes>, label: string }\nmodule:\n  value available: boolean\n";
    let root=app.join("modules/camera-kit");
    fs::create_dir_all(app.join("modules/types")).unwrap();
    fs::create_dir_all(&root).unwrap();
    fs::write(app.join("app.json"),manifest).unwrap();
    fs::write(app.join("modules/types/module.contract"),types).unwrap();
    fs::write(root.join("module.contract"),src).unwrap();
    for target in [Target::Ios,Target::Macos] {
        let dir=root.join(target.as_str());
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("Provider.swift"),"").unwrap();
        let m=local::load(&app,id,target).unwrap();
        let access=local::apple_access(&app,id,target,&m.slices[0].grants).unwrap();
        let mut call=String::new();
        let mut view=String::new();
        calls::adapter(&m,"LocalCameraKit","CameraKit",&mut call);
        views::emit(&m,"LocalCameraKit","CameraKit",&mut view);
        let swift=codegen::generate_swift6(&m,"core","ExactModules").unwrap();
        let f=|s:&str|format!("{:08x}{s}",s.len());
        let surface=(&m,"core","LocalCameraKit","CameraKit",(id,&access.names,
            vec![(target as u32,m.slices[0].adapter_sources(target).unwrap())])).ms_bytes();
        println!("{}",serde_json::json!({"target":target as u32,"id":id,"src":src,"types":types,
            "manifest":manifest,"schema":hex(&m.ms_bytes()),"frame":hex(&surface),
            "calls":call,"views":view,"swift":f(&swift.relative_path)+&f(&swift.content),
            "field_type":codegen::swift_type(&m.operations[0].args[0].ty,false)}));
    }
}

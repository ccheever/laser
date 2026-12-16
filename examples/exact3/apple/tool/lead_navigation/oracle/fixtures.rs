//! Observe actual filesystem requests, ownership and Contract diagnostics.
use exact_apple_tool::{build::{Options,Product},root,Result};
use serde_json::json;
use std::{path::{Path,PathBuf},sync::atomic::{AtomicU64,Ordering}};
fn relative(path:&Path)->&str {path.strip_prefix(root()).unwrap().to_str().unwrap()}
mod fs {
    use super::*;
    pub use std::fs::{read_to_string,create_dir_all};
    pub fn create_dir(path:&Path)->std::io::Result<()> {
        let status=std::fs::create_dir(path);
        println!("{}",json!(["create",relative(path),status.is_ok()]));
        status
    }
    pub fn copy(src:PathBuf,dst:PathBuf)->std::io::Result<u64>{
        println!("{}",json!(["copy",relative(&src),relative(&dst)]));
        std::fs::copy(src,dst)
    }
    pub fn write(dst:PathBuf,text:&str)->std::io::Result<()>{
        println!("{}",json!(["write",relative(&dst),text]));
        std::fs::write(dst,text)
    }
    pub fn remove_dir_all(path:&Path)->std::io::Result<()>{
        println!("{}",json!(["remove",relative(path)]));
        std::fs::remove_dir_all(path)
    }
}
mod build {
    use super::*;
    pub use exact_apple_tool::build::product_directory;
    pub fn build_app_from(o:Options,app:&str,path:&Path)->Result<Product>{
        assert!(o.simulator&&!o.reference);
        println!("{}",json!(["build",app,o.development,relative(path)]));
        exact_apple_tool::build::build_app_from(o,app,path)
    }
}
fn observe(source:&str)->&str { println!("{}",json!(["compile",source])); source }
fn invocation_name()->String {
    static NEXT:AtomicU64=AtomicU64::new(1700000000000000001);
    let stamp=std::time::Duration::from_nanos(NEXT.fetch_add(1,Ordering::Relaxed));
    // INVOCATION
}
// FIXTURES
fn headers()->Result<()>{
    for value in [44.,48.5,50.125,64.015625] {
        let reference_height=Some(value);
        // HEADERS
        println!("{}",json!(["header",value,fixture,relative(&source),seeded]));
        }
    }
    Ok(())
}
fn main()->Result<()> {
    late_scroll_sources_keep_each_invocations_http_origin()?;
    a_refused_fixture_build_releases_both_owned_directories()?;
    an_impossible_literal_navigation_scroll_is_a_build_diagnostic();
    headers()
}

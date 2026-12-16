use std::io::Read;
type Result<T> = std::result::Result<T, String>;
#[allow(dead_code)]
struct SdkMetadata {
    name: String, build: String, platform_name: String, platform_version: String,
    minimum_os_version: String, xcode: String, xcode_build: String,
}
fn strings(args:&[&str])->Vec<String>{args.iter().map(|s|s.to_string()).collect()}
fn run(tool:&str,_:&[String])->Result<String>{
    let mut input=String::new();
    if tool=="xcodebuild"{std::io::stdin().read_to_string(&mut input).unwrap();}
    Ok(input)
}
include!(concat!(env!("TMPDIR"),"/detect.rs"));
fn main(){
    let sdk=detect_sdk_metadata(true).unwrap();
    print!("{}\0{}",sdk.xcode,sdk.xcode_build);
}

// The original test constructs the six options, both Xcode requests and
// the installation order. Each opaque bundle loan names one product slot.
struct Options { simulator:bool, development:bool, reference:bool }
mod build {
    use super::Options;
    use std::path::Path;
    pub(super) fn build_app_from(options:Options,name:&str,path:&Path)->Result<String,String> {
        assert!(options.simulator && !options.reference);
        println!("DIALOG\tbuild\t{name}\t{}\t{}",options.development,path.display());
        let fixture=Path::new("tests/dialog_access");
        let input=fixture.join(path.file_name().unwrap());
        let source=std::fs::read_to_string(input).unwrap();
        let plan=contract::compile(&source).unwrap();
        let _=super::check_ios_plan(&plan,fixture,false,true);
        Ok(format!("@BUNDLE-{name}-{}",options.development))
    }
}
#[test]
fn dialog_inputs() -> std::result::Result<(),String> {
    use std::path::PathBuf;
    use crate::strings;
    fn root()->PathBuf {PathBuf::from(".")}
    struct Simulator { id:String }
    type Result<T,E=String>=std::result::Result<T,E>;
    fn sdk_tool(name:&str,args:&[String])->Result<String>{
        assert_eq!(name,"xcrun");
        println!("DIALOG\tinstall\t{}",args.join("\t"));
        Ok(String::new())
    }
    impl Simulator {
        // ORIGINAL_INSTALL
        fn named(_name:&str)->Result<Self,String>{Ok(Self{id:"DIALOG-UDID".into()})}
        fn install(&self,path:&str)->Result<(),String>{
            self.install_bundle(Path::new(path))
        }
    }
    fn run(name:&str,args:&[String])->Result<(),String>{
        println!("DIALOG\t{name}\t{}",args.join("\t"));
        Ok(())
    }
    // ORIGINAL_ACCESS
    run("xcodebuild",&command)?;
    Ok(())
}

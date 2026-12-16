from pathlib import Path
import os


def source():
    src=Path(os.environ["RUST_TREE"],"gpu/metal/build.rs").read_text()
    def part(start,end):
        i=src.index(start)
        return src[i:src.index(end,i)]
    return ('fn original_plan(vendor:&str,os:&str,abi:&str,env:&str)->String {\n'
            'if vendor!="apple" {return String::new()} let os=os.to_owned();\n'+
            part('let sim = abi ==','cc::Build::new()')+'let os=os.as_str();\n'+
            part('let (sdk, platform, deployment)', 'let out_dir')+
            part('let std_flag =', 'let src_s')+
            'format!("{minimum}\\n{sdk}\\n{std_flag}\\n{deployment}")}')


def install(tree):
    path=tree/"metal/build.rs"
    src=path.read_text()
    i=src.index("fn compile_clamp_kernel(")
    j=src.index("    let out_dir",i)
    src=src[:i]+'''#[link(name="gm_joined", kind="static")]
unsafe extern "C" {}
#[allow(dead_code,unused_imports)]
mod gm_sdk { include!(concat!(env!("GM_WORK"),"/abi/native_sdk.rs")); }
'''+Path(__file__).with_name("adapter").joinpath("sdk.rs").read_text()+'''
fn compile_clamp_kernel(sdk:&str, std_flag:&str, deployment:&str) {
'''+src[j:]
    src=src.replace('    let std_flag = format!("-std={platform}-metal2.4");\n','')
    i=src.index('    if std::env::var("CARGO_CFG_TARGET_VENDOR")')
    j=src.index("    cc::Build::new()",i)
    src=src[:i]+'''    let get = |key| std::env::var(key).unwrap_or_default();
    let vendor = get("CARGO_CFG_TARGET_VENDOR");
    let os = std::env::var("CARGO_CFG_TARGET_OS");
    let text = metal_plan(&vendor, os.as_deref().unwrap_or_default(), &get("CARGO_CFG_TARGET_ABI"), &get("CARGO_CFG_TARGET_ENV"));
    if text.is_empty() { return; }
    let _ = os.unwrap();
    let mut words = text.split('\\n');
    let [minimum,sdk,std_flag,deployment]=std::array::from_fn(|_|words.next().unwrap());
    assert!(words.next().is_none());
'''+src[j:]
    src=src.replace("compile_clamp_kernel(&os, sim, macabi);","compile_clamp_kernel(sdk,std_flag,deployment);")
    path.write_text(src)
    root=os.environ["GM_WORK"]
    previous=os.environ.get("LIBRARY_PATH","").split(os.pathsep)
    os.environ["LIBRARY_PATH"]=os.pathsep.join(dict.fromkeys([root,*filter(bool,previous)]))

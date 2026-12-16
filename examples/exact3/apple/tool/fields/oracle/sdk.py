"""Use the original SDK command lines on K output. Never invoke simctl."""
import os,platform,shutil
from pathlib import Path
from check import tests,rust,work,libs,run

def compile_probes():
    if platform.system()!="Darwin": return dict(skipped="Swift compilation and nm require the iOS Simulator SDK")
    import subprocess
    if not shutil.which("xcrun") or subprocess.run(["xcrun","--sdk","iphonesimulator","--show-sdk-path"],capture_output=True).returncode:
        return dict(skipped="Swift compilation and nm require the iOS Simulator SDK")
    keyboard=(tests/"ios_keyboard_resize.rs").read_text()
    constants=keyboard[keyboard.index("const KEYBOARD_LINKS_SWIFT"):keyboard.index("#[test]")]
    helpers=keyboard[keyboard.index("fn repo_root()"):keyboard.index("fn run_on_sim(")]
    body=keyboard[keyboard.index("fn ios_keyboard_notifications_"):keyboard.index("    let sim = Simulator::fresh_named")]
    body=body.replace('include_str!("../../swift/HeaderSearch.swift")','include_str!("HeaderSearch.swift")')
    body=body.replace("    let kb_src = fs::read_to_string", """    let original=fs::read_to_string(swift_dir.join("App.swift")).unwrap();
    let app_src=emit(18,&original,&app_src);
    let kb_src = fs::read_to_string""")
    body=body.replace("&no_kb_harness).unwrap()", "emit(19,KEYBOARD_RESIZE_HARNESS_SWIFT,&no_kb_harness)).unwrap()")
    body=body.replace("!nm_text.contains", "k::ffi::at_fields_symbols(2,nm_text.as_bytes()).unwrap() && !nm_text.contains")
    body=body.replace('fs::write(&kb_path, kb).unwrap();','''let tag=SCRIPT.iter().position(|x|x.0==name).unwrap();
        fs::write(&kb_path,emit(u32::try_from(tag).unwrap(),&kb_src,kb)).unwrap();''')
    body=body.replace('        bin_path\n','        println!("compiled {name}");\n        bin_path\n')
    body+='    println!("compiled ios_keyboard_no_kb");\n}\n'
    slider=(tests/"slider.rs").read_text()
    s=slider[slider.index("fn slider_delivers"):slider.index("        let result = Command::")]
    s=s[:s.index("    let borrowed")] + s[s.index("    let source = fs::read_to_string"):]
    s=s.replace("[(source, 0), (seed, 42)]","[(&source, 0), (&seed, 42)]")
    s=s.replace("fs::write(&slider, swift).unwrap();","fs::write(&slider, emit(if expected==0 {0} else {17}, &source, swift)).unwrap();")
    s+='        println!("compiled slider-{expected}");\n    }\n}\n'
    tags=Path("oracle/probes.rs").read_text().split("const SCRIPT:")[1]
    driver='''use std::{path::{Path,PathBuf},fs,process::Command};
#[path="abi/fields.rs"] mod k;
fn emit(tag:u32,source:&str,expected:&str)->Vec<u8> {
    let mut dst=vec![0;expected.len()];
    let n=k::ffi::at_fields_swift(tag,source.as_bytes(),&mut dst).unwrap();
    assert_eq!(n,expected.len() as i64);
    assert_eq!(dst,expected.as_bytes());
    dst
}
fn main() {
    slider_delivers_snapped_input_then_one_change();
    ios_keyboard_notifications_resize_viewport_and_update_fold_host();
}
'''
    (work/"sdk.rs").write_text(driver+"const SCRIPT:"+tags+constants+helpers+body+s)
    shutil.copyfile(rust/"apple/swift/HeaderSearch.swift",work/"HeaderSearch.swift")
    env=dict(os.environ,CARGO_MANIFEST_DIR=str(rust/"apple/tool"),
             CLANG_MODULE_CACHE_PATH=str(work/"modules"),SWIFT_MODULE_CACHE_PATH=str(work/"modules"))
    cmd=["rustc","--edition=2021","sdk.rs","-o","sdk","-L","native=.","-l","static=fields",
         *libs(("exact_apple_tool","exact_scene","tempfile"))]
    run(cmd,env=env)
    with (work/"sdk.log").open("w") as f:
        p=subprocess.run([work/"sdk"],cwd=work,env=env,stdout=f,stderr=subprocess.STDOUT)
    log=(work/"sdk.log").read_text()
    compiled=[l.split()[1] for l in log.splitlines() if l.startswith("compiled ")]
    result=dict(command="./check.sh sdk",compiled=compiled,exit=p.returncode,executed_on_simulator=False)
    if p.returncode: result["output"]=log[-1600:].replace(str(work),"$TMPDIR").replace(str(rust),"$RUST_TREE")
    else: assert len(compiled)==20,log
    return result

if __name__=="__main__":
    import json
    result=compile_probes()
    print(result)
    (work/"reports"/"sdk.json").write_text(json.dumps(result,indent=2)+"\n")
    raise SystemExit(result.get("exit",0))

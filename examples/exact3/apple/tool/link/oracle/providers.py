"""Compare landed providers in the lead's combined ABI with Rust test inputs."""
from pathlib import Path
import json, os, shutil, sys
import integrate

root=Path.cwd()
work=integrate.work/"providers"
swift=integrate.tool/"src/build/swift_hooks.rs"
core=swift.with_name("core_product.rs")
capture=swift.with_name("captured_inputs.rs")
images=swift.with_name("images.rs")

def build():
    work.mkdir(exist_ok=True)
    os.environ["AT_WORK"]=str(work)
    if os.getenv("AT_SDKROOT"): os.environ["SDKROOT"]=os.environ["AT_SDKROOT"]
    try:
        os.chdir(root.parent)
        sys.path.insert(0,str(Path("oracle").resolve()))
        import combined
        groups=[r["group"] for r in combined.manifest() if list(combined.sources(r["group"]))]
        assert {"swift","core","link","ordering","packages"}.issubset(groups)
        result=combined.build(groups)
        result["pin"]=os.environ["K_PIN"]
    finally:
        os.chdir(root)
    Path("joined.json").write_text(json.dumps(result,indent=2)+"\n")
    (work/"abi").mkdir(exist_ok=True)
    shutil.copyfile(work/"joined/libat.a",work/"liblink.a")
    shutil.copyfile(work/"joined/abi/apple_join.rs",work/"abi/link.rs")
    return result

def add_swift():
    try:
        os.chdir(root.parent/"swift")
        sys.path.insert(0,str(Path("oracle").resolve()))
        import interface
        rows=interface.shared(swift.parent,False)
    finally:
        os.chdir(root)
    text=swift.read_text()
    name="pub(super) fn emit(&self, out: &mut String)"
    assert text.count(name)==1
    text=text.replace(name,name.replace("fn emit","fn stock_emit"))
    swift.write_text(text+"\n"+rows+Path("oracle/swift_provider.rs").read_text())

def add_capture():
    inputs=(root.parent/"capture/oracle/adapter/captured_inputs.rs").read_text()
    inputs=inputs[inputs.index("impl CapturedInputs"):inputs.index("    pub fn emit_worlds")]
    inputs=inputs.replace("k::","link_capture::").replace("(row & 1 != 0).then_some","let got=(row & 1 != 0).then_some")
    inputs=inputs[:inputs.rindex("    }")].rstrip()+""";
        let rust=Self::link_stock_plan(p,clock,scroll,companion,dialogs);
        assert_eq!(got.as_ref().map(|c|(c.clock,c.shown)),rust.as_ref().map(|c|(c.clock,c.shown)));
        got
    }
}
"""
    views=(root.parent/"selection/oracle/adapter/views.rs").read_text()
    bits=(root.parent/"capture/oracle/adapter/bridge.rs").read_text()
    bridge="""
mod link_capture {
    pub(super) use crate::build::swift_link::k::{at_capture_plan_inputs,at_capture_host};
    pub(super) mod views {
"""+views[:views.index("pub fn sites(")]+"""
    }
"""+bits[bits.index("pub(crate) fn bits"):bits.index("pub(crate) fn render")]+"""
}
"""
    text=capture.read_text()
    name="impl CapturedInputs {\n    pub fn for_plan("
    assert text.count(name)==1
    capture.write_text(text.replace(name,name.replace("for_plan","link_stock_plan"))+bridge+inputs)

def add_core():
    adapter=root.parent/"core/oracle/adapter"
    selection=(adapter/"selection.rs").read_text()
    bridge=(adapter/"bridge.rs").read_text()
    state=selection[selection.index("fn state("):selection.index("fn load(")]
    words=bridge[bridge.index("fn output("):bridge.index("fn concat")]
    bits=bridge[bridge.index("fn bits("):bridge.index("fn own(")]
    with core.open("a") as f:
        f.write("""
#[cfg(test)]
mod link_provider {
    use super::*;
    use crate::build::swift_link::k;
"""+bits+words+"impl Selected {"+state+"}\n"+Path("oracle/core_provider.rs").read_text()+"}\n")

if __name__=="__main__":
    assert (integrate.work/"owned").exists(), "run ./check.sh first"
    proof=build()
    integrate.work=work
    os.environ["LINK_LIB"]=str(work)
    original={p:p.read_bytes() for p in [swift,images,core,capture]}
    try:
        integrate.install()
        add_swift()
        add_core()
        add_capture()
        tests=swift.with_name("swift_link_tests.rs")
        assert tests.read_bytes()==(integrate.source/"src/build/swift_link_tests.rs").read_bytes()
        result=integrate.suite("providers","exact-apple-tool",["--lib"],["swift_link::tests::","link_provider::","link_provider_catalogue"])
        log=(work/"providers.log").read_text()
        assert result["status"]==0 and result["passed"] and not result["ignored"]
        for name in ["video_retirement_forwards_the_departure_only_when_video_is_linked",
                    "only_a_product_with_a_switch_reaches_scene_switch","link_provider_catalogue","link_provider::link_core_state"]:
            assert name+" ... ok" in log,name
        Path("providers.json").write_text(json.dumps(dict(join=proof["sha256"],suite=result),indent=2)+"\n")
    finally:
        for p,data in original.items(): p.write_bytes(data)
        integrate.restore()

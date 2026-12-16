"""Stage the pinned tests unchanged and replace the six modules in scratch."""
from pathlib import Path
import os,shutil
here=Path(__file__).parent

def adapter(name): return (here/(name+".in")).read_text()

def install(rust,S):
    work=S/"integration"
    if work.exists():shutil.rmtree(work)
    work.mkdir()
    for folder in ("gpu","game"):
        shutil.copytree(rust/folder,work/folder,ignore=shutil.ignore_patterns("target",".git"))
    for item in rust.iterdir():
        if item.is_dir() and item.name not in ("gpu","game","target",".git"):
            (work/item.name).symlink_to(item.resolve(),target_is_directory=True)
    crate=work/"gpu/vulkan"
    src=crate/"src"
    # Cargo shares artifacts between the stock and scratch workspaces
    # under the lane target. Give the native link unit a distinct key.
    manifest=crate/"Cargo.toml"
    manifest.write_text(manifest.read_text().replace("[features]",'[features]\ndefault = ["access-link"]\naccess-link = []'))
    build=crate/"build.rs"
    text=build.read_text().replace("fn main()","fn original()")
    build.write_text(text+'''
fn main(){
    original();
    let dir=std::env::var("GV_ACCESS_LIB").unwrap();
    println!("cargo:rerun-if-changed={dir}/libunit.a");
    println!("cargo:rustc-link-search=native={dir}");
    println!("cargo:rustc-link-lib=static=unit");
}
''')
    with (src/"ffi.rs").open("a") as f:
        f.write('\n#[allow(dead_code)]\npub(crate) mod laser {include!(concat!(env!("GV_ACCESS_LIB"),"/abi/unit.rs"));}\n')
    path=src/"hazards.rs"
    h=path.read_text()
    state=h[h.index("#[derive(Clone, Copy, Debug, Default)]"):h.index("impl State {")]
    enter=(here.parent/"enter.in").read_text().split("#[test]")[0]
    enter=enter[:enter.index("        let mut reference")]+"        let mut q=before;let code=laser::gv_access_enter(&mut q).unwrap();\n"+enter[enter.index("        self.layout="):]
    raw=h[h.index("pub(super) fn buffer_barrier("):h.index("pub(super) const TRANSFER_WRITE")].replace("pub(super) fn buffer_barrier","fn raw_barrier").replace("&ffi::Buffer","vk::Buffer").replace("buffer.raw()","buffer")
    constants=h[h.index("pub(super) const TRANSFER_WRITE"):]
    constants=constants[:constants.index("    match stages {")]+'''    let mut q=[9+stages as u64,0,0];
    assert_eq!(laser::gv_access_scope(&mut q).unwrap(),0);
    Stage::from_raw(q[1])
}
'''+constants[constants.index("pub(super) const COLOR"):]
    h=h.replace("use std::collections::BTreeMap;", "").replace("type Subresource = (u32, u32, u32);", "")
    path.write_text(h[:h.index("/// The stages")]+"#[cfg(test)]\n"+h[h.index("const STAGES"):h.index("/// One subresource")]+
                    "#[cfg(test)]\n"+state+"#[cfg(test)]\n"+enter+adapter("hazards")+raw+constants)
    path=src/"transfer.rs"
    t=path.read_text()
    path.write_text(t[:t.index("const CHUNK")]+t[t.index("#[derive(Clone, Copy, PartialEq, Eq)]"):t.index("impl Belt {")]+adapter("transfer"))
    path=src/"timestamps.rs"
    t=path.read_text()
    path.write_text(adapter("timestamps")+adapter("ticket")+t[t.index("#[cfg(test)]"):])
    (src/"ffi/legacy_barriers.rs").write_text(adapter("legacy"))
    (src/"ffi/buffer.rs").write_text(adapter("buffer"))
    (src/"ffi/timestamps.rs").write_text(adapter("query"))
    path=src/"ffi.rs"
    context=path.read_text().replace("    pub native_loss:", "    access_ticket: std::cell::Cell<u64>,\n    pub native_loss:")
    context=context.replace("            native_loss: Default::default(),","            access_ticket:Default::default(),\n            native_loss: Default::default(),")
    context=context.replace("pub native_loss: std::cell::Cell<bool>", "pub native_loss: AccessLoss")
    context=context.replace("result == vk::Result::ERROR_DEVICE_LOST && !self.native_loss.replace(true)", "self.access_observation(result)")
    context=context.replace("if self.idle_wait.get_mut().is_some() {", "if !self.access_can_release() {")
    path.write_text(context+adapter("effect"))
    path=src/"ffi/commands.rs"
    commands=path.read_text()
    commands=commands.replace("    type InFlight;","""    type InFlight;
    fn access_pool(_: &Self::InFlight, shared: &RefCell<SharedPool>) -> vk::CommandPool {
        shared.borrow().handle()
    }""")
    commands=commands.replace("        type InFlight = (Self, vk::CommandPool);","""        type InFlight = (Self, vk::CommandPool);
        fn access_pool(owner: &Self::InFlight, _: &RefCell<SharedPool>) -> vk::CommandPool {
            owner.1
        }""")
    assert commands.count("fn access_pool(")==2
    path.write_text(commands+adapter("commands"))
    path=src/"generation.rs"
    # presentation.rs includes generation.rs directly with a unit-returning
    # mock. Only the device module has the fallible completion adapter.
    (src/"access_generation.rs").write_text(path.read_text().replace("self.complete_front();","self.complete_front()?;"))
    path=src/"lib.rs"
    s=path.read_text().replace("mod generation;", '#[path="access_generation.rs"]\nmod generation;')
    a=s.index("        let f = self.flight.pop_front().unwrap();",s.index("    fn complete_front"))
    b=s.index("        #[cfg",a)
    s=s[:a]+adapter("front")+s[b:]
    s=s.replace("fn complete_front(&mut self) {","fn complete_front(&mut self) -> Result<(),vk::Result> {")
    s=s.replace("self.complete_front();","if let Err(e)=self.complete_front(){break Err(e);}")
    s=s.replace("self.publish_faults(self.completed);","self.publish_faults(self.completed);Ok(())",1)
    for accepted in (False,True):
        indent=" "*(8 if accepted else 16)
        start=indent+"self.flight.push_back(Flight {"
        pos=s.index(start, s.index("self.belt.accepted(&transfers);") if accepted else 0)
        bind=indent+"let transfers=transfers.bind_flight(serial,encoder.access_identity(),"+str(accepted).lower()+");\n"
        bind+=indent+"let ts_sub=ts_sub.map(|s|s.bind_flight(transfers.flight_header()));\n"
        s=s[:pos]+bind+s[pos:]
    path.write_text(s)
    return work

if __name__=="__main__":install(Path(os.environ["RUST_TREE"]),Path(os.environ["CARGO_TARGET_DIR"])/"vulkan_access")

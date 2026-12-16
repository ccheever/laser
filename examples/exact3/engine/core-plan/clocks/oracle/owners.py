"""Use the lead's shared K records, operations and immutable snapshot owner."""
from pathlib import Path
import sys
import shutil


sys.path.insert(0, str(Path("..").resolve()))
from session.oracle.source import evaluator, live_owner, timer_owner
from session.oracle.adapter.timer_overlay import install_table
from session.oracle.adapter.image_overlay import install_image
from session.oracle.adapter.overlay import replace
from session.oracle.adapter.live_overlay import install_snapshot, install_session_pages

OWNERS = [("live", "CpLiveStore", "cpl_", live_owner),
          ("timer", "CpTimerStore", "cpt_", timer_owner)]


def build_owners(work, run, laser):
    provider=work/"provider"
    provider.mkdir(exist_ok=True)
    for path in [Path("../types.lsrk"), *Path("../shared").glob("*.lsrk")]:
        (provider/path.name).write_bytes(path.read_bytes())
    for module in ("live", "timer", "run", "image", "context", "presentation"):
        path=f"provider/{module}_tests.lsrk"
        run(2,laser,"test",path,expected=(work/path).read_text().count("pub fn test_"))
    for name, owner, prefix, source in OWNERS:
        # --owner requires executable bodies in the entry module. Use
        # the session generator and import the defining records directly.
        module=f"{name}_types.lsrk"
        declaration=(provider/module).read_text()
        body=source()
        assert body.count(declaration)==1
        (work/module).write_text(declaration)
        names=["CpLiveImage"] if name=="live" else ["CpTimerWords", "CpTimerEdit"]
        imports="".join(f'from "{module}" import {record}\n' for record in names)
        (work/f"{name}.lsrk").write_text(imports+body.replace(declaration, ""))
        run(1, laser, "build", f"{name}.lsrk", "--release", "--lean", "--owner", owner,
            "--symbol-prefix", prefix, "--emit-abi", "abi", "--static-lib", f"abi/lib{name}.a")


def dispatch(impl, work):
    # The entry points come from the session's build. The shared modules
    # are ordinary executable K imports for this non-owner library.
    schema=Path("../types.lsrk")
    assert impl.startswith(schema.read_text())
    impl=impl[len(schema.read_text()):]
    shutil.copyfile(schema,work/"types.lsrk")
    for name in ("image_types", "image", "run_types", "run", "context", "presentation"):
        shutil.copyfile(f"../shared/{name}.lsrk", work/f"{name}.lsrk")
    imports = """from "image_types.lsrk" import CpImageSlot
from "image_types.lsrk" import CpImageReads
from "image.lsrk" import cp_image_reads
from "image.lsrk" import cp_image_insert
from "image.lsrk" import cp_image_read
from "image.lsrk" import cp_image_find
from "run_types.lsrk" import CpRunLink
from "run_types.lsrk" import CpRunCall
from "run.lsrk" import cp_run_link
from "run.lsrk" import cp_run_resolve
from "run.lsrk" import cp_run_start
from "run.lsrk" import cp_run_answer
"""
    session=Path("../session")
    wrappers=[(session/(name+".lsrk")).read_text() for name in ("run","image","presentation")]
    live=(session/"live_store.lsrk").read_text()
    wrappers.append(live[live.index("pub fn cp_session_live_count"):live.index("// A continuation")])
    # The debug writer is private to core-eval. Build the public timer
    # provider with that writer, as specified by the lead in EXPORTS.md.
    text=Path("vendor/base/006/text.lsrk")
    assert impl.count(text.read_text())==1
    impl=impl.replace(text.read_text(),"")
    shutil.copyfile(text,work/"text.lsrk")
    imports+='from "text.lsrk" import base_validate, base_case\n'
    (work/"boot_error.lsrk").write_text('from "text.lsrk" import base_case\n'+
        evaluator()+"\n"+Path("../shared/boot_error.lsrk").read_text())
    imports+='from "boot_error.lsrk" import cp_timer_boot_error\n'
    wrappers.append("""pub fn cp_clocks_case(s: Slice[u8], upper: bool, edit dst: Slice[u8]) -> i64:
\treturn base_case(s:, upper:, edit dst:)

pub fn cp_clocks_boot_wire(trap: Slice[u64], text: Slice[u8], edit dst: Slice[u8]) -> u32:
\treturn cp_timer_boot_error(trap:, text:, edit dst:)
""")
    imports+=Path("bindings/live.lsrk").read_text()+"\n"
    return imports+impl+"\n"+"\n".join(wrappers).replace("pub fn ", "@export_abi\npub fn ")


def swap(path, before, after):
    text = path.read_text()
    assert text.count(before)==1, (path, before)
    path.write_text(text.replace(before, after))


def install(root):
    # All substitutions are confined to the scratch tree. Start from the
    # same projection fields as the lead's install_timers.
    state = root/"src/state.rs"
    directory = root/"src/state"
    timers = directory/"timers.rs"
    swap(timers, "    words: [u64; 7],\n    text: Vec<u8>,\n    pub(super) armed:",
         "    pub(super) words: [u64; 7],\n    text: Vec<u8>,\n    pub(super) armed:")
    swap(timers, "    fn project(&mut self)", "    pub(super) fn project(&mut self)")
    install_table(state, directory, replace, session_abi=True)
    swap(timers, "k::cp_timer_boot_error(", "k::cp_clocks_boot_wire(")
    swap(timers, "dst.resize(dst.len() * 2, 0);", """let next = dst.len().saturating_mul(2).min(u32::MAX as usize);
            assert!(next > dst.len(), "timer diagnostic exceeds a single binding loan");
            dst.resize(next, 0);""")
    assert "let detail = format!(" not in timers.read_text()
    install_snapshot(root, replace, session_abi=True)
    install_session_pages(root, replace)
    live=root/"src/live_time.rs"
    # The shared single-slice equality cannot take a field above u32::MAX.
    # Retain its K comparisons and lend each large field in separate pages.
    replace(root/"src/live_bridge.rs", "impl PartialEq for TimeContext", "#[allow(unused_imports, dead_code)]", "")
    swap(live, 'include!("live_bridge.rs");',
         Path("oracle/adapter/context.rs").read_text()+'\ninclude!("live_bridge.rs");')
    for method in ("open","reply"):
        swap(live, "k::cp_present_"+method, "k::cp_clocks_present_"+method)
    # The rest of CpSession stays external. Bind its optional table
    # directly and use exactly the same timer_view and TimerBatch methods.
    bridge = directory/"timer_bridge.rs"
    replace(bridge, "// A K request opens", "impl Port {", "")
    shutil.copyfile("oracle/adapter/port.rs", directory/"port.rs")
    swap(state, "mod timers;", "mod timers;\nmod port;")
    swap(state, "    timers: Box<[timers::TimerSlot]>,",
         "    session_port: Option<port::Port>,\n    timers: Box<[timers::TimerSlot]>,")
    swap(timers, "    let mut slots = Vec::with_capacity(p.timers.len());",
         "    state.session_port.get_or_insert_with(port::Port::new);\n    let mut slots = Vec::with_capacity(p.timers.len());")
    swap(timers, "    match k::cp_clocks_batch(state.timers.len() as u64, false, state.run.is_some())",
         "    let run = port::evaluator(state.run);\n    match k::cp_clocks_batch(state.timers.len() as u64, false, run.is_some())")
    swap(timers, "let run = state.run.unwrap();", "let run = run.unwrap();")
    swap(timers, "true, state.run.is_some()", "true, port::evaluator(state.run).is_some()")
    # The full session routes rescheduling through op 53. Here the original
    # host caller still delegates that operation to cp_reschedule_live.
    marker = "#[cfg(test)]\nmod tests"
    swap(timers, marker, Path("oracle/adapter/reschedule.rs").read_text()+"\n"+marker)
    swap(state, "timers::reschedule_live(&self.plan.timers[index],",
         "timers::reschedule_live(state.session_port.as_ref().unwrap(), index, &self.plan.timers[index],")
    if "fn cp_clock_probe_timers" in timers.read_text():
        swap(timers, "reschedule_live(&p.timers[0], slot,",
             "reschedule_live(s.session_port.as_ref().unwrap(), 0, &p.timers[0], slot,")
    install_image(state, directory, replace)
    image = directory/"image_bridge.rs"
    image.write_text(image.read_text().replace("native::ffi::","crate::clock_abi::"))
    # The unported actions supply pairs in declaration order. Lookup in K
    # requires only their ids and can run before a timer owner is opened.
    swap(state, "self.state.session_port.as_ref().unwrap().direct(id,", "port::direct(id,")


def link(script, abi, probe):
    # Only the probe binding logs returns. Neither stock nor the final
    # integration run receives that instrumentation.
    lines = []
    for name, *_ in OWNERS:
        binding = name
        if probe:
            body = (abi/f"{name}.rs").read_text()
            marker = "        Ok(pair as u32)"
            assert body.count(marker)==1
            body = body.replace(marker, f'        eprintln!("KCALL cp_{name}_op_{{arg_op}}");\n'+marker)
            binding = name+"_probe"
            (abi/f"{binding}.rs").write_text(body)
        lines.append(f'''    println!("cargo:rustc-link-lib=static={name}");
    println!("cargo:rerun-if-changed={{}}/lib{name}.a", env!("CLOCK_ABI"));
    println!("cargo:rerun-if-changed={{}}/{binding}.rs", env!("CLOCK_ABI"));
    std::fs::copy(concat!(env!("CLOCK_ABI"),"/{binding}.rs"),std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("{name}.rs")).unwrap();''')
    return script.replace("fn main() {", "fn main() {\n"+"\n".join(lines))

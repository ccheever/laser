def stage(crate):
    src = crate/"src"
    lib=(src/"lib.rs").read_text()
    context=(src/"ffi.rs").read_text()
    observe=context[context.index("    pub fn observe(&self"):context.index("    fn inject(&self, _point")]
    reap=lib[lib.index("    fn reap(&mut self)"):lib.index("        while self\n            .retired",lib.index("    fn reap(&mut self)"))]
    (src/"gv_retire.rs").write_text("impl Context{"+observe+"} impl Queue{"+reap+"status} }")
    h = (src/"hazards.rs").read_text()
    resources=(src/"resources.rs").read_text()
    method=resources[resources.index("    pub fn range("):]
    (src/"gv_range.rs").write_text("impl Texture{"+method[:method.index("\n    }")+6]+"}")
    h = h.replace("fn enter(", "fn reference_enter(")
    (src/"gv_hazards.rs").write_text(h+Path("oracle/enter.in").read_text()+Path("oracle/overlay.in").read_text())
    lower = (src/"ffi/legacy_barriers.rs").read_text()
    ticks = (src/"timestamps.rs").read_text()
    ticks = ticks[ticks.index("pub(super) fn convert_ticks"):].replace("fn convert_ticks(", "fn reference_ticks(")
    transfer = (src/"transfer.rs").read_text()
    reserve = transfer[transfer.index("const CHUNK"):transfer.index("pub(super) enum Read")]+transfer[transfer.index("impl Transfers {"):transfer.index("    pub fn prepare(")]+"}\n"
    (src/"gv_ticks.rs").write_text(ticks+Path("oracle/ticks.in").read_text())
    (src/"gv_transfer.rs").write_text(reserve+Path("oracle/transfer.in").read_text())
    for source,dest,extra in [("timestamps","gv_pool",Path("oracle/pool.in").read_text()),("ffi/timestamps","gv_pool_ffi","")]:
        body=(src/(source+".rs")).read_text().replace("//!", "//")
        (src/(dest+".rs")).write_text(body+extra)
    host=Path("oracle/pool_host.in").read_text().replace("pub struct Context {","pub struct Context {pub events:RefCell<Vec<[u64;12]>>,pub trace:RefCell<trace::Trace>,").replace("    pub mod timestamps {",Path("oracle/encoder.in").read_text()+"    pub mod timestamps {")
    (src/"gv_belt.rs").write_text(transfer+Path("oracle/belt.in").read_text())
    return '#[path="../src/gv_ticks.rs"] mod ticks;\n#[path="../src/gv_transfer.rs"] mod transfer;\n#[path="../src/gv_hazards.rs"] mod hazards;\nuse ash::vk;\n'+lower[lower.index("use crate::hazards"):lower.index("#[derive(Default)]")]+Path("oracle/lower.in").read_text()+host+Path("oracle/observer.in").read_text()+Path("oracle/retire.in").read_text()+Path("oracle/batches.in").read_text()+Path("oracle/windows.in").read_text()+'#[path="../src/gv_belt.rs"] mod belt;\n'

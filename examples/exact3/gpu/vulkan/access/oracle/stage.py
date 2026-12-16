def stage(crate):
    src = crate/"src"
    h = (src/"hazards.rs").read_text()
    h = h[h.index("pub(super) type Stage"):h.index("#[derive(Default)]\npub(super) struct Hazards")] + h[h.index("pub(super) const TRANSFER_WRITE"):]
    h = h.replace("fn enter(", "fn reference_enter(")
    (src/"gv_hazards.rs").write_text("use ash::vk;\nuse exact_gpu_device::Stages;\n"+h+Path("oracle/enter.in").read_text())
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
    return '#[path="../src/gv_ticks.rs"] mod ticks;\n#[path="../src/gv_transfer.rs"] mod transfer;\n#[path="../src/gv_hazards.rs"] mod hazards;\nuse ash::vk;\n'+lower[lower.index("use crate::hazards"):lower.index("#[derive(Default)]")]+Path("oracle/lower.in").read_text()+Path("oracle/pool_host.in").read_text()+Path("oracle/batches.in").read_text()

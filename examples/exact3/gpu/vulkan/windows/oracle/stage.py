def stage(crate):
    src=crate/"src/ffi"
    swap=(src/"swapchain.rs").read_text()
    draw=(src/"present_draw.rs").read_text()
    chain=(src/"swapchain/chain.rs").read_text()
    surf=(src/"swapchain/surface.rs").read_text()
    body=swap[swap.index("fn pre_transform("):swap.index("impl Configuration {")]
    body+=draw[draw.index("#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]\n#[repr(u32)]"):draw.index("/// RAII checkout")]
    body+="impl Chain {\n"+chain[chain.index("    fn answered("):chain.index("    pub fn present<")]+"}\n"
    config=surf[surf.index("        let caps = newest"):surf.index("    pub fn chain(")]
    config=config[:config.index("        })\n    }",config.index("Ok(Configuration"))+16]
    body+=Path("oracle/config.in").read_text().replace("// CONFIG",config)
    begin=surf.index("        let modes = [",surf.index("    pub fn chain("))
    body=body.replace("// MODE CHAIN",surf[begin:surf.index("        // The driver stands",begin)])
    body=body.replace("// ACCESSORS",swap[swap.index("impl Configuration {"):swap.index("impl Context {")])
    if Path("oracle/measure.in").exists(): body+=Path("oracle/measure.in").read_text()
    body=body.replace("// CONSTANTS",draw[draw.index("pub(crate) const PRESENT_VS"):draw.index("#[derive(Clone")])
    body=body.replace("// LEASE",draw[draw.index("struct SetLease"):draw.index("/// Per-submission")])
    body=body.replace("// POOLS",draw[draw.index("    fn grow_pool"):draw.index("    fn ensure_pipeline")])
    body=body.replace("    impl PresentDrawer {",draw[draw.index("const PRESENT_POOL_CHUNK"):draw.index("/// Executor-owned")]+"    impl PresentDrawer {")
    body=body.replace("// ROTATION ENUM", draw[draw.index("#[derive(Clone"):draw.index("impl PresentRotation")])
    body=body.replace("// TRANSFORM TEST",swap[swap.index("#[cfg(test)]\nmod pre_transform_tests"):])
    body=body.replace("// ROTATION TEST",draw[draw.index("#[test]"):draw.index("    #[test]\n    fn present_drawer")])
    body=body.replace("// ORIGINAL DRAWER",draw[draw.index("use exact_gpu_device::Size;"):draw.index("#[cfg(test)]\nmod tests")])
    xlib=(src/"xlib.rs").read_text()
    body=body.replace("// XLIB",xlib[xlib.index("pub(crate) struct Window"):])
    prefix=""
    body=body.replace("// ENUMERATE",swap[swap.index("fn enumerate<"):swap.index("#[cfg(test)]\nmod pre_transform_tests")])
    if "// ORIGINAL CHAIN" in body:
        ffi=(src.parent/"ffi.rs").read_text()
        body=body.replace("// OBSERVE ONCE",ffi[ffi.index("    pub fn observe("):ffi.index("    fn inject(",ffi.index("    pub fn observe("))])
        body=body.replace("// SELECT MODES",swap[swap.index("    fn selects_modes("):swap.index("    pub fn new(")])
        sync=swap[swap.index("    pub fn binary("):swap.index("    pub fn fixed_fifo(")].rsplit("#[cfg",1)[0]
        body=body.replace("// SYNC METHODS",sync)
        bound=next(l.split("const ",1)[1] for l in (src.parent/"present.rs").read_text().splitlines() if "const BOUND:" in l)
        prefix="trait Mode {const PACED:bool;} mod present {use std::time::Duration; pub const "+bound+"}\n"
        methods=chain[chain.index("    pub fn acquire("):chain.index("    pub fn past_timing(")].rsplit("#[cfg",1)[0]
        body=body.replace("// ORIGINAL CHAIN",methods)
        query=chain[chain.index("    pub fn past_timing("):chain.index("    fn next_image(")]
        query=query.replace("ash::google::display_timing::Device","Timing")
        timing_case=Path("oracle/timing.in").read_text().replace("// PAST TIMING",query)
        body=body.replace("    struct Mode<const",timing_case+"    struct Mode<const")
        support=crate/"tests/support"
        b=(support/"surface_boundary.rs").read_text()
        boundary=b[b.index("#[derive(Debug)]"):b.index("impl Boundary {\n    fn wait_site")]+b[b.index("impl Boundary {\n    pub fn outstanding_fences"):]
        boundary=boundary.replace("pub(crate) fn queued(","fn rust_queued(").replace("pub fn answer(","fn rust_answer(").replace("pub fn simulated_wait(","fn rust_simulated_wait(")
        timing=(support/"timing_script.rs").read_text()
        boundary="mod timing {"+timing[:timing.index("#[test]")]+"} use timing::TimingScript;\n"+boundary
        present=(src.parent/"present.rs").read_text()
        pacing=(src.parent/"pacing.rs").read_text()
        state=pacing[pacing.index("const SECOND:"):pacing.index("const POLL_INTERVAL:")]
        state+=pacing[pacing.index("#[derive(Clone, Copy, Debug)]"):pacing.index("impl UpdateSink {")]
        start=pacing.index("    fn observe(&self, request:")
        state+="impl UpdateSink {\n"+pacing[start:pacing.index("    /// Reports an asynchronous",start)]+"}\n"
        body=body.replace("// PACING STATE",state)
        start=pacing.index("                    let resume = state.rearm(now);",pacing.index("if let Some(update) = state.pending.take()"))
        body=body.replace("// TAKE UPDATE",pacing[start:pacing.index("                    drop(state);",start)])
        limits=(src.parent/"preflight/limits.rs").read_text()
        body=body.replace("// FORMAT SNAPSHOTS",limits[limits.index("#[derive(Default)]"):limits.index("const VERTEX_FORMATS")])
        body=body.replace("// SURFACE ROWS",present[present.index("struct Slot {"):present.index("#[derive(Clone, Copy)]\npub(super) struct Picture")])
        body=body.replace("// SLOT ACQUIRE",present[present.index("    fn acquire("):present.index("    // The queue idle")])
        body=body.replace("// REPLACE SURFACE",present[present.index("    fn replace("):present.index("    pub fn touched(")])
        submit=present.index("            let (slot, _) = chain.pending.take()")
        body=body.replace("// SUBMIT ACQUISITION",present[submit:present.index("            if batch.loss.is_some()",submit)].replace("self.serial","serial"))
        body=body.replace("// PICTURE TYPES",present[present.rindex("#[derive",0,present.index("pub(super) struct Picture")):present.index("#[cfg",present.index("pub(super) struct Presentation"))])
        body=body.replace("// HANDOFF RECORDS",present[present.index("struct Slot {"):present.index("struct Swapchain {")])
        parts=present[present.index("let parts = (|| {"):present.index("        match parts {")]
        body=body.replace("// HANDOFF BODY",parts.replace("let parts =", "let parts:Result<_,ffi::Error> ="))
        left=present[present.index("pub(super) fn left"):present.index("/// The host call")]
        prefix=prefix[:-2]+" use std::time::Instant; use ash::vk::Result as R; "+left+"} mod trace { pub struct Trace; }\n"
        capacity=next(l.split("const ",1)[1] for l in (src.parent/"timing.rs").read_text().splitlines() if "const MAX_TIMING_INFOS:" in l)
        prefix+="mod timing { pub const "+capacity+"}\n"
        body=body.replace("// RELEASE",present[present.index("#[derive",present.index("/// The rule a swapchain")):present.index("/// How long one closure")])
        boundary=boundary.replace("pub fn present_fence(","fn rust_present_fence(").replace("pub fn simulated_reset(","fn rust_simulated_reset(")
        boundary=boundary.replace("pub fn check_releases(","pub fn stock_check_releases(")
        body=body.replace("// BOUNDARY",boundary+Path("oracle/lifetime.in").read_text())
        host=(support/"host_window.rs").read_text()
        body=body.replace("// HOST FAULTS",host[host.index("#[derive"):])
        front=(src/"surface_tests.rs").read_text()
        body=body.replace("// FRONT",front[front.index("pub(super) struct FrontImage"):front.index("/// A native window")])
        angles=(support/"surface_rotation.rs").read_text()
        body=body.replace("// QUADRANTS",angles[angles.index("const RED"):angles.index("fn boundary")]+angles[angles.index("fn quadrants"):angles.index("/// Uploads")])
    (crate/"src/gv_windows.rs").write_text(body)
    return prefix+'#[path="../src/native_result.rs"] mod native_result;\n#[path="../src/convert.rs"] mod convert;\n#[path="../src/gv_windows.rs"] mod windows;\n'

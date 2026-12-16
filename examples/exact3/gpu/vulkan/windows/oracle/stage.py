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
        bound=next(l.split("const ",1)[1] for l in (src.parent/"present.rs").read_text().splitlines() if "const BOUND:" in l)
        prefix="trait Mode {const PACED:bool;} mod present {use std::time::Duration; pub const "+bound+"}\n"
        methods=chain[chain.index("    pub fn acquire("):chain.index("    pub fn past_timing(")].rsplit("#[cfg",1)[0]
        body=body.replace("// ORIGINAL CHAIN",methods)
    (crate/"src/gv_windows.rs").write_text(body)
    return prefix+'#[path="../src/native_result.rs"] mod native_result;\n#[path="../src/convert.rs"] mod convert;\n#[path="../src/gv_windows.rs"] mod windows;\n'

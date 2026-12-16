def initial(crate):
    src=crate/"src"
    lim=(src/"preflight/limits.rs").read_text()
    pipe=(src/"preflight/pipelines.rs").read_text()
    pre=(src/"preflight.rs").read_text()
    text=lim[lim.index("const BINDING_ALIGNMENT"):lim.index("impl Formats")]
    text+=lim[lim.index("pub(super) fn check_compute_workgroup_size"):lim.index("/// Refuses a pipeline layout")]
    text+="impl Preflight {\n"+pipe[pipe.index("    pub(super) fn texture"):pipe.index("    /// Refuses a target")]
    text+=pre[pre.index("    fn index_values"):pre.index("    /// Refuses a draw that can sample")]+"}\n"
    (src/"gv_admit.rs").write_text(Path("oracle/limits.in").read_text()+text)
    return '#[path="../src/convert.rs"] mod cv;\n#[path="../src/gv_admit.rs"] mod admit;\n'

def stage(crate):
    # The original production dependency is target-specific. The oracle
    # uses the same package as a dev-dependency on non-Vulkan hosts.
    manifest=crate/"Cargo.toml"
    content=manifest.read_text()
    dep='exact-gpu-manifest = { path = "../manifest" }'
    if dep not in content.split("[dev-dependencies]")[1]:
        manifest.write_text(content.replace("[dev-dependencies]", "[dev-dependencies]\n"+dep))
    text="extern crate bridge;\n"+initial(crate)
    fixture=(crate/"tests/support/preflight_tests.rs").read_text()
    fixture=fixture[fixture.index("fn limits()"):fixture.index("#[test]")]
    inline=(crate/"src/preflight/limits.rs").read_text()
    fixture+="use exact_gpu_manifest::vulkan::StageInterface;"+inline[inline.index("fn f16_artifact()"):inline.index("    #[test]")]
    text+=Path("oracle/extended.in").read_text()+Path("oracle/probe.in").read_text()+Path("oracle/stream.in").read_text()
    text+="mod fixtures { use super::*;"+fixture.replace("fn ","pub fn ")+"}"
    text+=Path("oracle/host.in").read_text()
    original=(crate/"src/preflight.rs").read_text()
    for name in ("limits","pipelines"):
        original=original.replace(f"mod {name};",f'#[path="preflight/{name}.rs"] mod {name};')
    astc=(crate/"tests/astc_zero_init.rs").read_text()
    cases=["let g=1;",astc[astc.index("const ASTC_SOLID_BLOCK"):astc.index("    match VulkanDevice")],
           astc[astc.index("let tex ="):astc.index("            dev.submit")],"replay_frame(&frame,&d);",
           astc[astc.index("let tex =",astc.index("fn vulkan_mip")):astc.index("    // 1.")]]
    for name in ("bad_multi","bad_scissor","good"):
        start=astc.index(f"let {name} =")
        cases+=[astc[start:astc.index("dev.submit",start)],f"replay_frame(&{name},&d);"]
    body=original+Path("oracle/adapter/pipeline.in").read_text()+Path("oracle/frames.in").read_text()+Path("oracle/maps.in").read_text()+Path("oracle/buffer.in").read_text()+Path("oracle/draw.in").read_text()
    body+=Path("oracle/adapter/dispatch.in").read_text()+Path("oracle/selection.in").read_text()+Path("oracle/names.in").read_text()
    body+=Path("oracle/view.in").read_text()
    body+="#[test] fn astc_frames(){ let d=fixture_queue();"+"".join(cases)+"}"
    (crate/"src/gv_queue.rs").write_text(body)
    return text

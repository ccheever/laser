def stage(crate):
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

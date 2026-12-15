def stage(crate):
    src=crate/"src"
    lib=(src/"lib.rs").read_text()
    gen=(src/"generation.rs").read_text()
    host=(src/"host.rs").read_text()
    code=lib[lib.index("    fn reap("):lib.index("    fn complete_front(")]
    code+=gen[gen.index("    pub(super) fn publish_faults"):gen.index("\n}\n\n/// Retries")]
    code+=host[host.index("    pub fn offscreen_target"):host.index("    /// Safe registration")]
    (src/"gv_queue.rs").write_text(Path("oracle/queue.in").read_text()+"\nimpl Queue {\n"+code+"\n}\n")
    return '#[path="../src/gv_queue.rs"] mod queue;\n'

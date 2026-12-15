def stage(crate):
    src=crate/"src"
    s=(src/"pacing.rs").read_text()
    code=s[s.index("#[derive(Clone, Copy, Debug)]\npub struct DisplayUpdate"):s.index("/// A Vulkan update does not bind")]
    worker=(src/"pacing/worker.rs").read_text()
    code+=worker[worker.index("pub(crate) const ALOOPER"):worker.index("pub(crate) trait Control")]
    code+=s[s.index("const SECOND"):s.index("const POLL_INTERVAL")]
    (src/"gv_clock.rs").write_text(Path("oracle/clock.in").read_text()+code)
    return '#[path="../src/gv_clock.rs"] mod clock;\n'

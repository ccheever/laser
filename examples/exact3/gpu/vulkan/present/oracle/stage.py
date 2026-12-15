def stage(crate):
    src=crate/"src/present.rs"
    s=src.read_text()
    acquire=s[s.index("    fn acquire("):s.index("    fn touched(")]
    (crate/"src/gv_acquire.rs").write_text(Path("oracle/acquire.in").read_text()+"\nimpl Swapchain {\n"+acquire+"}\n")
    s=s.replace("fn queued(","fn rust_queued(").replace("    fn check_extent(","    fn rust_extent(")
    s+=Path("oracle/queued.in").read_text()
    src.write_text(s)
    body=(crate/"tests/presentation.rs").read_text()
    return body[body.index("use ash::vk;"):]+'\n#[path="../src/gv_acquire.rs"] mod acquire_cases;\n'

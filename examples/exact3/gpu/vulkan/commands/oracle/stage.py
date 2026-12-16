def stage(crate):
    src=crate/"src"
    enc=(src/"encode.rs").read_text()
    render=(src/"render.rs").read_text()
    borrowed=(src/"ffi/borrowed.rs").read_text()
    code=enc[enc.index("pub(super) enum Work"):enc.index("#[cfg(test)]\nmod compressed_zero")]
    code+=render[render.index("fn viewport("):render.index("/// What a draw reads")]
    code+=borrowed[borrowed.index("fn check_presentation"):borrowed.index("impl Target {")]
    fixture=(src/"ffi/borrowed/tests.rs").read_text()
    code+=fixture[fixture.index("fn source()"):fixture.index("#[test]")]
    (src/"gv_commands.rs").write_text(Path("oracle/commands.in").read_text()+code)
    return '#[path="../src/gv_commands.rs"] mod commands;\n'

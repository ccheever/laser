from pathlib import Path


def include_private(rust, examples):
    s=(rust/"apple/tool/src/simulator.rs").read_text()
    events=s[s.index("/// One event observed"):s.index("/// The simulator commands")]
    pin=s[s.index("#[derive(Clone, Copy, serde::Deserialize)]"):s.index("/// The common simulator")]
    validate=s[s.index("    fn validate_booted"):s.index("#[cfg(test)]")]
    parser=s[s.index("        let pid: i32 = answer"):s.index("        self.pids.push(pid);")]
    items=events+pin+"impl SimulatorPin<'_> {\n"+validate
    items+="fn parse_answer(answer:&str) -> Result<i32> {\n"+parser+"    Ok(pid)\n}\n"
    (examples/"private.inc").write_text(items)
    (examples/"device_private.inc").write_text(Path("oracle/private.rs").read_text())
    tests=rust/"apple/tool/tests/simulator"
    press=(tests/"press.rs").read_text()
    qual=(tests/"qualification.rs").read_text()
    # Preserve the test bodies. Interpose at the helper call to capture
    # every seed immediately before the original helper evaluates it.
    q=qual[qual.index("fn diagnostic"):qual.index("pub(crate) fn qualify")]
    q=q.replace("fn qualify_with(", "fn original_qualify(")
    q+=qual[qual.index("#[test]"):].replace("#[test]", "")
    p=press.replace("#[test]", "")
    notes=(tests/"notes.rs").read_text()
    compare=notes[notes.index("fn compare_mode("):notes.index("#[test]",notes.index("fn compare_mode("))]
    checks=notes[notes.index("fn note_checks("):notes.index("pub(crate) fn case_names")]
    checks=checks.replace("super::fixtures::products::qualify(", "qualify(")
    qualify=qual[qual.index("pub(crate) fn qualify("):qual.index("#[test]")]
    qualify=qualify.replace("../../../awaited.toml","../../awaited.toml").replace("qualify_with(", "original_qualify(")
    (examples/"fixture.inc").write_text(q+p+compare+checks+qualify)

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
    reader=(tests/"reader.rs").read_text()
    fixtures=(tests/"fixtures.rs").read_text()
    shape=fixtures[fixtures.index("use exact_scene"):fixtures.index("fn app(")]
    reader=reader.replace("#[test]\nfn accepting_", "pub fn accepting_")
    reader=reader.replace("if $a != $b {", "if differs(&$a, &$b, &$what) {")
    reader=reader.replace("if actual != self.expected.row::<R>(id).map(|(r, _)| *r) {",
        'if differs(&actual, &self.expected.row::<R>(id).map(|(r, _)| *r), &format!("{:?} {id}", R::TABLE)) {')
    reader=reader.replace("if accepted != wanted {", 'if differs(&accepted, &wanted, &"acceptance") {')
    reader=reader.replace("        failures\n    }\n    assert!(attempt", '''        emit(&failures);
        failures
    }
    assert!(attempt''')
    (examples/"reader.inc").write_text(shape+"\nmod reader {\n"+Path("oracle/reader.rs").read_text()+reader+"\n}\n")
    suite=(tests.parent/"simulator.rs").read_text()
    checks=suite[suite.index("fn check("):suite.index("fn named(")]
    label=suite[suite.index("fn label_matches_scene("):suite.index("fn rect(")]
    label=label.replace("fn label_matches_scene(", "fn original_label(")
    pairs=suite[suite.index("fn sample_launches("):suite.index("/// What no check")]
    pairs=pairs.replace("    let expected: Vec<_>",'    println!("{}",json!(["pairs",order,reading]));\n    let expected: Vec<_>')
    (examples/"suite.inc").write_text((checks+label+pairs).replace("#[test]",""))
    url=(tests/"url.rs").read_text()
    data=url[url.index("const ROOT:"):url.index("/// Launches hello")]
    for name,signature in [("self_open","running_check(trace:&Trace,start:&str,first:Expect,url:&str,then:Expect)"),
                           ("cold","cold_check(trace:&Trace,location:&str,expect:Expect)")]:
        part=url[url.index("fn "+name+"("):]
        body=part[part.index("    let result = (|| {"):part.index("    let screenshot = finish")]
        data+="fn "+signature+" -> Result<()> {\n"+body+"    result\n}\n"
    (examples/"url.inc").write_text(data+Path("oracle/url.rs").read_text())
    from observations import observations
    observations(tests,examples)

from pathlib import Path
import re


def probe(root,cargo):
    path=root/"src/gesture/dsl.rs"
    src=path.read_text()
    target="pub fn parse_gesture_dsl("
    assert src.count(target)==1
    path.write_text(src.replace(target,"fn unobserved_dsl(")+'\ninclude!("../../dsl_probe.rs");\n')
    cases=(root/"tests/it/gesture/dsl.rs").read_text().replace("exact_motion::","crate::")
    helper=(root/"tests/it/gesture/mod.rs").read_text().split("fn assert_exact_once")[0].replace("exact_motion::","crate::")
    recorder=Path("oracle/gesture_dsl.rs").read_text()
    recorder=recorder.replace("// ROWS",Path("oracle/program_rows.rs").read_text()+Path("oracle/spec_rows.rs").read_text())
    recorder=recorder.replace("// CASES","mod inputs {\n"+helper+"mod original {\n"+cases+"\n}}")
    (root/"dsl_probe.rs").write_text(recorder)
    log=cargo("gesture_dsl","test","--lib","-p","exact-motion","dsl_probe::","--","--nocapture","--test-threads=1")
    rows=re.findall(r"DSL ([a-f0-9]+)",log)
    assert str(recorder.count("#[test]"))+" passed; 0 failed" in log and len(rows)>240,(len(rows),log[-360:])
    return "\n".join(rows)+"\n"

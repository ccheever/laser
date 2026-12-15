from pathlib import Path
import re


def probe(root,cargo):
    path=root/"src/gesture/commit.rs"
    original=path.read_text()
    needle="pub(crate) fn apply_recognizer_event("
    assert original.count(needle)==1
    path.write_text(original.replace(needle,"fn unobserved_event(")+'\ninclude!("../../commit_probe.rs");\n')
    cases=(root/"tests/it/gesture/commit.rs").read_text().replace("exact_motion::","crate::")
    cases=cases.replace(".wire_id()",".trace_wire_id()").replace(".format_payload()",".trace_payload()").replace(".is_valid()",".trace_valid()")
    recorder=Path("oracle/gesture_commit.rs").read_text()
    src=recorder.replace("// ROWS",Path("oracle/commit_rows.rs").read_text())
    src=src.replace("// CASES","mod cases {\n"+cases+"\n}")
    (root/"commit_probe.rs").write_text(src)
    log=cargo("gesture_commit","test","--lib","-p","exact-motion","commit_probe::","--","--nocapture","--test-threads=1")
    rows=re.findall(r"COMMIT ([a-f0-9]+)",log)
    assert str(src.count("#[test]"))+" passed; 0 failed" in log and len(rows)>400,(len(rows),log[-360:])
    return "\n".join(rows)+"\n"

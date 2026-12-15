from pathlib import Path
import re


def probe(root,cargo):
    path=root/"src/gesture/types.rs"
    original=path.read_text()
    phrase="pub fn validate(&self)"
    assert original.count(phrase)==1
    path.write_text(original.replace(phrase,"fn original_validate(&self)")+'\ninclude!("../../gesture_probe.rs");\n')
    cases=(root/"tests/it/gesture/mod.rs").read_text().split("mod commit;")[0]
    cases=cases.replace("exact_motion::","crate::")
    stock=(root/"src/gesture/mod.rs").read_text().split("#[cfg(test)]")[-1]
    stock=stock.replace("use super::*;","use crate::gesture::*;").replace("swipe_displacement(","super::swipe(")
    recorder=Path("oracle/gesture_types.rs").read_text()
    src=recorder.replace("// ROWS",Path("oracle/spec_rows.rs").read_text())
    src=src.replace("// CASES",stock+"\nmod cases {\n"+cases+"\n}")
    (root/"gesture_probe.rs").write_text(src)
    log=cargo("gesture_types","test","--lib","-p","exact-motion","types_probe::","--","--nocapture","--test-threads=1")
    count=src.count("#[test]")
    rows=re.findall(r"SPEC ([a-f0-9]+)",log)
    assert str(count)+" passed; 0 failed" in log and len(rows)>4500,(len(rows),log[-360:])
    return "\n".join(rows)+"\n"

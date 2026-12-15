"""Replay the live, stale and paired hold calls, including private tests."""
from pathlib import Path
import re

def probe(root,cargo):
    source=root/"src/engine/hold.rs"
    test=root/"tests/it"
    main=(test/"main.rs").read_text()
    cases=main[main.index("pub fn keyframed"):]
    inner=source.read_text()
    private=inner[inner.index("#[cfg(test)]"):]
    cases+=private.replace("super::super::Slot","crate::engine::Slot")
    for name in ("hold","transform_hold","engine","height","first_frame","descriptor","played","presence","culling_and_cause"):
        src=(test/(name+".rs")).read_text().replace("exact_motion::","crate::").replace("crate::keyframed","super::keyframed")
        cases+="\nmod case_"+name+"{\n"+src+"\n}\n"
    for op in ("begin_hold","begin_transform_hold","begin_transform_hold_with_counter","update_hold","update_transform_hold","track_hold","hold_velocity","end_hold","end_hold_with_fallback","has_hold","owns_return"):
        cases=cases.replace("."+op+"(",".capture_"+op+"(")
    with source.open("a") as f:
        f.write('\ninclude!("../../hold_probe.rs");\n')
    recorder=Path("oracle/holds.rs").read_text()
    (root/"hold_probe.rs").write_text(recorder.replace("// CASES",cases).replace("// ROWS",Path("oracle/engine_rows.rs").read_text()))
    log=cargo("holds","test","--lib","-p","exact-motion","hold_probe::","--","--nocapture","--test-threads=1")
    rows=re.findall(r"HOLD ([a-f0-9]+)",log)
    count=cases.count("#[test]")+recorder.count("#[test]")
    assert str(count)+" passed; 0 failed" in log and len(rows)>500,(len(rows),log[-360:])
    return "\n".join(rows)+"\n"

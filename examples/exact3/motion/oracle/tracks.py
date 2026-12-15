from pathlib import Path
import re


def probe(root,cargo):
    engine=root/"src/engine"
    test=root/"tests/it"
    main=(test/"main.rs").read_text()
    cases=main[main.index("pub fn keyframed"):]
    count=0
    for name in ("played","path","descriptor","first_frame","engine"):
        src=(test/(name+".rs")).read_text().replace("exact_motion::","crate::").replace("crate::keyframed","super::keyframed")
        for op in ("play_transition","reclaim_transition","reclaim_played","observe_path","spring_descriptor","advance"):
            src=src.replace("."+op+"(",".record_"+op+"(")
        cases+="\nmod case_"+name+"{\n"+src+"\n}\n"
        count+=src.count("#[test]")
    with (engine/"path.rs").open("a") as f:
        f.write('\ninclude!("../../tracks_probe.rs");\n')
    recorder=Path("oracle/tracks.rs").read_text()
    (root/"tracks_probe.rs").write_text(recorder.replace("// CASES",cases).replace("// ROWS",Path("oracle/engine_rows.rs").read_text()))
    log=cargo("tracks","test","--lib","-p","exact-motion","tracks_probe::","--","--nocapture","--test-threads=1")
    rows=re.findall(r"TRACK ([a-f0-9]+)",log)
    count+=recorder.count("#[test]")
    assert str(count)+" passed; 0 failed" in log and len(rows)>200,(len(rows),log[-360:])
    return "\n".join(rows)+"\n"

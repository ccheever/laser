"""Preserve original input construction, including variant edits within loops."""
from pathlib import Path
import os
import subprocess
import hashlib
import json

here=Path(__file__).resolve().parent
root=Path(os.environ["RUST_TREE"])
work=Path(os.environ["AT_WORK"])/"bars"


def constructors():
    stock=(root/"apple/tool/tests/native_bar_identifiers.rs").read_text()
    def part(start,end,where=0):
        i=stock.index(start,where)
        return stock[i:stock.index(end,i)]
    sdk='fn sim_sdk_and_target()->(String,String){\n    let sdk_path="@SDK".to_owned();\n'
    body=sdk+part("    let arch = if cfg!",'    let output = cmd.output()')
    body+='    snapshot(sources,defines,out,&cmd);\n}\n'
    spawn=part('fn run_on_sim(','        .output()')
    spawn=spawn.replace(" -> std::process::Output","").replace('    Command::new("xcrun")','    let mut cmd=Command::new("xcrun");\n    cmd')
    body+=spawn+';\n    show("spawn",&cmd);\n}\n'
    sim='    let sim=SimulatorLease{udid:"FORM-UDID".into()};\n'
    body+=part("fn search_font_survives","    let Some(sim)")+sim+"    run_on_sim(&sim,&bin);\n"
    i=stock.index("    let seed = tmp.path()")
    body+=part("    let seed = tmp.path()", "        let run = run_on_sim",i)+"        run_on_sim(&sim,&bin);\n    }\n}\n"
    body+=part("const HARNESS_SWIFT","    let Some(sim)")+sim+"    run_on_sim(&sim,&bin);\n"
    body+=part("    for (anchor, replacement, failure)", "        let result = run_on_sim")
    body+="        run_on_sim(&sim,&exe);\n    }\n"
    for variable in ("seed_back_bin","seed_tab_bin","seed_rebuild_bin"):
        assert f"run_on_sim(&sim, &{variable})" in stock
        body+=f"    run_on_sim(&sim,&{variable});\n"
    body+="}\n"
    body+=part("fn test_identifiers_fixture","    let Some(sim)")+sim+"    run_on_sim(&sim,&bin);\n}\n"
    assert "acquire_simulator" not in body and ".output()" not in body
    return body.replace("#[test]\n","")


def harvest():
    work.mkdir(parents=True,exist_ok=True)
    harness=(here/"bars.rs").read_text().replace("// ORIGINAL_CONSTRUCTORS",constructors())
    (work/"inputs.rs").write_text(harness)
    subprocess.run(["rustc","--edition=2021","inputs.rs","-o","inputs"],cwd=work,check=True)
    text=subprocess.check_output([work/"inputs"],cwd=work,text=True)
    assert str(root) not in text
    rows=[x.split("\t") for x in text.splitlines()]
    assert [sum(r[0]==key for r in rows) for key in ("compile","spawn","product")]==[17,17,2]
    files=[]
    for op,*args in rows:
        if op!="input":continue
        i,out,n,*tail=args
        assert int(i)==len(files)
        case=work/("case-"+i)
        (case/Path(out).parent).mkdir(parents=True,exist_ok=True)
        files.append({s:hashlib.sha256((case/s.replace("@ROOT",str(root))).read_bytes()).hexdigest()
                      for s in tail[int(n):]})
    assert len({tuple(d.values()) for d in files})==17
    (work/"bars.tsv").write_text(text)
    (work/"bar-files.json").write_text(json.dumps(files,indent=2)+"\n")
    print(len(files),"source sets",len(rows),"rows")


if __name__=="__main__":
    harvest()

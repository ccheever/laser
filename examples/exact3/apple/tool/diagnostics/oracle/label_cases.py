"""Replay the six lib_tests plans with the selection owner's original field views."""
from pathlib import Path
import sys, os, json, shutil, subprocess

provider = Path("../selection/oracle").resolve()

def harvest(tree, run):
    tool = tree/"apple/tool"
    examples = tool/"examples"
    text = (tool/"src/lib_tests.rs").read_text()
    start = text.index("    for style in [")
    inputs = text[start:text.index("\n}",start)]
    end = inputs.index("\n        }")
    (examples/"label_inputs.in").write_text("{\n"+inputs[:end]+"\n            record(&plan,per_app);"+inputs[end:]+"\n}\n")
    shutil.copyfile(provider/"adapter/views.rs",examples/"label_views.in")
    shutil.copyfile("../vendor/engine/core_plan/bytecode/oracle/adapter/tables.rs",examples/"at_core_tables.in")
    shutil.copyfile("oracle/labels.rs",examples/"diagnostic_labels.rs")
    return run(["cargo","run","--offline","--locked","-p","exact-apple-tool","--example","diagnostic_labels"],tree)

def replay(work,native,run):
    sys.path.insert(0,str(provider))
    import ruling_tests
    sys.path.pop(0)
    rows=list(map(json.loads,Path("oracle/labels.jsonl").read_text().splitlines()))
    assert len(rows)==6
    helper=(provider/"replay.py").read_text().split("fn at_test_words(",1)[1].split("\n\"\"\"",1)[0]
    def literal(s):
        return 'b"'+''.join(f'\\x{c:02x}' for c in bytes.fromhex(s))+'"'
    tests="\nfn at_test_words("+helper+"\n"+"\n".join(ruling_tests.test_lines(i,r,literal) for i,r in enumerate(rows))
    root=work/"joined"
    source=(root/"apple_join.lsrk").read_text()
    laser=os.environ["LASER"]
    program=source+tests
    (root/"label_cases.lsrk").write_text(program)
    log=run([laser,"test","label_cases.lsrk"],root,native)
    print(log[-300:],flush=True)
    assert "6/6 passed" in log and "3-arm parity" in log
    swap="if carried: return false"
    assert program.count(swap)==1
    (root/"label_mutant.lsrk").write_text(program.replace(swap,"if carried: return true"))
    mutant=subprocess.run([laser,"test","label_mutant.lsrk"],cwd=root,env=native,text=True,capture_output=True)
    out=mutant.stdout+mutant.stderr
    (root/"label_mutant.log").write_text(out)
    assert mutant.returncode and "FAIL test_at_selection_" in out,out[-800:]
    return dict(command="laser test label_cases.lsrk",passed=len(rows),
                reference="cargo run --offline --locked -p exact-apple-tool --example diagnostic_labels",
                mutation="if carried: return true",failed_assertions=out.count("FAIL test_at_selection_"))

"""Supply the CLI's actual session cursor from K, checking Rust's Next vectors."""
import hashlib
import json
import os
from pathlib import Path
import runpy
import shutil
import subprocess
import sys
import tempfile
from replay_result import complete


def check(dest):
    cli=Path("../cli").resolve()
    oracle=cli/"release/oracle"
    sys.path.insert(0,str(cli/"oracle"))
    vectors=runpy.run_path(str(oracle/"vectors_verify.py"))
    lit=vectors["lit"]
    provider=Path("shared/cli_outcome.lsrk")
    for path in [provider,cli/"shared/cli_transfers.lsrk",*Path("cli/vendor/base").glob("*.lsrk")]:
        shutil.copyfile(path,dest/path.name)
    source=['from "json.lsrk" import base_unquote','from "number.lsrk" import base_float',
            'from "text.lsrk" import base_compare',
            'from "cli_outcome.lsrk" import SesCliOutcome, SesReplayClaim, SesReplayField, ses_outcome_new, ses_outcome_begin, ses_outcome_store, ses_replay_read, ses_outcome_release',
            (cli/"release/session_rows.lsrk").read_text(),(cli/"manual/grammar.lsrk").read_text()]
    # The CLI vendor recipe includes the private grammar and packet helpers.
    for file,names in [("manual/words","xcli_copy"),("manual/spec","xcli_elem"),
                       ("parse/tokens","xcli_p_equal"),("parse/line","xcli_p_set"),
                       ("parse/output","xcli_p_u xcli_p_b xcli_p_s xcli_p_close")]:
        text=(cli/(file+".lsrk")).read_text()
        for name in names.split():
            source.append(text[text.index("fn "+name+"("):].split("\n\n",1)[0]+"\n")
    source += [(cli/"release/verify.lsrk").read_text().split("@export_abi")[0],
               Path("oracle/cli_outcome.lsrk").read_text()]
    cases=0
    produced=0
    for kind,doc,expected in vectors["cases"](oracle):
        if kind!="replays":
            continue
        produced+=bool(expected)
        for op in (1,2):
            source.append(f'pub fn test_ses_outcome_{cases}_{op}() -> bool:\n\tfacets fuel\n\treturn ses_outcome_probe(doc: {lit(doc)},expected: {lit(bytes(expected))},op: {op})\n')
        cases+=1
    entry=dest/"client.lsrk"
    entry.write_text("\n".join(source))
    def run(*cmd):
        p=subprocess.run(cmd,cwd=dest,text=True,capture_output=True,env={**os.environ,"TMPDIR":str(dest)})
        if p.returncode:
            print((p.stdout+p.stderr)[:1500],flush=True)
            p.check_returncode()
        return p.stdout
    laser=os.environ["LASER"]
    test=complete(json.loads(run(laser,"test",entry.name,"--json")),entry.name)
    assert test["ok"] and not test["fuel_exhausted"]
    assert set(test["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    assert test["passed"]==2*cases>0
    run(laser,"build",entry.name,"--lean","--release","--target=wasm32","-o","client.wasm")
    wasm=int(run("node",Path("checks/oracle/wasm.js").resolve(),"client.wasm"))
    assert wasm==test["passed"]
    files=[*dest.glob("*.lsrk"),oracle/"verify.jsonl"]
    report=dict(compiler_pin=os.environ["K_PIN"],cases=cases,nonempty=produced,passed=test["passed"],
                wasm=wasm,arms=test["arms"],sha256={p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(files)})
    Path("oracle/cli_outcome.json").write_text(json.dumps(report,indent=2)+"\n")
    print(cases,"original CLI results",produced,"nonempty",test["passed"],test["arms"],wasm,"wasm32")


if __name__=="__main__":
    with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as stage:
        check(Path(stage).resolve())

"""Build real importers against each independent published module graph."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

import providers
from replay_result import complete

CLIENTS={
    "contract_cli":["contract/cli/shared/source_table_test.lsrk"],
    "syntax":[],
    "style":["kernel/style/shared/oracle/value_tests.lsrk"],
    "plan":[],
    "uses":[],
    "diag":["diag/oracle/shared/client.lsrk"],
    "lower":["contract/lower/shared/pool_test.lsrk"],
    "roles":["contract/lower/shared/role_store_test.lsrk"],
    "engine":["engine/core-engine/shared/shell_test.lsrk","engine/core-engine/shared/views_test.lsrk"]
}


def check(name,work):
    root=providers.ROOT
    shutil.copytree(providers.FOREIGN/{"roles":"lower","uses":"plan"}.get(name,name),work)
    if name=="contract_cli":
        for key in ("source_index","source_path"):
            shutil.copyfile(root/f"shared/{key}.lsrk",work/f"{key}.lsrk")
    files=[root.parent/f for f in CLIENTS[name]]
    local=root/"oracle/loans"/(name+".lsrk")
    if local.exists():
        files.append(local)
    assert files,name
    source="\n".join(f.read_text() for f in files)
    if name=="plan":
        def literal(raw):
            return 'b"'+''.join(f'\\x{n:02x}' for n in raw)+'"'
        cases=0
        for line in (root/"editing/oracle/vectors.jsonl").read_text().split("\n"):
            if not line: continue
            item=json.loads(line)
            if item[0]!="single":
                continue
            _,code,answer=item
            expected=b"".join(n.to_bytes(8,"little") for n in answer or [])
            source+=f"\npub fn test_instruction_{cases}() -> bool:\n\treturn ses_compare_value(code: {literal(code)},expected: {literal(expected)})\n"
            cases+=1
        assert cases>=77
    lines=source.splitlines()
    # Export the private test entries for the Wasm host as well.
    joined="\n".join(sorted(set(l for l in lines if l.startswith("from ")))+
                     [l for l in lines if not l.startswith("from ")])+"\n"
    body=re.sub(r"(?m)^(?:pub )?fn test_", "pub fn test_ses_",joined)
    (work/"loans.lsrk").write_text(body)
    def run(*cmd):
        p=subprocess.run(cmd,cwd=work,capture_output=True,text=True,
                         env={**os.environ,"TMPDIR":str(work)})
        if p.returncode:
            print((p.stdout+p.stderr)[:1800],flush=True)
            p.check_returncode()
        return p.stdout
    laser=os.environ["LASER"]
    test=complete(json.loads(run(laser,"test","loans.lsrk","--json")),"loans.lsrk")
    assert test["ok"] and not test["fuel_exhausted"]
    assert set(test["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    assert test["passed"]==body.count("pub fn test_ses_")>0
    options=[]
    wasm_source=body
    if name=="syntax":
        # A caller frame with both trees and parser scratch exceeds the
        # default Wasm stack. A custom stack excludes intermodule arena
        # loans, so join just those modules, keeping the kernels imported.
        modules=("document","locations","writes","equality","guard","source")
        units=[(work/(part+".lsrk")).read_text() for part in modules]
        lines="\n".join([*units,body]).splitlines()
        imports=[l for l in lines if l.startswith("from ")]
        assert all(l.split('"')[1][:-5] in (*modules,"grammar","guard_kernel") for l in imports)
        kernels=[l for l in imports if l.startswith(('from "grammar.', 'from "guard_kernel.'))]
        wasm_source="\n".join(kernels+[l for l in lines if not l.startswith("from ")])+"\n"
        # Only the test entries may export from the Wasm root.
        wasm_source=re.sub(r"(?m)^pub fn (?!test_ses_)", "fn ", wasm_source)
        (work/"loans.lsrk").write_text(wasm_source)
        options=["--wasm-ld-arg","-zstack-size=1048576"]
    run(laser,"build","loans.lsrk","--lean","--release","--target=wasm32",*options,"-o","loans.wasm")
    wasm=int(run("node",root/"checks/oracle/wasm.js","loans.wasm"))
    assert wasm==test["passed"]
    print(name,wasm,"per arm",flush=True)
    return dict(passed=wasm,wasm=wasm,arms=test["arms"],consumer=hashlib.sha256(body.encode()).hexdigest(),
                wasm_source=hashlib.sha256(wasm_source.encode()).hexdigest(),options=options)


if __name__=="__main__":
    report=dict(compiler_pin=os.environ["K_PIN"],inputs=providers.check(),groups={})
    with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as stage:
        for name in sys.argv[1:] or CLIENTS:
            report["groups"][name]=check(name,Path(stage).resolve()/name)
    if not sys.argv[1:]:
        Path("oracle/providers.json").write_text(json.dumps(report,indent=2)+"\n")

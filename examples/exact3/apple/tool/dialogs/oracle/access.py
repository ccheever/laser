"""Compile the original accessibility inputs and record admission provider loans."""
from pathlib import Path
import json
import os
import shutil
import subprocess
import sys

here=Path(__file__).resolve().parent
root=here.parent.parent
provider=root/"admission"
sys.path.insert(0,str(provider/"oracle"))
sys.path.insert(0,str(root/"oracle"))
import admission_cases
import compiler_guard
import native_report

work=Path(os.environ["AT_WORK"]).resolve()
tree=work/"exact3"
tool=tree/"apple/tool"
original=Path(os.environ["RUST_TREE"])/"apple/tool"


def inputs():
    if not tree.exists():
        subprocess.run([sys.executable,"-B","oracle/workspace.py"],cwd=root,check=True)
    assert (work/".controls-workspace").is_file()
    case=(original/"tests/dialog_access.rs").read_text()
    body=case[case.index("    let fixture = "):case.index("    let mut failures = ")]
    recorder=(provider/"oracle/harvest.rs").read_text().split("mod originals {")[0]
    recorder+=(here/"access.rs").read_text().replace("// ORIGINAL_ACCESS",body)
    sim=(original/"src/simulator.rs").read_text()
    install=sim[sim.index("    fn install_bundle("):sim.index("    /// Launches with these arguments")]
    recorder=recorder.replace("// ORIGINAL_INSTALL",install)
    shutil.copyfile(provider/"oracle/adapter/loans.rs",work/"loans.rs")
    (tool/"src/dialog_sample.rs").write_text(recorder)
    (tool/"src/admit.rs").write_text((original/"src/admit.rs").read_text()+
                                    '\n#[cfg(test)]\n#[path="dialog_sample.rs"]\nmod dialog_sample;\n')
    for name in ["app.contract","nested.contract","sheet.contract","app.json"]:
        path=Path("tests/dialog_access")/name
        assert (original/path).read_bytes()==(tool/path).read_bytes()
    with (work/"access.log").open("w") as out:
        subprocess.run(["cargo","test","--offline","--locked","--jobs","1","-p","exact-apple-tool",
                        "--lib","--","admit::dialog_sample::dialog_inputs","--exact","--nocapture","--test-threads=1"],
                       cwd=tree,check=True,stdout=out,stderr=subprocess.STDOUT)
    log=(work/"access.log").read_text()
    assert "test result: ok. 1 passed" in log
    recorded=admission_cases.vectors(log,"ADMISSION")
    assert len(recorded)==6 and all(row[1]=="check" for row in recorded)
    requests=[line.split("DIALOG\t",1)[1] for line in log.splitlines() if "DIALOG\t" in line]
    assert len(requests)==14
    (work/"admission.jsonl").write_text("".join(json.dumps(row,separators=(",",":"))+"\n" for row in recorded))
    (work/"access.tsv").write_text("\n".join(requests)+"\n")



def replay():
    # Use the admission owner's exact projection, cases and low-level tests.
    # Only the set of recorded inputs belongs to this group.
    import project
    os.chdir(provider)
    assert project.extra()==Path("providers.lsrk").read_text()
    shutil.copyfile(root/"types.lsrk",work/"types.lsrk")
    source='from "types.lsrk" import AtIosAdmissionRefusal\n'+project.standalone()+"\n"
    for path in Path("order").read_text().splitlines():
        source+="\n".join(x for x in Path(path).read_text().splitlines() if not x.startswith("from "))+"\n"
    samples=[json.loads(line) for line in (here/"admission.jsonl").read_text().splitlines()]
    assert len(samples)==6 and all(x[1:4]==["check",False,True] for x in samples)
    admission_cases.recorded=lambda kind: {"ADMISSION":samples,"SITES":[]}[kind]
    def literal(data):
        return 'b"'+''.join(f'\\x{b:02x}' for b in data)+'"'
    suite=admission_cases.cases(literal)
    assert suite.count("at_check_ios_plan(")==6
    (work/"access_plan.lsrk").write_text(source+suite)
    env=dict(os.environ)
    if env.get("AT_SDKROOT"):env["SDKROOT"]=env["AT_SDKROOT"]
    native_report.run(work,env,"access_plan.lsrk",6,log="access-native.log")
    (work/"access_wasm.lsrk").write_text(source+suite.replace("pub fn test_", "@export_abi\npub fn test_"))
    subprocess.run([env["LASER"],"build","access_wasm.lsrk","--release","--lean","--target=wasm32","-o","access.wasm"],
                   env=env,cwd=work,check=True)
    subprocess.run(["node",provider/"oracle/wasm.js","access.wasm","6"],cwd=work,check=True)


if __name__=="__main__":
    pin=compiler_guard.identity()
    if "build" not in sys.argv:
        inputs()
        for name in ("access.tsv","admission.jsonl"):
            assert (work/name).read_bytes()==(here/name).read_bytes(),name
    replay()
    compiler_guard.verify(pin)

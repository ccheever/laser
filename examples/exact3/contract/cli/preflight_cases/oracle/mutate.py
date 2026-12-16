"""Sweep only the staged implementation and its fixed checks, never the Rust build."""
from pathlib import Path
import hashlib, json, os, shutil
from check import work, src, run, replay
from fixtures import read_vectors

def sweep(name):
    folder=work/("sweep_"+name)
    if folder.exists(): shutil.rmtree(folder)
    folder.mkdir()
    implementation=src/(name+".lsrk")
    shutil.copyfile(implementation,folder/implementation.name)
    if name=="order":
        replay(read_vectors(src/"oracle/order.jsonl"))
        tests=(work/"replay.lsrk").read_text().removeprefix(implementation.read_text())
    else:
        tests=(src/"oracle/turn_tests.lsrk").read_text()
        for path in ("shared.lsrk","compile_call.lsrk","diagnostics.lsrk"):
            shutil.copyfile(work/path,folder/path)
    (folder/"cases.txt").write_text(tests)
    cmd=f'cat {name}.lsrk cases.txt > check.lsrk && "$LASER" test check.lsrk --json'
    digest=hashlib.sha256((cmd+os.environ["K_PIN"]).encode())
    for path in sorted(folder.iterdir()):
        digest.update(path.name.encode()+path.read_bytes())
    key=digest.hexdigest()
    saved=src/"oracle"/(name+".sweep.json")
    if saved.is_file():
        report=json.loads(saved.read_text())
        if report['hash']==key and report.get('compiler')==os.environ['K_PIN']: return report
    # First try a small prefix on the same arms. The full run repeats
    # those cases and exercises the rest of the committed corpus.
    prefix=tests.split("pub fn test_cli_preflight_cases_entry_4(")[0]
    (folder/"fast.txt").write_text(prefix)
    fast=cmd.replace("cases.txt","fast.txt")
    output=work/(name+".tsv")
    log=run("kmutate",implementation.name,"--root",".","--fast",fast,"--run",cmd,"--max","40","--jobs","2",
            "--out",output,cwd=folder,log=name+".mutate.log",allow=(1,))
    print(log[-500:])
    result={"compiler":os.environ["K_PIN"],"hash":key,"out":output.read_text().splitlines()}
    (work/saved.name).write_text(json.dumps(result,indent=2)+"\n")
    return result

if __name__=="__main__":
    for n in ["order","turn"]: sweep(n)

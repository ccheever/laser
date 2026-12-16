"""Run the committed boundary witnesses first, with no Rust build."""
import os, re, subprocess, sys, tempfile
from pathlib import Path
from arms import assemble

def replay(source, tests):
    names=re.findall(r'^pub fn (test_\w+)\(',tests,re.M)
    assert names and len(names)==len(set(names))
    with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as folder:
        root=Path(folder)
        if sys.platform=="darwin":
            (root/"ld64.lld").symlink_to(subprocess.check_output(["xcrun","--find","ld"],text=True).strip())
            os.environ["PATH"]=folder+os.pathsep+os.environ["PATH"]
        path=root/"quick.lsrk"
        path.write_text(source+tests+"\npub fn gm_quick() -> u32:\n"+"".join(
            f"\tif not {n}(): return {i}\n" for i,n in enumerate(names,1))+"\treturn 0\n")
        code=subprocess.check_output([os.environ["LASER"],"run",path,"--entry","gm_quick"],text=True)
        if int(code):sys.exit("mismatch in "+names[int(code)-1])
        print(len(names),"cases")

if __name__=="__main__":
    stage=sys.argv[1]
    body=assemble("order")
    tests=Path("oracle/limits.lsrk").read_text()+Path("oracle/edges.lsrk").read_text()
    if stage=="admission": tests+=Path("oracle/threshold.lsrk").read_text()
    if stage=="all":
        from mutate import checks
        tests=Path("oracle/limits.lsrk").read_text()+checks("judge")
    replay(body,tests)

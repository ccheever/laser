"""Independent control for translator errors in K. Never run the test archives."""
import json
import os
from pathlib import Path
import subprocess
import tempfile

from replay import HERE, ROOT

BASE = "2173f85ce4707816e141062bb21251d0900de184"
HOOK = "    let mut clobbers = leaf.writes().clone();"
CHANGE = r"""
    let text = match std::env::var("TRIAL_EMISSION").as_deref() {
        Ok("opcode") => text.replace("eor ", "orr ").replace("ca030129", "aa030129"),
        Ok("operand") => text.replace("x9, x9, x3", "x9, x9, x9").replace("ca030129", "ca090129"),
        Ok("flow") => format!(r#"mov x9, x3\n\t{text}"#),
        _ => text.to_string(),
    };
"""


def compare(work):
    release = subprocess.check_output(["git","archive",BASE,"Cargo.toml","Cargo.lock",
                                       "std","crates","lean"],cwd=ROOT)
    subprocess.run(["tar","-xf","-"],input=release,cwd=work,check=True)
    file = work/"crates/laser-emit-c/src/machine.rs"
    text = file.read_text()
    assert text.count(HOOK) == 1
    file.write_text(text.replace(HOOK,CHANGE+HOOK))
    subprocess.run(["cargo","build","--offline","--bin","laser"],check=True,cwd=work)
    decoder = (HERE.parent/"alternate/carried.lsrk").read_text()
    src = work/"decoder.lsrk"
    src.write_text(decoder.replace("x2","x9").replace("ca030042","ca030129"))
    for mode in ("clean","opcode","operand","flow"):
        destination = work/mode
        obj = destination/"k.a"
        env = dict(os.environ,TRIAL_EMISSION=mode,LASER_CACHE_DIR=str(work/(mode+"-cache")))
        cmd = [work/"target/debug/laser","build",src,"--release","--prove-asm",
               "--emit-abi",destination,"--static-lib",obj,"--symbol-prefix","laser_","--json"]
        result = subprocess.run(cmd,cwd=ROOT,text=True,capture_output=True,env=env)
        if result.returncode:
            print(mode,"refused",result.stderr[:450])
            if mode=="clean":
                raise RuntimeError("control failed")
        else:
            report = json.loads(result.stdout)
            print(mode, "published",report["assembly"]["selections"][0]["words"])
            dump = subprocess.check_output(["llvm-objdump","-d",obj],text=True)
            print(*(line for line in dump.splitlines() if "eor" in line or "orr" in line or "x9, x3" in line),sep="\n")


if __name__=="__main__":
    with tempfile.TemporaryDirectory() as tmp:
        compare(Path(tmp))

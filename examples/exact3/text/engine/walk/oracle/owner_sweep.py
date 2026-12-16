"""One fixed native driver, independently compiled K session per fault."""
import os
import re
import platform
from pathlib import Path
import subprocess
import sys

root = Path.cwd()
driver = Path(os.environ["WALK_DRIVER"])
prepare = sys.argv[1] == "prepare"
trial = driver if prepare else root/"trial"
trial.mkdir(exist_ok=True)
os.environ["TMPDIR"] = str(trial)
sys.path.insert(0, os.environ["WALK_SUPPORT"])
import owner
import stage


def run(*args):
    return subprocess.check_output(args, cwd=trial, text=True)


if prepare:
    owner.build(run, stage.support, root)
    run("rustc", "--edition=2021", "-O", "--crate-type=staticlib", root/"oracle/owner_cases.rs",
        "-o", "libdriver.a")
    (trial/"main.c").write_text("void walk_tests(int); int main(int argc,char **argv) {walk_tests(argc-1);return 0;}\n")
else:
    if not (trial/"replay").exists():
        owner.build(run, stage.support, root)
        libs = ["-liconv","-framework","Security","-framework","CoreFoundation"] if platform.system()=="Darwin" else ["-ldl","-lpthread","-lm"]
        # Each distinct source gets a fresh symbol prefix. Refuse ABI drift
        # and bind the unchanged driver to this exact copy's functions.
        fixed = (driver/"te_walk/te_walk.rs").read_text()
        current = (trial/"te_walk/te_walk.rs").read_text()
        prefix = r"laser_host__ko\d+_TeWalkOwner_[0-9a-f]+_"
        old, = set(re.findall(prefix, fixed))
        new, = set(re.findall(prefix, current))
        assert fixed == current.replace(new,old)
        symbols = sorted(set(re.findall(new+r"\w+", current)))
        defines = ["-D"+s+"="+s.replace(new,old) for s in symbols]
        run("clang","-O2","-ffp-contract=off",*defines,"te_walk/te_walk.c",
            driver/"main.c",driver/"libdriver.a",*libs,"-o","replay")
    if sys.argv[1]=="fast":
        import hashlib
        key=hashlib.sha256((root/"owner.lsrk").read_bytes()).hexdigest()
        (driver/(key+".linked")).touch()
    run("./replay", *([] if sys.argv[1]=="fast" else ["all"]))

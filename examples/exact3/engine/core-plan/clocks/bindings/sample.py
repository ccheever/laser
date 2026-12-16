"""Small, isolated check of the new ABI surface with the lead's modules."""
import csv
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

base=Path(__file__).resolve().parent
modules=("types","context","presentation")
def stage(work, provider):
    work.mkdir(parents=True,exist_ok=True)
    for name in modules:
        shutil.copyfile(provider/(name+".lsrk"),work/(name+".lsrk"))
    (work/"fields.lsrk").write_text((base/"live.lsrk").read_text()+(base/"live_tests.lsrk").read_text())


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def inputs(provider):
    files=[base/n for n in ("sample.py","live.lsrk","live_tests.lsrk")]
    files.extend(provider/(name+".lsrk") for name in modules)
    return {p.name:digest(p) for p in files}


def validate(faults):
    assert len(faults)==16 and sum(f["result"]=="refused" for f in faults)==12
    for f in faults:
        if f["result"]!="refused":
            assert (f["result"],f["line"],f["was"],f["became"])==("SURVIVED","10","0","1")
            assert f["source"].startswith("var old=CpTimeContext(")
    ledger=(base.parent/"mutation-survivors.tsv").read_text()
    for field in ("epoch_bits","offset_bits","locale","time_zone"):
        assert f"bindings/live.lsrk\t10\t0 to 1 ({field})\t" in ledger


def check(work,run,laser,pin):
    directory=work/"fields"
    stage(directory,work/"provider")
    run(2,laser,"test","fields/fields.lsrk",expected=2)
    sample=json.loads((base/"sample.json").read_text())
    assert sample["compiler"]==pin and sample["hashes"]==inputs(work/"provider")
    validate(sample["faults"])
    assert len(sample["mutants_sha256"])==16
    return dict(seeded=len(sample["faults"]),refused=12,sha256=digest(base/"sample.json"))


def fast(work):
    stage(work,Path(os.environ["CP_PROVIDERS"]))
    (Path(os.environ["CP_PROVIDERS"])/digest(base/"live.lsrk")).touch()
    driver="""#include <stdbool.h>
#include <stdint.h>
extern uint32_t laser_test_cp_clocks_binding_context(bool*);
extern uint32_t laser_test_cp_clocks_binding_replies(bool*);
int main(void) {
    bool v=false;
    if (laser_test_cp_clocks_binding_context(&v) || !v) return 1;
    v=false;
    return laser_test_cp_clocks_binding_replies(&v) || !v;
}
"""
    (work/"check.c").write_text(driver)
    subprocess.run([os.environ["LASER"],"build","fields.lsrk","--dev","--lean","--emit-abi","abi",
                    "--static-lib","abi/libfields.a"],cwd=work,check=True,timeout=300,stdout=subprocess.DEVNULL)
    subprocess.run(["cc","check.c","abi/libfields.a","-lm","-o","check"],cwd=work,check=True,timeout=60)
    return subprocess.call(["./check"],cwd=work,timeout=10)


if __name__=="__main__":
    if sys.argv[1:]==["fast"]:
        with tempfile.TemporaryDirectory() as work:
            try:
                status=fast(Path(work))
                assert status in (0,1)
            except Exception:
                Path(os.environ["CP_FIELD_ERROR"]).touch()
                raise
            sys.exit(status)
    sys.path.insert(0,str(base.parent/"oracle"))
    from pins import pins
    pin=pins(Path(os.environ["RUST_TREE"]),os.environ["LASER"])
    with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as tmp:
        work=Path(tmp)
        for name in modules:
            path=base.parent.parent/("types.lsrk" if name=="types" else f"shared/{name}.lsrk")
            shutil.copyfile(path,work/path.name)
        os.environ.update(CP_PROVIDERS=tmp,TMPDIR=tmp,CP_FIELD_ERROR=str(work/"error"))
        cmd=["kmutate","live.lsrk","--root",".","--max","40","--seed","41","--jobs","2",
             "--fast","python3 -B sample.py fast","--run","python3 -B sample.py fast","--out",str(work/"sample.tsv")]
        subprocess.run(cmd,cwd=base,check=False)
        assert not (work/"error").exists()
        with (work/"sample.tsv").open() as stream:
            faults=list(csv.DictReader(stream,delimiter="\t"))
        validate(faults)
        seen=sorted(f.name for f in work.iterdir() if len(f.name)==64 and f.name!=digest(base/"live.lsrk"))
        assert len(seen)==len(faults)
        for f in faults:
            f.pop("seconds")
        (base/"sample.json").write_text(json.dumps(dict(**pin,mutants_sha256=seen,command=cmd[:-2],hashes=inputs(work),faults=faults),indent=2)+"\n")

"""Check the same interface against the two generated, unedited K clients."""
import hashlib
from pathlib import Path
import re
import subprocess
import sys

HERE = Path(__file__).resolve().parent
INDEX = "def fn1_1 "
PROOF = (HERE/"Pairing.lean.in").read_text()


def check(out,name,source,share,bad=False):
    text=source+PROOF.replace("USE_PEER","true" if share else "false")
    target=out/(name+".lean")
    target.write_text(text)
    result=subprocess.run(["lean",target],text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (out/(name+".log")).write_text(result.stdout)
    if bad:
        # The mutation must be well typed and break definitional equality
        # at the binding, not parsing, the provider or the general lemma.
        line=text[:text.index("  rfl\n",text.index("theorem binding (run"))].count("\n")+1
        assert result.returncode and result.stdout.count("error:")==1 and (
            f".lean:{line}:" in result.stdout and "rfl" in result.stdout), result.stdout
        print(name,"refused at binding")
    else:
        assert result.returncode==0 and "sorryAx" not in result.stdout, result.stdout
        for decl in ("binding","selected","replaceWorkers"):
            assert f".Paired.{decl}' depends on axioms: [propext, Quot.sound]" in result.stdout
        print(name,"proved",hashlib.sha256(text.encode()).hexdigest())


def main(work,folder):
    out=work/"checks"
    out.mkdir()
    prefix=None
    for name in ("windows","peer"):
        path=work/name/folder/"caller.lean"
        source=path.read_text()
        assert source.count(INDEX)==1
        part,body=source.split(INDEX)
        common,n=re.subn(r"(?m)^-- Graph BLAKE3 [0-9a-f]{64}$","",part)
        assert n==1 and (prefix is None or common==prefix)
        prefix=common
        archive=(work/name/folder/"lib.a").read_bytes()
        assert archive==(work/name/"native/lib.a").read_bytes()
        print(name,"generated",hashlib.sha256(source.encode()).hexdigest(),
              "archive",hashlib.sha256(archive).hexdigest())
        check(out,name,source,name=="peer")
    print("common",hashlib.sha256(prefix.encode()).hexdigest())
    for tag,old,new in [
        ("actual","fn0_3 run fuel v4 v5","fn0_3 run fuel v4 v4"),
        ("longer","requireTrue (decide (v0.length = v1.length))","requireTrue true"),
        ("partial","requireTrue (decide ((← modulo v0.length (4 : Nat)) = (0 : Nat)))","requireTrue true"),
    ]:
        assert body.count(old)==1
        check(out,tag,part+INDEX+body.replace(old,new),True,True)


if __name__=="__main__":
    if not __debug__ or len(sys.argv) not in (2,3):
        raise SystemExit("pairing.py DIRECTORY [FOLDER]")
    main(Path(sys.argv[1]).resolve(),sys.argv[2] if len(sys.argv)==3 else "native")

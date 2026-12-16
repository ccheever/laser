"""Count physical lines and estimate how much stock Rust remains in the overlay."""
from difflib import SequenceMatcher
from pathlib import Path
import os,shutil,sys,tempfile
sys.path.insert(0,str(Path(__file__).parent/"adapter"))
from overlay import install
rust=Path(os.environ["RUST_TREE"])


def lines(files):
    return sum(len(f.read_text().splitlines()) for f in files)


print("local K",lines(Path(".").glob("*.lsrk")))
print("generated K data",lines(Path("tables").glob("*.lsrk")))
print("vendor K",lines(Path("vendor").rglob("*.lsrk")))
adapter=Path("oracle/adapter")
for ext in ("rs","py"):
    files=list(adapter.glob("*."+ext))
    audit=[p for p in files if p.stem in ("integrate","store_audit","boot_audit","config_audit","input_audit","record_audit","evolution_audit","queue_audit","generated","hits","paired","wrapper","audit","dependence","sites","site_tests")]
    print("adapter",ext,lines(set(files)-set(audit)),"integration",lines(audit))
for ext in ("lsrk","rs","py","js"):
    print("oracle",ext,lines(Path("oracle").glob("*."+ext)))
print("shell",lines([Path("check.sh")]))
with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as directory:
    dst=Path(directory)
    shutil.copytree(rust/"delivery/tests",dst/"delivery/tests")
    install(rust,dst)
    for name in ("delivery","trust"):
        original=same=generated=0
        for path in sorted((rust/name/"src").rglob("*.rs")):
            if "tests" in path.parts or path.name.endswith("_tests.rs") or path.name=="tests.rs": continue
            # The replacement trust lib has no child modules. The original
            # sibling files are still on disk for the reference rebuild.
            if name=="trust" and path.name!="lib.rs": continue
            before=path.read_text().splitlines()
            after=(dst/path.relative_to(rust)).read_text().splitlines()
            matches=sum(m.size for m in SequenceMatcher(None,before,after,autojunk=False).get_matching_blocks())
            print(path.relative_to(rust),len(before),matches,len(after))
            same+=matches
            original+=len(before)
            generated+=len(after)
        print(name,"original",original,"unchanged",same,"after",generated)

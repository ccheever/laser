"""Prove a preflight-to-read handoff at the linked sites of one Ibex3 executable."""
# @ref LLP 0049.017.014#chunk-contracts
import argparse
import shutil
import subprocess as sp
from pathlib import Path
import sys
import tempfile
from time import perf_counter

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from inplace import replay as pages
from relocate import instantiate

ULTRA = "8b24fe5db91ab5e9cf54e406eafcdfc491cbb1e9"


def bind(folder, exe):
    _, publish = instantiate(folder, exe)
    (exe.parent/"HandoffSites.lean").write_text(
        "import Guaranteed\n\nnamespace Handoff\n"
        f"def gateSite : Nat := {publish:#x}\nend Handoff\n")


def conflicts(lib):
    # A second client lets two *different* payloads pass validation.
    # Keep its call sites out of the proved producer/reader executable.
    import build
    import recheck
    folder = lib.parent/"bin"
    probe = folder/"either"
    shutil.copyfile(build.HERE/"slot.rs", folder/"slot.rs")
    shutil.copyfile(HERE/"either.rs", folder/"either.rs")
    sp.run(["rustc", build.TOOLCHAIN, "--edition=2021", "-O", "-Dwarnings",
            "--cfg", "test", "either.rs", "-Clink-arg=settle.o", "-o", probe], cwd=folder, check=True)

    def gate(exe):
        return recheck.read(exe, ["settle"])["settle"][1]

    before = probe.read_bytes()
    assert gate(probe) == gate(folder/"read")
    sp.run([probe], cwd=folder, check=True)
    assert probe.read_bytes() == before


def verify(lib, lean, o2, model):
    conflicts(lib)
    pages.verify(lib, lean, o2, model)
    from cuts import audit
    start = perf_counter()
    record = ""
    for part in ("Sites", "Send", "View", "Names", "Read", "Run", "Hits"):
        name = "Handoff"+part
        folder = lib.parent/"bin" if part == "Sites" else HERE
        obj = lib/(name+".olean")
        assert not obj.exists()
        record += lean("-R", folder, "-o", obj, folder/(name+".lean"))
    claims = ("takesBranch send grant validRowCount ready loaded retain duplicate useAt consume advance again "
              "zeroCount equalReads disagree sameView cross replyInside joined replay highBit "
              "changedView firstAcross twice bothRegions").split()
    audit(record, len(claims))
    for name in claims:
        assert f"'Handoff.{name}'" in record
    print(record.strip())
    print(f"Producer to reader {perf_counter()-start:.3f}s, {len(claims)} axiom audits")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("replay requires Python assertions")
    cli = argparse.ArgumentParser(description=__doc__)
    for name in ("laser", "p", "ultra", "bundle", "o2", "model"):
        cli.add_argument(name, type=Path)
    args = {k: v.resolve() for k, v in vars(cli.parse_args()).items()}
    o2, model = args.pop("o2"), args.pop("model")
    with tempfile.TemporaryDirectory() as folder:
        pages.retained.run(Path(folder).resolve(), **args, adapter=pages, worker=sys.modules[__name__],
                           independent=lambda lib, lean: verify(lib, lean, o2, model))

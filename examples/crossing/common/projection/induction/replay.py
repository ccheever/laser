"""Check O2 induction over the linked K stagers before the native replay."""
# @ref LLP 0049.017.014#chunk-contracts
import argparse
from pathlib import Path
import sys
import tempfile
from time import perf_counter

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from cells import replay as cells
from installed import replay as installed

O2 = "843bf3dd810aed08aeb20d702e8b212df2c84591"


def verify(lib, lean, o2, model):
    from cuts import audit
    installed.dependencies(lib, lean, o2, model, revision=O2)
    start = perf_counter()
    # The equation exporter's pure prelude supplies Move and drive.
    # No generated functions or decoder refinements are required.
    for name, src in (("Source", "Core"), ("Induction", "isa/Induction")):
        path = lib/"O2"/(name+".lean")
        path.write_bytes(installed.committed(o2, O2, f"o2/lean/{src}.lean"))
        lean("-o", path.with_suffix(".olean"), path)
    record = ""
    for name in ("StageEntry", "Chunks", "Cycle", "StageCall", "Represent", "StagePair",
                 "PairLayout", "Retry", "SupplyISA", "OfferISA", "InstalledPair", "Boundaries"):
        obj = lib/(name+".olean")
        assert not obj.exists()
        record += lean("-R", HERE, "-o", obj, HERE/(name+".lean"))
    audit(record, 17)
    for name in ("InstalledPair.single", "InstalledPair.paired", "InstalledPair.first",
                 "InstalledPair.second", "InstalledPair.casesChecked", "StageISA.pair",
                 "StageISA.Sent.unique", "StageISA.installed", "StageISA.checks",
                 "StageISA.executes", "StageISA.Example.submit", "StageISA.Example.linked",
                 "StageISA.Policy.original", "StageISA.Policy.provide", "StageISA.Controls.complete",
                 "StageISA.Controls.firstCalls", "StageISA.Controls.wrongLength"):
        assert f"'{name}'" in record
    print(record.strip())
    print(f"Induction and staging checks {perf_counter()-start:.3f}s")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("replay requires Python assertions")
    cli = argparse.ArgumentParser(description=__doc__)
    for name in ("laser", "p", "ultra", "bundle", "o2", "model"):
        cli.add_argument(name, type=Path)
    args = {k: v.resolve() for k, v in vars(cli.parse_args()).items()}
    o2, model = args.pop("o2"), args.pop("model")
    with tempfile.TemporaryDirectory() as folder:
        cells.main(Path(folder).resolve(), **args,
                   independent=lambda lib, lean: verify(lib, lean, o2, model))

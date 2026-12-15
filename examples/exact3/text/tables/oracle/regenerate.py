"""Exercise UCD -> K in isolation. Check both synthetic and supplied official files."""
import os
from pathlib import Path
import re
import subprocess
import sys

work = Path(os.environ["TMPDIR"])
root = Path(__file__).resolve().parents[1]
inputs = work / "sample"
output = work / "regenerated"
inputs.mkdir(exist_ok=True)
for file in (work / "reconstructed").glob("*.txt"):
    header = "# Version: 18.0.0" if file.stem == "emoji-data" else f"# {file.stem}-18.0.0.txt"
    (inputs / file.name).write_text(header + "\n" + file.read_text())
# The scalar fixture has no unused enum variants. Supply all tags in ABI
# order. This also gives the generator the SG alias for non-scalar data.
aliases = ["# PropertyValueAliases-18.0.0.txt"]
props = dict(LB="lb", EA="ea", BC="bc", GCB="GCB", INCB="InCB", SC="sc")
for prefix, name in re.findall(r"^const TT_([A-Z]+)_(\w+): u32=\d+$",
                               (work / "tables.lsrk").read_text(), re.M):
    if prefix in props:
        aliases.append(f"{props[prefix]} ; {name} ; {name} ; alt{name}")
(inputs / "PropertyValueAliases.txt").write_text("\n".join(aliases) + "\n")
for file, tag in [("LineBreak", "SG"), ("DerivedGeneralCategory", "Cs")]:
    with (inputs / (file + ".txt")).open("a") as stream:
        stream.write(f"D800..DFFF ; {tag}\n")


def compare(data, destination, label):
    subprocess.run([sys.executable, root / "gen_tables.py", data, destination], check=True)
    for name in ("lb", "bidi", "grapheme", "script", "names"):
        path = f"gen_{name}.lsrk"
        assert (root / path).read_bytes() == (destination / path).read_bytes(), path
    print(f"Regenerated all five K files from {label} inputs")


compare(inputs, output, "reconstructed")
if os.environ.get("EXACT_UCD_DIR"):
    compare(os.environ["EXACT_UCD_DIR"], work / "official-generated", "official")

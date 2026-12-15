"""Instrument copies of the reference test drivers, never the oracle crate."""
from pathlib import Path
import os, re

root = Path(os.environ["LANE_ROOT"])
tests = root / "rust/store/collection-api/tests"
out = root / "scratch"

def fixtures(path, name, extra="", edits=()):
    src = (tests / path).read_text()
    cases = re.findall(r'#\[test\]\s+fn (\w+)\(',src)
    for old,new in edits:
        assert old in src,old
        src=src.replace(old,new)
    (out / (name+".rs")).write_text(src.replace("#[test]", "")+"\n"+extra+
        "\npub fn cases() {\n"+"\n".join(f"    {t}();" for t in cases)+"\n}\n")

fixtures("ports.rs","ports",edits=[
    ("let bytes = encode(&SCHEMA, value).unwrap();",
     "let bytes = encode(&SCHEMA, value).unwrap();\n    sweep::<T>(&SCHEMA, &bytes);"),
])

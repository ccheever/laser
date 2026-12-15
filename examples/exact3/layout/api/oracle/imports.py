"""Probe the pinned compiler with unchanged field names, order and types."""
import json
import os
from pathlib import Path
import re
import subprocess

ROOT = Path(__file__).resolve().parents[1]
OUT = Path(os.environ["CARGO_TARGET_DIR"]).resolve() / "layout-api-imports"
LASER = os.environ["LASER"]


def attempt(*options):
    p = subprocess.run([LASER, *options, "--json"], cwd=OUT, text=True, capture_output=True)
    if p.returncode:
        return (p.stderr or p.stdout).strip().replace(str(OUT) + "/", "")
    assert json.loads(p.stdout)["ok"]
    return None


def consumers(records,qualified):
    from groups import assignments, production
    from run import SOURCES
    names=set(dict(records))
    result={}
    for group in assignments():
        files=SOURCES[1:] if group=="core" else production(group)
        text="\n".join((ROOT/path).read_text() for path in files)
        used=names & set(re.findall(r"\b\w+\b",re.sub(r"//[^\n]*","",text)))
        result[group]={"public":sorted(used & set(qualified)),
                       "joined":sorted(used - set(qualified))}
    return result


def probe():
    OUT.mkdir(exist_ok=True, parents=True)
    records = re.findall(r"^record (\w+):\n((?:\t.+\n)+)", (ROOT/"shared.lsrk").read_text(), re.M)
    native, wasm = [], []
    rejected = {}
    literals = {"f32": "0.0", "f64": "0.0", "bool": "false"}
    for name, body in records:
        (OUT/"fields.lsrk").write_text(f"pub record {name}:\n" + body)
        fields = re.findall(r"^\t(\w+): (\w+)$", body, re.M)
        assert len(fields) == len(body.splitlines())
        args = ", ".join(f"{k}: {literals.get(t, '0')}" for k, t in fields)
        key, kind = fields[0]
        read = {"f32": f"f32_to_bits(value.{key})",
                "f64": f"as_u32(f64_to_bits(value.{key}))"}.get(kind, f"as_u32(value.{key})")
        (OUT/"reader.lsrk").write_text(
            f'from "fields.lsrk" import {name}\npub fn la_read(value: {name}) -> u32:\n'
            f'\tfacets no_gc\n\treturn {read}\n')
        (OUT/"app.lsrk").write_text(
            f'from "fields.lsrk" import {name}\nfrom "reader.lsrk" import la_read\n'
            '@export_abi\nfn la_app() -> u32:\n\tfacets no_gc\n'
            f'\treturn la_read({name}({args}))\n')
        for target, accepted, flags in (("native64", native, ["--static-lib", "libapp.a"]),
                                        ("wasm32", wasm, ["-o", "app.wasm"])):
            error = attempt("build", "app.lsrk", "--target=" + target, "--release", "--lean", *flags)
            if error:
                rejected.setdefault(name, {})[target] = error
            else:
                accepted.append(name)
    for accepted in (native, wasm):
        assert "LaNodeKey" in accepted, rejected.get("LaNodeKey")
    qualified = [name for name in native if name in wasm]
    (OUT/"rejected.json").write_text(json.dumps(rejected, indent=2))
    print("record imports", len(native), "native", len(wasm), "wasm", len(qualified), "/", len(records), "both")
    return dict(records=len(records), native=native, wasm32=wasm, qualified=qualified,
                rejected=len(rejected), consumers=consumers(records,qualified))


if __name__=="__main__":
    print(json.dumps(probe(),indent=2))

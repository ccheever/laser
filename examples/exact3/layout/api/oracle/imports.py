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
    qualified = []
    rejected = {}
    records = re.findall(r"^record (\w+):\n((?:\t.+\n)+)", (ROOT/"shared.lsrk").read_text(), re.M)
    for name, body in records:
        (OUT/"fields.lsrk").write_text(f"pub record {name}:\n{body}")
        fields = re.findall(r"^\t(\w+): (\w+)$", body, re.M)
        assert len(fields) == len(body.splitlines())
        args = ", ".join(f"{k}: 0" for k, _ in fields)
        (OUT/"app.lsrk").write_text(
            f'from "fields.lsrk" import {name}\n@export_abi\nfn la_app() -> u32:\n'
            f'\tfacets no_gc\n\tlet data={name}({args})\n\treturn as_u32(data.{fields[0][0]})\n')
        error = attempt("build", "app.lsrk", "--release", "--lean", "--static-lib", "libapp.a")
        if error:
            rejected[name] = error
        else:
            qualified.append(name)
    assert "LaNodeKey" in qualified, rejected.get("LaNodeKey")
    (OUT/"fields.lsrk").write_text("pub record LaNodeKey:\n" + dict(records)["LaNodeKey"])
    (OUT/"reader.lsrk").write_text(
        'from "fields.lsrk" import LaNodeKey\npub fn la_read(key: LaNodeKey) -> u32:\n'
        '\tfacets no_gc\n\treturn key.index\n')
    (OUT/"call.lsrk").write_text(
        'from "fields.lsrk" import LaNodeKey\nfrom "reader.lsrk" import la_read\n'
        '@export_abi\nfn la_app(raw: u32) -> u32:\n\tfacets no_gc\n'
        '\treturn la_read(LaNodeKey(index: raw, generation: 1))\n')
    boundary = attempt("build", "call.lsrk", "--release", "--lean", "--static-lib", "libcall.a")
    (OUT/"app.lsrk").write_text(
        'from "fields.lsrk" import LaNodeKey\n@export_abi\nfn la_app(raw: u32) -> u32:\n'
        '\tfacets no_gc\n\tlet key=LaNodeKey(index: raw, generation: 1)\n\treturn key.index\n')
    wasm = attempt("build", "app.lsrk", "--target=wasm32", "--release", "--lean", "-o", "app.wasm")
    (OUT/"rejected.json").write_text(json.dumps(rejected, indent=2))
    print("record imports", len(qualified), "/", len(records), "native builds")
    return dict(records=len(records), native=qualified, rejected=len(rejected),
                call_boundary=boundary, wasm=wasm, consumers=consumers(records,qualified))


if __name__=="__main__":
    print(json.dumps(probe(),indent=2))

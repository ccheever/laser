"""Probe the pinned compiler with unchanged field names, order and types."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys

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
    names=set(records)
    result={}
    for group in assignments():
        files=SOURCES[1:] if group=="core" else production(group)
        text="\n".join((ROOT/path).read_text() for path in files)
        used=names & set(re.findall(r"\b\w+\b",re.sub(r"//[^\n]*","",text)))
        result[group]={"public":sorted(used & set(qualified)),
                       "joined":sorted(used - set(qualified))}
    return result


RECORD = re.compile(r"^record (\w+):\n((?:\t.+\n)+)",re.M)
SCALARS = {"u8","u32","i32","u64","i64","f32","f64","bool"}


def modules(shared):
    """Move the Copy closure to one sibling, preserving field order and names."""
    records=dict(RECORD.findall(shared))
    fields={name:set(re.findall(r"^\t\w+: (\w+)$",body,re.M)) for name,body in records.items()}
    public=set()
    while True:
        ready={name for name,types in fields.items() if types and types<=SCALARS|public}
        if ready==public:
            break
        public=ready
    names=[name for name in records if name in public]
    declarations=["pub record "+name+":\n"+records[name] for name in names]
    private=RECORD.sub(lambda m: "" if m[1] in public else m[0],shared)
    return private, "\n".join(declarations), names


def consumer(body, fields, module="fields.lsrk"):
    """Import the referenced types and their transitive record fields."""
    records=dict(RECORD.findall(fields.replace("pub record ","record ")))
    def used(text):
        return records.keys() & set(re.findall(r"\b\w+\b",re.sub(r"//[^\n]*","",text)))
    names=used(body)
    while True:
        nested=used("\n".join(records[name] for name in names))
        if nested<=names:
            break
        names.update(nested)
    if not names:
        return body
    header=f'from "{module}" import '+", ".join(n for n in records if n in names)
    return header+"\n"+body


def emit(folder):
    folder.mkdir(exist_ok=True,parents=True)
    root,fields,names=modules((ROOT/"shared.lsrk").read_text())
    (folder/"fields.lsrk").write_text(fields)
    (folder/"preamble.lsrk").write_text(root)
    return names


def example(name, records, sums):
    # All modules import the complete nominal record graph, even if a
    # consumer only reads one top-level field. Keep the sum layouts too.
    deps={}
    used={}
    def construct(kind):
        if kind in sums:
            used[kind]=sums[kind]
            return kind+"."+sums[kind].split()[0]
        if kind not in records:
            return {"f32":"0.0","f64":"0.0","bool":"false"}.get(kind,"0")
        fields=re.findall(r"^\t(\w+): (\w+)$",records[kind],re.M)
        assert len(fields)==len(records[kind].splitlines())
        args=", ".join(f"{key}: {construct(t)}" for key,t in fields)
        deps[kind]=records[kind]
        return f"{kind}({args})"

    def read(kind, value):
        if kind in records:
            for field,t in re.findall(r"^\t(\w+): (\w+)$",records[kind],re.M):
                if t not in sums:
                    return read(t, value+"."+field)
            raise AssertionError(kind)
        if kind=="bool":
            return f"if {value}: return 1\n\treturn 0"
        return "return "+{"f32": f"f32_to_bits({value})",
                           "f64": f"as_u32(f64_to_bits({value}))"}.get(kind,f"as_u32({value})")

    arg=construct(name)
    fields="".join(f"sum {key}:\n{body}" for key,body in used.items())
    fields+="".join(f"pub record {key}:\n{body}" for key,body in deps.items())
    imports='from "fields.lsrk" import '+", ".join(deps)+"\n"
    reader=imports+f"pub fn la_read(value: {name}) -> u32:\n\tfacets no_gc\n\t{read(name,'value')}\n"
    app=imports+'from "reader.lsrk" import la_read\n@export_abi\nfn la_app() -> u32:\n'
    app+=f"\tfacets no_gc\n\treturn la_read({arg})\n"
    return fields,reader,app


def probe():
    OUT.mkdir(exist_ok=True, parents=True)
    shared=(ROOT/"shared.lsrk").read_text()
    records=dict(RECORD.findall(shared))
    sums=dict(re.findall(r"^sum (\w+):\n((?:\t.+\n)+)",shared,re.M))
    native, wasm = [], []
    rejected = {}
    for name in records:
        fields,reader,app=example(name,records,sums)
        (OUT/"fields.lsrk").write_text(fields)
        (OUT/"reader.lsrk").write_text(reader)
        (OUT/"app.lsrk").write_text(app)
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
    assert qualified==modules(shared)[2], rejected
    print("record imports", len(native), "native", len(wasm), "wasm", len(qualified), "/", len(records), "both")
    return dict(records=len(records), native=native, wasm32=wasm, qualified=qualified,
                rejected=len(rejected), consumers=consumers(records,qualified))


if __name__=="__main__":
    if sys.argv[1:]==["--emit"]:
        folder=OUT/"shared"
        print(len(emit(folder)),"public records in",folder)
    elif len(sys.argv)==1:
        print(json.dumps(probe(),indent=2))
    else:
        sys.exit("usage: python3 oracle/imports.py [--emit]")

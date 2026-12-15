"""Exercise imported records and signatures on native and wasm32."""
import shutil
from pathlib import Path


def schema_files(dest):
    decl = Path("types.lsrk")
    records = {}
    for line in decl.read_text().splitlines():
        if line.startswith("pub record "):
            name = line.split()[2].rstrip(":")
            if name in records:
                raise ValueError(f"duplicate shared declaration {name}")
            records[name] = []
        elif line.startswith("\t"):
            field, kind = line.strip().split(": ")
            if kind not in {"u8", "u32", "u64", "i32", "i64"}:
                raise ValueError(f"unsupported field {name}.{field}")
            records[name].append(field)
        elif line and not line.startswith("//"):
            raise ValueError(f"non-schema line {line!r}")
    dest.mkdir(exist_ok=True, parents=True)
    shutil.copyfile(decl, dest / decl.name)
    for consumer, start in [("peer", 1), ("client", 101)]:
        lines = [f'from "types.lsrk" import {name}' for name in records]
        if consumer == "client":
            lines.append('from "peer.lsrk" import cp_peer')
            lines.extend(f'from "peer.lsrk" import cp_exchange_{i}' for i in range(len(records)))
        for n, (name, fields) in enumerate(records.items()):
            if consumer == "peer":
                lines.extend(["", f"pub fn cp_exchange_{n}(value: {name}) -> {name}:",
                              "\tfacets no_gc", "\treturn value"])
            expr = f"cp_exchange_{n}(original)" if consumer == "client" else "original"
            fields_with_values = [(f, (i + start + n) % 251) for i, f in enumerate(fields)]
            init = ", ".join(f"{f}: {v}" for f, v in fields_with_values)
            lines.extend(["", f"fn cp_{consumer}_{n}(ok: u32) -> u32:", "\tfacets no_gc",
                          f"\tlet original={name}({init})", f"\tlet copy={expr}"])
            lines.extend(f"\tif copy.{f}!={v}: return 0" for f, v in fields_with_values)
            lines.append("\treturn ok")
        lines.extend(["", f"pub fn cp_{consumer}(input: u32) -> u32:", "\tfacets no_gc",
                      "\tvar answer=" + ("cp_peer(input)" if consumer == "client" else "input")])
        lines.extend(f"\tanswer=cp_{consumer}_{n}(answer)" for n in range(len(records)))
        lines.append("\treturn answer")
        if consumer == "client":
            lines += ["", "pub fn test_cp_imports() -> bool:", "\tfacets no_gc",
                      "\treturn cp_client(217038)==217038"]
        (dest / f"{consumer}.lsrk").write_text("\n".join(lines) + "\n")
    return dict(records=len(records), fields=sum(map(len, records.values())), consumers=2)


def imported_owner(source, declaration=Path("types.lsrk")):
    """Replace only the exact frozen prefix with record imports."""
    import re
    schema = declaration.read_text()
    if not source.startswith(schema):
        raise ValueError("owner must start with the unchanged core-plan schema")
    body = source[len(schema):]
    names = re.findall(r"^pub record (\w+):", schema, re.M)
    used = set(re.findall(r"\bCp\w+\b", re.sub(r"//[^\n]*", "", body)))
    names = [name for name in names if name in used]
    return "".join(f'from "types.lsrk" import {name}\n' for name in names) + body


def loan_files(dest):
    """Probe nested signatures and storage loans outside the native owner."""
    (dest / "nested.lsrk").write_text("""from "types.lsrk" import CpMeasurementToken

pub record LoanProbe:
	token: CpMeasurementToken
	accepted: bool
""")
    (dest / "borrow.lsrk").write_text("""from "types.lsrk" import CpMeasurementToken
from "nested.lsrk" import LoanProbe

pub fn cp_borrow(edit rows: Arena[CpMeasurementToken], edit sample: LoanProbe) -> bool:
	facets no_gc, fuel
	if not rows.push(sample.token): return false
	sample.accepted=true
	return true
""")
    (dest / "loan.lsrk").write_text("""from "types.lsrk" import CpMeasurementToken
from "nested.lsrk" import LoanProbe
from "borrow.lsrk" import cp_borrow

pub fn test_cp_loans() -> bool:
	facets no_gc, fuel
	var rows: Arena[CpMeasurementToken]=arena_new(0)
	var sample=LoanProbe(token: CpMeasurementToken(epoch: 0x100000001, generation: 17), accepted: false)
	if not cp_borrow(edit rows:, edit sample:): return false
	if not sample.accepted or rows.len!=1: return false
	let token=rows.at(0)
	return token.epoch==0x100000001 and token.generation==17
""")

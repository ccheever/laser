"""Compare private timing and control methods at the same raw inputs."""
from pathlib import Path
import json

def check_precision(log,refresh,row):
    rows=[json.loads(line.split("PRECISION ",1)[1]) for line in log.split("\n") if "PRECISION " in line]
    required={0,1,1<<63,0x7ff0000000000000,0xfff0000000000000,0x7ff8000000000000}
    for i in range(3):
        assert required.issubset({v[i] for v in rows})
    data="".join(json.dumps(v)+"\n" for v in rows)
    path=Path("oracle/precision.jsonl")
    if refresh: path.write_text(data)
    assert path.read_text()==data
    row["precision"]=len(rows)

def precision_tests(lit):
    cases=[]
    def matches(name,bits):
        return f"{name}!={name}" if bits is None else f"f32_to_bits({name})=={bits}"
    for line in Path("oracle/precision.jsonl").read_text().splitlines():
        a,b,c,total,rounded,valid,error=json.loads(line)
        msg=error or ""
        cases.append(f"""
pub fn test_haptic_floats_{len(cases)}() -> bool:
	facets no_gc, fuel
	let start=f64_from_bits(0x{a:016x})
	let offset=f64_from_bits(0x{b:016x})
	let value=f64_from_bits(0x{c:016x})
	let sum=f64_to_f32(start)+f64_to_f32(offset)
	let param=f64_to_f32(value)
	if not ({matches('sum',total)}) or not ({matches('param',rounded)}): return false
	if at_haptics_timing(start:, offset:)!={str(valid).lower()}: return false
	var buf: Arena[u8]=arena_new(0)
	let ok=at_haptics_dynamic(id: b"AudioPanControl", start:, offset:, value:, edit buf:)
	return ok=={str(error is None).lower()} and buf.len=={len(msg)} and buf.as_slice().eq_at(0,{lit(msg)})
""")
    return "".join(cases)

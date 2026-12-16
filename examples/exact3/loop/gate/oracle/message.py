"""Exercise the stock budget formatting block, including processor notes."""
import json
from pathlib import Path


def run(c,count=1_000_000):
    gate=(c.tree/'loop/src/gate.rs').read_text()
    process=(c.tree/'loop/src/process.rs').read_text()
    start=gate.index('let mut failure = if over_wall')
    end=gate.index('if let Some(reason) = &failure',start)
    pos=process.index('pub(crate) fn tail(')
    code=Path('oracle/message.rs').read_text().replace('/*FAILURE*/',gate[start:end])
    code=code.replace('/*TAIL*/',process[pos:process.index('\n}',pos)+2])
    (c.work/'message.rs').write_text(code)
    c.run(['rustc','--edition=2021','message.rs','-O','-L','.','-l','static=gate','-o','message'])
    rows=c.run(['./message','24','record'])
    path=Path('oracle/message-vectors.txt')
    if not path.exists() and count<1_000_000:
        path.write_text(rows)
    assert rows==path.read_text()
    cases,notes,failures=map(int,c.run(['./message',str(count)]).split())
    assert cases==count and 0<notes<failures<cases
    return dict(cases=cases,notes=notes,failures=failures)


def literal(data):
    return 'b"'+''.join(f'\\x{x:02x}' for x in data)+'"'


def tests():
    for i,row in enumerate(Path('oracle/message-vectors.txt').read_text().splitlines()):
        *numbers,activity,unit,log,answer=json.loads(row)
        keys='decision confirming note cpu wall files old_cpu old_files seconds millis elapsed'.split()
        args=', '.join(f'{k}: {str(n).lower()}' for k,n in zip(keys,numbers))
        args+=f', activity: {literal(activity)}, unit: {literal(unit)}, log: {literal(log)}'
        n=len(answer)
        yield f'''pub fn test_lo_gate_message_{i}() -> bool:
	var dst: FixedArray[u8,{max(n,1)}]=fixed_new()
	if lo_gate_message({args}, edit dst: dst.as_mut_slice())!={n}: return false
	return dst.as_slice().eq_at(0,{literal(answer)})
'''
    yield Path('oracle/message-guards.lsrk').read_text()

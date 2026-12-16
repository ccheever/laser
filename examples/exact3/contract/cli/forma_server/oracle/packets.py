"""Replay verbatim import-plan and malformed stream inputs separately."""
import hashlib
import group_runner as g
from traces import canonical
from wire import literal

def generate(seen):
    rows=[r for r in seen if 'plan' in r]
    raw,=[r for r in seen if 'invalid' in r]
    assert len(rows)==5 and raw==dict(oversize=1<<21,invalid=[255,254])
    out=['''from "channel.lsrk" import CliFormaLoan, cli_forma_loan
from "wire.lsrk" import CliFormaLine, cli_forma_line, cli_forma_line_limit

fn cli_packet_check(s: Slice[u8],start,size,req: u32) -> bool:
	facets no_gc, fuel
	let d=cli_forma_loan(s:,key: b"design")
	let r=cli_forma_loan(s:,key: b"request")
	return d.valid and d.at==10 and d.size==size and r.valid and r.at==start and r.size==req

pub fn test_cli_packet_raw() -> bool:
	facets no_gc, fuel
	var buf: FixedArray[u8,32]=fixed_new()
	let limit=cli_forma_line_limit()
''']
    for i,(frame,state) in enumerate(((b'x'*raw['oversize'],4),(bytes(raw['invalid']),3),(b'{"method":"hello"}',5))):
        out.append(f'\tlet r{i}=cli_forma_line(src: {literal(frame+bytes([10]))},limit:,prior: 0,dropping: false,eof: false,edit line: buf.as_mut_slice())\n')
        out.append(f'\tif r{i}.used!={len(frame)+1} or r{i}.state!={state}: return false\n')
    out.append('\treturn true\n')
    for i,r in enumerate(rows):
        data=canonical(dict(request=r['plan'],design=r['text'])).encode()
        design=canonical(r['text']).encode()
        req=canonical(r['plan']).encode()
        start=len(data)-len(req)-1
        assert data[10:10+len(design)]==design and data[start:-1]==req
        out.append(f'\npub fn test_cli_packet_{i}() -> bool:\n\tfacets no_gc, fuel\n')
        out.append(f'\treturn cli_packet_check(s: {literal(data)},start: {start},size: {len(design)},req: {len(req)})\n')
    p=g.work/'packets_test.lsrk'
    p.write_text(''.join(out))
    return hashlib.sha256(p.read_bytes()).hexdigest()

def check():
    g.run(2,'packets',[g.laser,'test','packets_test.lsrk'])
    assert g.evidence['rungs']['2'][-1]['passed']==6
    g.wasm_replay('packets_wasm',('packets',))

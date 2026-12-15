"""Translate pinned Rust price-event transcripts to K test inputs."""
from pathlib import Path
import json
import struct


def encode(data):
    return 'b"'+''.join('\\x%02x'%x for x in data)+'"'


def events(files):
    cases = sorted({line for p in files for line in Path(p).read_text().splitlines()})
    calls = []
    sizes = [1]
    total = 0
    for line in cases:
        rows, text, trace = json.loads(line)
        assert len(rows)%5==0
        packed = struct.pack('<'+'Q'*len(rows),*rows)
        output = b''.join(struct.pack('<7Q',*item) for item in trace)
        sizes.append(len(rows))
        total += len(trace)
        calls.append(f'''pub fn test_lo_budget_{len(calls)}() -> u32:
\tfacets no_gc, fuel
\treturn lo_budget_case(words: {encode(packed)}, text: {encode(text.encode())}, events: {encode(output)})
''')
    assert total>0
    header = f"""fn lo_budget_case(words, text, events: Slice[u8]) -> u32:
\tfacets no_gc, fuel
\tvar data: FixedArray[u64, {max(sizes)}]=fixed_new()
\tvar state: FixedArray[u64, {1+8*(max(sizes)//5)}]=fixed_new()
\tlet count=words.len/8
\tfor j in 0..<count:
\t\tdata[j]=words.read_u64_le(j*8)
\tlet rows=data.as_slice().take(count)
\tlet need=1+8*(count/5)
\tif lo_units_price_start(rows:, text:, edit cells: state.as_mut_slice().take_mut(need-1))!=as_u64(need): return 1
\tif lo_units_price_start(rows:, text:, edit cells: state.as_mut_slice().take_mut(need))!=as_u64(need): return 2
\tif state[0]!=0: return 3
\tfor j in 0..<events.len/56:
\t\tlet k=j*56
\t\tlet pos=as_u32(events.read_u64_le(k))
\t\tlet row=as_u32(events.read_u64_le(k+8))
\t\tlet flag=events.read_u64_le(k+16)!=0
\t\tlet at=1+row*6
\t\tlet result=lo_units_price_event(rows:, position: pos, index: row, entering: flag, checked: true, edit cells: state.as_mut_slice().take_mut(need))
\t\tif result!=0: return 4
\t\tif state[0]!=events.read_u64_le(k+24): return 5
\t\tif state[at+1]!=events.read_u64_le(k+40): return 6
\t\tif state[at+1]!=0 and state[at]!=events.read_u64_le(k+32): return 7
\t\tif state[at+2]!=events.read_u64_le(k+48): return 8
\treturn 0
"""
    return dict(cases=len(cases),events=total), header+'\n'.join(calls)


def instrument(dest):
    p=dest/'loop/src/units/budget.rs'
    code=p.read_text()
    code=code.replace('    sum: u64,','    sum: u64,\n    observed:Vec<[u64;7]>,')
    code=code.replace('            sum: 0,','            sum: 0,\n            observed:Vec::new(),')
    code=code.replace('fn apply(&mut self, position:', 'fn stock_apply(&mut self, position:')
    helpers = [Path('oracle',name+'.rs').read_text() for name in ['price_data','trace']]
    p.write_text(code+'\n'+'\n'.join(helpers))


def adapter(dest):
    p=dest/'loop/src/units/budget.rs'
    code=p.read_text()
    code=code.replace('    sum: u64,','    sum: u64,\n    words:Vec<u64>,\n    state:Vec<u64>,')
    code=code.replace("fn new(units: &'a Units) -> Self {",
                      "fn new(units: &'a Units) -> Self {\n        let (words,state)=lo_begin(units);")
    code=code.replace('            sum: 0,','            sum: 0,\n            words,\n            state,')
    start=code.index('    fn apply(&mut self, position:')
    end=code.index('\n}',start)
    code=code[:start]+code[end:]
    helpers=[Path('oracle',name+'.rs').read_text() for name in ['price_data','price_adapter']]
    p.write_text(code+'\n'+'\n'.join(helpers))


def faults(run, laser, path, source):
    mutations = {
        'empty_prepare': ('if a==0xffffffffffffffff: return 0','if a==0xffffffffffffffff: return 1'),
        'ignore_command': ('if prep!=1: return prep','if prep==1: return prep'),
        'same_amount': ('cells[at+2]+=as_u64(position)-cells[at]','cells[at+2]+=as_u64(position)'),
        'charge_twice': ('if depth!=0:', 'if depth>1:'),
        'early_leave': ('if depth>1:', 'if depth>2:'),
        'last_active': ('if a>b: return a','if a<b: return a'),
        'rollback': ('if checked and total<cost: return 3','if checked and total<cost: return 2'),
        'backward': ('depth==0 or as_u64(position)<cells[at]', 'depth==0 and as_u64(position)<cells[at]'),
        'short': ('if need>as_u64(cells.len): return need', 'if need>as_u64(cells.len): return 0'),
        'winner_price': ('entry: after)', 'entry: before)'),
    }
    rejected=[]
    for label,(before,after) in mutations.items():
        assert source.count(before)==1, label
        (path/'fault.lsrk').write_text(source.replace(before,after))
        run([laser,'build','fault.lsrk','--dev','--lean','--target=wasm32','-o','fault.wasm'],cwd=path)
        out=run(['node','oracle/budget.js',path/'fault.wasm','oracle/events.jsonl'],reject=True)
        assert 'AssertionError' in out,(label,out[-250:])
        rejected.append(label)
    return dict(command='laser build fault.lsrk --dev --lean --target=wasm32 -o fault.wasm && node oracle/budget.js fault.wasm oracle/events.jsonl',
                refused=rejected)

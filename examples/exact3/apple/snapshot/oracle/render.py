"""Use the stock two-item document to exercise the typed adapter and its loans."""
from pathlib import Path
import json,document

def tests():
    path=Path('oracle/vectors.txt')
    row=next(json.loads(x) for x in path.read_text().splitlines() if x.startswith('["document"'))
    _,_,_,_,_,order,info,text,sides,expected=row
    assert order==[0,1]
    def literal(value): return 'b"'+''.join('\\x%02x'%b for b in value)+'"'
    initial=document.tests(path).split('\tif apple_snapshot_view(')[0]
    out=[initial.replace('test_apple_document','test_apple_render')]
    def add(line): out.append('\t'+line)
    add('var probes: FixedArray[AppleProbe,2]=fixed_new()')
    for i in range(2):
        a=info[11*i:11*i+11]
        spans=', '.join(f'{s}: AppleSpan(start: {a[j]}, len: {a[j+1]})' for j,s in zip([3,5,7,9],['label','text','role','tier']))
        add(f'probes[{i}]=AppleProbe(kind: {a[0]}, first: {a[1]}, count: {a[2]}, {spans}, has_label: {1-i}, has_text: {i}, content: 1, rank: 0, interactive: 1, clipped: 0, x: 0, y: 0, width: 0, height: 0, left: 0, top: 0, right: 0, bottom: 0)')
    raw=expected.encode()
    for name,kind,length in [('ranks','i64',2),('paint','u32',2),('scratch','u32',24),('dst','u8',len(raw)),('short','u32',1),('few','AppleProbe',1)]:
        add(f'var {name}: FixedArray[{kind},{length}]=fixed_new()')
    add('dst[0]=99')
    call=f'apple_snapshot_render(held:, handle: 9, header: header.as_slice(), rows: rows.as_slice(), geom: geom.as_slice(), visible: hidden.as_slice(), probes: probes.as_slice(), text: {literal(text)}, source: b"{{}}", sides: {literal(sides.encode())}, edit order: view.as_mut_slice(), edit info: info.as_mut_slice(), edit ranks: ranks.as_mut_slice(), edit inputs: inputs.as_mut_slice(), edit offsets: offsets.as_mut_slice(), edit scratch: scratch.as_mut_slice(), edit paint: paint.as_mut_slice(), edit path: path.as_mut_slice(), edit dst: dst.as_mut_slice())'
    for a,b in [('handle: 9','handle: 8'),('source: b"{}"','source: b"["'),('probes.as_slice()', 'few.as_slice()'),('hidden.as_slice()','none'),('text: '+literal(text),'text: b""')]+[(field+'.as_mut_slice()', 'short.as_mut_slice()') for field in ['info','inputs','paint','scratch']]:
        assert a in call
        add('if '+call.replace(a,b)+'!=-1 or dst[0]!=99: return false')
    add(f'if {call}!={len(raw)} or not dst.as_slice().eq_at(0,{literal(raw)}): return false')
    add('var root=probes[0]')
    add('root.has_label=0')
    add('root.interactive=0')
    add('root.rank=-7')
    add('root.left=9')
    add('probes[0]=root')
    add('hidden[1]=0')
    add(f'if {call}<0 or inputs[0]!=1 or inputs[6]!=9 or ranks[0]!=-7: return false')
    add(f'if info[4]!={info[17]}: return false')
    add('hidden[1]=1')
    add(f'if {call}<0 or info[4]!=0: return false')
    add('root.content=0')
    add('hidden[1]=0')
    add('probes[0]=root')
    add(f'return {call}>0 and info[4]==0')
    return '\n'.join(out)+'\n'

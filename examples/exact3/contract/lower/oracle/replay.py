"""Emit K checks from the complete set of committed Rust results."""
from pathlib import Path
import collections, csv

oracle = Path(__file__).resolve().parent
raw = (oracle/'vectors.tsv').read_text()
def lit(x):
    return 'b"'+''.join(chr(b) if 32<=b<127 and b not in (34,92) else f'\\x{b:02x}' for b in bytes.fromhex(x))+'"'
def call(name, labels, vals):
    assert len(labels.split())==len(vals)
    return 'cl_replay_'+name+'('+', '.join(k+': '+v for k,v in zip(labels.split(),vals))+')'
cases = collections.defaultdict(list)
for row in csv.reader(raw.splitlines(), delimiter='\t'):
    tag, *args = row
    if tag == 'identity':
        test = f'cl_compiler_identity()=={args[0]}'
    elif tag == 'operand':
        w, n, status, value = args
        test = f'cl_operand(n: {n}, width: {w}, edit result: buf.as_mut_slice())=={status} and buf[0]=={value}'
    elif tag == 'local':
        before, at, after = map(int,args)
        test = f'cl_next_local({before})=={at<<32|after}'
    elif tag in ('keep','merge'):
        data, rows, split, limit, want = args
        test=call('order','data encoded want split limit keep',[lit(data),lit(rows),lit(want),split,limit,str(tag=='keep').lower()])
    elif tag=='rank':
        test=call(tag,'id message rank web info site close',[lit(args[0]),lit(args[1]),*args[2:]])
    elif tag in ('display','limit','line'):
        func,labels={'display':('diag','id msg attrs text expected'),'limit':('limit','id message'),
                     'line':('line','close sites indices expected')}[tag]
        test=call(func,labels,list(map(lit,args)))
    elif tag=='lookup':
        test=call(tag,'name index entry',[lit(args[0]),args[1],lit(args[2])])
    elif tag=='rename':
        test=call(tag,'index pair',[args[0],lit(args[1])])
    elif tag=='token':
        test=f'cl_style_names_renamed_token(value: {lit(args[0])}, rows: {lit(args[1])})=={args[2]}'
    elif tag=='press':
        test=call(tag,'rows bits name expected',[lit(args[0]),args[1],lit(args[2]),lit(args[3])])
    else:
        raise ValueError(row)
    cases[tag].append('  if not ('+test+'): return false\n')
def replay(tags):
    body = (oracle/'replay.lsrk').read_text() + (oracle/'refusal.lsrk').read_text()
    for tag in tags:
        for i in range(0,len(cases[tag]),12):
            body += f'\npub fn test_cl_{tag}_{i}() -> bool:\n  facets no_gc, fuel\n'
            if tag == 'operand':
                body += '  var buf: FixedArray[u64,1]=fixed_new()\n'
            body += ''.join(cases[tag][i:i+12])+'  return true\n'
    return body

"""Portable fixtures for typed rows and the dispatch output stream."""
import json,re,replay
from pathlib import Path
from replay import literal
from scenarios import words

def raw(values):
    return 'b"'+words(values)+'"'

def cases(name):
    body=[Path('oracle/'+name+'_test.lsrk').read_text()]
    if name=='publish':
        body.insert(0,'from "truncated.lsrk" import lo_trace_truncated')
        (replay.work/'truncated.lsrk').write_text(private())
        for i,line in enumerate(Path('oracle/dispatch.jsonl').read_text().splitlines()):
            (w,count,commands,labels,text),result,out,_=json.loads(line)
            body.append(f'''pub fn test_lo_trace_dispatch_{i}() -> bool:
	facets no_gc, fuel
	return lo_trace_dispatch_case(raw:{raw(w)},count:{count},calls:{raw(commands)},units:{raw(labels)},text:{literal(text)},want:{raw(result)},file:{literal(out)})''')
    if name=='project':
        for i,(events,reserved,row) in enumerate(json.loads(Path('oracle/capture.json').read_text())):
            text=row['id']+row['command']
            meta=[3,(3<<32)+4,2**64-1,0]
            for path in row['writes']:
                meta.extend([(len(text)<<32)+len(path),0,0,0])
                text+=path
            body.append(f'''pub fn test_lo_trace_seal_{i}() -> bool:
	facets no_gc, fuel
	return lo_trace_seal_case(raw:{raw(meta)},text:{literal(text+events+row['recording'])},offset:{len(text)},reserved:{str(reserved!=None).lower()},slots:{reserved or 0})''')
    return body

def private():
    # Observe the helper's return directly. A failed write otherwise
    # poisons p, masking any missing propagation at the next literal.
    src=(replay.work/'trace.lsrk').read_text()
    selected=['from "types.lsrk" import LoSpan','from "unit_catalog.lsrk" import lo_catalog_span, lo_catalog_word', 'const LO_TRACE_NONE:u32=0xffffffff']
    for name in ['put','span','fits','token','literal','failure']:
        selected.append(re.search(r'^fn lo_trace_'+name+r'\(.*?(?=^\S)',src,re.M|re.S)[0])
    return '\n'.join(selected)+'''
pub fn lo_trace_truncated() -> bool:
	facets no_gc, fuel
	var tape:Arena[u64]=arena_new(0)
	var dst:FixedArray[u8,17]=fixed_new()
	var cmd:FixedArray[u64,10]=fixed_new()
	var p:u32=0
	return not lo_trace_failure(edit tape:,edit dst:dst.as_mut_slice(),edit p:,command:cmd.as_slice(),labels:cmd.as_slice(),text:b"",reason:b"x",action:4)
'''

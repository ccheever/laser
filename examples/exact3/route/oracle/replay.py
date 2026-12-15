"""Emit literal Rust input and answer pairs. No K execution during generation."""
import json,os,re,subprocess,sys
from pathlib import Path
S=Path(os.environ['S'])


def literal(data):
    return 'b"'+''.join(chr(c) if 32<=c<127 and c not in [34,92] else f'\\x{c:02x}' for c in data)+'"'


def answer(v):
    # serde_json::Value sorts keys. Restore declaration order for the wire test.
    if isinstance(v,list):
        return [answer(x) for x in v]
    if not isinstance(v,dict):
        return v
    for order in ['tab tabs next','name stack','id name url tab params fragment','id name url tab params',
                  'name url tab params','name params','code route message','code message',
                  'stack top depth location params','stack top depth params','indices fallback visits']:
        keys=order.split()
        if set(v)==set(keys):
            return {k:answer(v[k]) for k in keys}
    return {k:answer(x) for k,x in v.items()}


def encode(expected):
    wire=json.dumps(answer(json.loads(expected)),ensure_ascii=False,separators=(',',':'))
    def escape(m):
        token=m.group()
        if token in ('\\\\','\\"'):
            return token
        return f'\\u{ord(json.loads(chr(34)+token+chr(34))):04X}'
    return re.sub(r'\\(?:u[0-9a-fA-F]{4}|.)',escape,wire).encode()


def emit(i,source,expected):
    src=source.encode()
    raw=encode(expected)
    # Use only the region high-water mark, never a K answer.
    words=max(64,sizes[i])
    return f'''
pub fn test_route_vector_{i}() -> bool:
  facets no_gc, fuel
  var h: FixedArray[u32, {words}]=fixed_new()
  var dst: FixedArray[u8, {len(raw)}]=fixed_new()
  let n=route_run(src: {literal(src)}, edit dst: dst.as_mut_slice(), edit h: h.as_mut_slice())
  if n!={len(raw)}: return false
  let expect: Slice[u8]={literal(raw)}
  for j in 0..<expect.len:
    if dst[j]!=expect[j]: return false
  return true
'''


if __name__=='__main__':
    vectors=[json.loads(line) for line in (S/'vectors.jsonl').read_text().splitlines()]
    sizes=json.loads((S/'words.json').read_text())
    target=S/'replay.lsrk'
    indices=list(map(int,sys.argv[1:]))
    # Sample every dispatch operation, all ten wrong answers and the
    # independent boundary probes. Test a second batch if needed.
    tested={json.loads(vectors[i][0])["op"] for i in indices}
    for i,(req,_) in enumerate(vectors):
        q=json.loads(req)
        if q["op"] not in tested or 5315<=i<5325 or (i>=5315 and (
            q.get("arg") in ("/🍊","/߿","//b") or q["op"]=="rects" or
            q["op"]=="chain" and q["arg"]=="/a" or
            q["op"]=="check" and q["table"]["routes"][-1]["pattern"] in ("/:a9","/a}","/a)"))):
            if i not in indices: indices.append(i)
            tested.add(q["op"])
    assert indices
    for start in range(0,len(indices),32):
        batch=indices[start:start+32]
        print("laser test vectors",*batch,flush=True)
        target.write_text((S/'route.lsrk').read_text()+Path('tests.lsrk').read_text()+"".join(emit(i,*vectors[i]) for i in batch))
        result=subprocess.run([os.environ["LASER"],"test",target])
        if result.returncode: sys.exit(result.returncode)

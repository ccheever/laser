"""Emit literal Rust input and answer pairs. No K execution during generation."""
import json,os,subprocess,sys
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


def emit(i,source,expected):
    src=source.encode()
    raw=json.dumps(answer(json.loads(expected)),ensure_ascii=False,separators=(',',':')).encode()
    for c,escape in [(8,b'\\b'),(12,b'\\f'),(10,b'\\n'),(13,b'\\r'),(9,b'\\t')]:
        raw=raw.replace(escape,f'\\u{c:04X}'.encode())
    # Size for inputs and expansions, including snapshots. Never train on K answers.
    words=max(256,8*(len(src)+len(raw)))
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
    target=S/'replay.lsrk'
    target.write_text((S/'route.lsrk').read_text()+"".join(emit(i,*vectors[i]) for i in map(int,sys.argv[1:])))
    subprocess.run([os.environ["LASER"],"test",target],check=True)

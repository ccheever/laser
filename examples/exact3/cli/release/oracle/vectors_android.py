import json
from replay import lit

def cases(oracle):
    seen=set()
    for line in (oracle/'android.jsonl').read_bytes().splitlines():
        for row in json.loads(line)[-1]:
            key=json.dumps(row)
            if key in seen:continue
            seen.add(key)
            yield row

def replay(oracle):
    items=[(oracle/'android_vectors.lsrk').read_text()]
    for i,(op,flags,profile,dest,mode,path,detail,apk,permit,replies,answer) in enumerate(cases(oracle)):
        params=[('flags',bytes(flags)),('profile',profile),('destination',dest),('mode',mode),('path',path),
                ('detail',detail),('apk',bytes(apk)),('answers',bytes(replies)),('want',bytes(answer))]
        args=','.join(n+': '+lit(v) for n,v in params)
        items.append(f"""pub fn test_android_packet_{i}() -> bool:
	facets fuel
	return xcli_android_test({args},permit: {str(permit).lower()},op: {op})""")
    return '\n'.join(items)+'\n'

def wasm(oracle,w):
    (w/'android.json').write_text(json.dumps(list(cases(oracle))))

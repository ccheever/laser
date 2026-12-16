"""Replay complete selection histories, including every failed service call."""
import json
from replay import lit

def cases(oracle):
    seen=set()
    for line in (oracle/'host.jsonl').read_text().splitlines():
        stamp,sim,explicit,bits,answer,effects,steps=json.loads(line)
        for i,(args,fetched,words,text) in enumerate(steps):
            assert len(args)==i and i<12
            k=(stamp,sim,explicit is not None,bytes(args),fetched)
            if k in seen:continue
            seen.add(k)
            yield [*k,bytes(words),text.encode()]

def replay(oracle):
    items=[(oracle/'host_vectors.lsrk').read_text()]
    for i,(stamp,sim,explicit,answers,fetched,words,text) in enumerate(cases(oracle)):
        args=f'stamp: {stamp},sim: {sim},explicit: {explicit}'.lower()
        value='~0' if int(fetched)==2**64-1 else fetched
        items.append(f"""pub fn test_xcli_host_{i}() -> bool:
	facets fuel
	return xcli_h_test({args},a: {lit(answers)},f: {value},words: {lit(words)},text: {lit(text)})""")
    return '\n'.join(items)+'\n'

def wasm(oracle,w):
    (w/'host.json').write_text(json.dumps(list(cases(oracle)),default=list))

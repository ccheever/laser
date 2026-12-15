"""Encode harvested Rust inputs and complete answers in independent K tests."""
import os
import sys
from pathlib import Path

def blob(h):
    return 'b"' + ''.join(chr(b) if 32<=b<=126 and b not in (34,92) else f'\\x{b:02x}' for b in bytes.fromhex(h)) + '"'

def test(name, expr):
    return f'pub fn test_trust_{name}() -> bool:\n  facets no_gc, fuel\n  return {expr}\n'

cases=[]
proofs={}
seen=set()
for i,line in enumerate(Path(sys.argv[1]).read_text().splitlines()):
    op,*a=line.split(' ')
    if op=='case':
        label=a[0]
        continue
    if op in ('id','doc','hash'):
        if line in seen:
            continue
        seen.add(line)
    if op=='doc':
        expr=f'trust_replay_doc(role: {a[0]},err: {a[1]},s: {blob(a[2])})'
    elif op=='id':
        expr=f'trust_replay_id(key: {blob(a[1])},want: b"{a[0]}")'
    elif op=='verify':
        data,expect,trace=a
        for item in filter(None,trace.split(',')):
            pair=item[2:]
            assert proofs.setdefault(pair,item[:2])==item[:2]
        expr=f'trust_replay(data: {blob(data)},answers: {blob("01"+trace.replace(",",""))},expected: {blob(expect)})'
    elif op=='origin':
        expr=f'trust_valid_origin_url(s: {blob(a[2])},allow: {a[0]}==1)==({a[1]}==1)'
    elif op=='ed':
        expr=f'trust_replay_ed(pair: {blob(a[1])},valid: {a[0]}==1)'
    elif op=='parse':
        expr=f'trust_replay_parse(role: {a[0]},code: {a[1]},data: {blob(a[2])})'
    elif op=='hash':
        expr=f'trust_replay_hash(data: {blob(a[1])},expected: {blob(a[0])})'
    else:
        raise ValueError(op)
    cases.append(test(f'{op}_{i}',expr))
# KREPLAY_SIGNATURES=0 leaves out the verdicts' own Ed25519 checks (kreplay.sh
# screening a verifier file, whose answers come from the recorded trace).
for i,(pair,ok) in enumerate(proofs.items() if os.environ.get('KREPLAY_SIGNATURES')!='0' else []):
    cases.append(test(f'signature_{i}',f'trust_replay_ed(pair: {blob(pair)},valid: {int(ok)}==1)'))
print(len(proofs),'distinct verifier calls')
Path(sys.argv[2]).write_text(''.join(cases))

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
        items=[x for x in trace.split(',') if x]
        # From the recorded trace: the call K must request after the first
        # k answers (98), and transcripts it must refuse (99): an answer
        # other than 0 or 1, a record whose key, signature or message differs
        # in its last byte, one byte missing and one byte left over.
        if items and os.environ.get('KREPLAY_TRANSCRIPTS')!='0':
            for k in sorted({0,len(items)-1}):
                cases.append(test(f'request_{i}_{k}',f'trust_replay_request(data: {blob(data)},answers: {blob("01"+"".join(items[:k]))},want: {blob(items[k][2:])})'))
            def flip(k,at):
                rec=bytearray.fromhex(items[k])
                rec[at]^=1 if at else 3
                return "01"+"".join(items[:k])+rec.hex()+"".join(items[k+1:])
            whole="01"+"".join(items)
            last=len(items)-1
            bad=[flip(0,0),flip(last,32),flip(0,96),flip(last,len(items[last])//2-1),whole[:-2],whole+"00"]
            for n,ans in enumerate(bad):
                cases.append(test(f'refuse_{i}_{n}',f'trust_replay_refused(data: {blob(data)},answers: {blob(ans)})'))
        # Malformed requests a Rust caller cannot build (cases bounds9 and
        # bounds10: no chain, so the epoch list ends the request): a huge,
        # a 2^32-too-many or a one-too-many epoch count, the last byte
        # missing, an invalid UTF-8 last byte.
        raw=bytes.fromhex(data)
        count=int.from_bytes(raw[40:48],'little')
        if label in ('bounds9','bounds10') and int.from_bytes(raw[88:96],'little')==0 and 0<count<=32:
            whole="01"+"".join(items)
            bad=[raw[:40]+(1<<40).to_bytes(8,'little')+raw[48:],raw[:40]+(count+(1<<32)).to_bytes(8,'little')+raw[48:],raw[:40]+(count+1).to_bytes(8,'little')+raw[48:],raw[:-1]]
            at=352+sum(int.from_bytes(raw[48+8*k:56+8*k],'little') for k in range(5))
            for _ in range(count):
                last=int.from_bytes(raw[at:at+4],'little')
                at+=4+last
            assert at==len(raw)
            if last:
                bad.append(raw[:-1]+b'\xff')
            for n,req in enumerate(bad):
                cases.append(test(f'abi_{i}_{n}',f'trust_replay_refused(data: {blob(req.hex())},answers: {blob(whole)})'))
        if len(expect)//2-136>16480:
            cases.append(test(f'fit_{i}',f'trust_replay_fit(data: {blob(data)},answers: {blob("01"+trace.replace(",",""))},expected: {blob(expect)})'))
        # A sample checked by K's own Ed25519 (no transcript), at most two
        # calls (three exceed the Pilot arm's step budget).
        if len(items)<=2 and i%5==0 and os.environ.get('KREPLAY_DIRECT')!='0':
            cases.append(test(f'direct_{i}',f'trust_replay(data: {blob(data)},answers: b"",expected: {blob(expect)})'))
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

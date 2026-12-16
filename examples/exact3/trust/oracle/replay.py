"""Encode harvested Rust inputs and complete answers in independent K tests."""
import os
import sys
from pathlib import Path

def blob(h):
    return 'b"' + ''.join(chr(b) if 32<=b<=126 and b not in (34,92) else f'\\x{b:02x}' for b in bytes.fromhex(h)) + '"'

def test(name, expr):
    return f'pub fn test_trust_{name}() -> bool:\n  facets no_gc, fuel\n  return {expr}\n'

def word(raw,k):
    return int.from_bytes(raw[k:k+8],'little')

def put(raw,k,v):
    return raw[:k]+v.to_bytes(8,'little')+raw[k+8:]

def packets(raw):
    """Requests no Rust caller builds: K's ABI refuses each one."""
    lens=[word(raw,48+8*k) for k in range(5)]
    at=[352]
    for n in lens:
        at.append(at[-1]+n)
    end=at[5]
    count=word(raw,40)
    if count!=(1<<64)-1:
        for _ in range(count):
            end+=4+int.from_bytes(raw[end:end+4],'little')
    mode=word(raw,280)
    out={'short':raw[:351],'mode':put(raw,280,4),'pinflag':put(raw,32,2),
         'domainlen':put(raw,48,len(raw)-352+1),'targetslen':put(raw,80,len(raw)-at[4]+1),
         'epochs':put(raw,40,1<<40)}
    if lens[0]:
        out['domainutf8']=raw[:352]+b'\xff'+raw[353:]
    if lens[1]:
        out['channelutf8']=raw[:at[1]]+b'\xff'+raw[at[1]+1:]
    if mode:
        out['trailing']=raw+b'\x00'
    if word(raw,88):
        out['chainlen']=put(raw,128,len(raw)-end+1)
    if mode==2:
        body=raw[at[2]:at[3]]
        # Each malformed body ends the request (no stamp, targets or epoch
        # list), so a reader that runs past it traps instead of refusing.
        def supplied(b):
            return put(put(put(put(raw,64,len(b)),72,0),80,0),40,(1<<64)-1)[:at[2]]+b
        # The body with every 32-byte key replaced by ASCII, so a UTF-8
        # check that reads past a label still passes.
        def ascii(b):
            out=bytearray(b); q=40
            for _ in range(2):
                n=int.from_bytes(b[q+1:q+5],'little'); q+=5
                for _ in range(n):
                    m=int.from_bytes(b[q:q+4],'little'); out[q+4+m:q+36+m]=b'A'*32; q+=36+m
            assert q==len(b)
            return bytes(out)
        keys=int.from_bytes(body[41:45],'little')
        role2=45
        for _ in range(keys):
            role2+=36+int.from_bytes(body[role2:role2+4],'little')
        assert int.from_bytes(body[45:49],'little')==64 and keys and body[49:50] and role2<len(body)
        out.update({'body49':supplied(body[:49]),'body10':supplied(body[:10]),'fresh0':supplied(put(body,16,0)),'fresh3':supplied(put(body,16,3)),
            'rolecut':supplied(body[:role2+4]),'keycut':supplied(body[:45+35]),
            'labellen':supplied(ascii(body)[:45]+(len(body)-45-36+1).to_bytes(4,'little')+ascii(body)[49:]),
            'labellast':supplied(body[:49+63]+b'\xff'+body[49+64:]),
            'labelutf8':supplied(body[:49]+b'\xff'+body[50:]),'bodytrailing':supplied(body+b'\x00'),
            # stage two with a root step, which verify_release cannot take
            'steps':put(raw,88,1),
            'bodyend':supplied(body[:10])})
    for tag,req in out.items():
        assert req!=raw, tag
    return out

bases=set()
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
        # Malformed packets, from the first accepted request of each mode
        # with and without a chain: each must be refused (99) with the reply
        # untouched. They carry no transcript (K's own Ed25519), because a
        # transcript left unread turns any answer into 99. Only the trailing
        # byte, read after the chain's signatures, keeps the recorded one.
        kind=(int.from_bytes(raw[280:288],'little'),int.from_bytes(raw[88:96],'little')>0)
        whole="01"+"".join(items)
        if int(expect[:16],16)==0 and kind not in bases and os.environ.get('KREPLAY_PACKETS')!='0':
            bases.add(kind)
            for tag,req in packets(raw).items():
                ans=whole if tag=='trailing' else ''
                cases.append(test(f'pkt_{i}_{tag}',f'trust_replay_refused(data: {blob(req.hex())},answers: {blob(ans)})'))
            cases.append(test(f'small_{i}',f'trust_replay_small(data: {blob(data)},answers: {blob(whole)})'))
            # Words K does not read in this mode: the check counts outside
            # stage two give the same reply when set.
            if kind[0]!=2:
                odd=raw[:256]+b''.join(((0xff<<56)|k).to_bytes(8,'little') for k in (5,6,7))+raw[280:]
                cases.append(test(f'counts_{i}',f'trust_replay(data: {blob(odd.hex())},answers: {blob(whole)},expected: {blob(expect)})'))
        # Without a clock neither the time nor the chain count is read.
        if int.from_bytes(raw[96:104],'little')==0:
            odd=raw[:88]+(1<<63).to_bytes(8,'little')+raw[96:104]+bytes([1])*8+raw[112:]
            cases.append(test(f'noclock_{i}',f'trust_replay(data: {blob(odd.hex())},answers: {blob(whole)},expected: {blob(expect)})'))
        # A transcript K has no use for is refused (one byte past the header)
        # once the request passes the clock, time floor and step count checks
        # (statuses 45, 46 and 48 are returned before the transcript is read).
        status=int.from_bytes(bytes.fromhex(expect[:16]),'little')
        if not items and status not in (45,46,48) and os.environ.get('KREPLAY_TRANSCRIPTS')!='0':
            cases.append(test(f'leftover_{i}',f'trust_replay_refused(data: {blob(data)},answers: b"\\x01\\x00")'))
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

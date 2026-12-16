"""Frame the authentic CLI calls. Preserve encounter order in the replays."""
import hashlib
import json
import re
from pathlib import Path
import struct
import deep


def literal(data):
    return 'b"'+''.join(chr(b) if 32<=b<127 and b not in (34,92) else '\\x%02x'%b for b in data)+'"'


def decode(raw,answers):
    at=reply=0
    while at<len(raw):
        header=struct.unpack_from('<8I',raw,at)
        size,_,_,_,rows,n,e,b=header
        end=at+32+size+20*rows+40*n+28*e+b
        assert end<=len(raw)
        op,length,m=struct.unpack_from('<3I',answers,reply)
        stop=reply+12+length+m
        assert stop<=len(answers)
        yield header,raw[at:end],op,answers[reply+12:stop-m],answers[stop-m:stop]
        reply=stop
        at=end
    assert at==len(raw) and reply==len(answers)


def emit_vectors(work,oracle,stream=None,*,split=False):
    observed=json.loads((work/'observed.json').read_text())
    output=[]
    plans=[(oracle/'round.in').read_text()]
    lexer=[]
    large=[]
    sizes={}
    with (work/'cases.bin').open('wb') as cases:
        for group,name,index,count,status in observed:
            root=work/group
            log=(root/f'{index}.log').read_text().splitlines()
            widgets=[line.split('\t')[1].encode() for line in log if line.startswith('widget\t')]
            frames=list(decode((root/f'calls{index}.bin').read_bytes(),(root/f'answers{index}.bin').read_bytes()))
            assert len(frames)==count
            hashes=[]
            for header,frame,op,body,ids in frames:
                size,_,_,_,rows,t,e,b=header
                cases.write(frame)
                h=hashlib.sha256(frame+struct.pack('<III',op,len(body),len(ids))+body+ids)
                hashes.append(h.hexdigest())
                caps=[5*rows+16,size+16,11*(4*rows+3 if e else t+16),max(140,7*e+14),size+8192]
                if stream is not None and stream(header,frame):
                    pass
                elif max(caps)>1048576:
                    large.append(deep.test(frame,literal,len(large)))
                else:
                    bucket=max(12,max(caps).bit_length()) if split else 0
                    sizes[bucket]=list(map(max,sizes.get(bucket,[0]*5),caps))
                    lexer.append((bucket,frame))
                entry=widgets.pop(0) if op==6 else b''
                if body and op in (0,1,6,9,10,11):
                    plans.append(f'pub fn test_cli_plan_{len(plans)}() -> bool:\n\treturn cli_verify_plan(data: {literal(body)},entry: {literal(entry)})\n')
            assert not widgets
            # read_dir order in the flagship converter varies by filesystem.
            # Only the committed identity list is sorted. Every invocation and
            # its rows, including diagnostics, retain their order above.
            if name.startswith('llp1248_wave1_bit'): hashes.sort()
            output.append([group,name,status,count,hashlib.sha256(''.join(hashes).encode()).hexdigest()])
    (work/'round_test.lsrk').write_text('\n'.join(plans))
    (work/'observed.tsv').write_text(''.join('\t'.join(map(str,row))+'\n' for row in output))
    v=(oracle/'syntax/replay.lsrk').read_text().split('fn cs_replay(')[0]
    with (work/'tokens_test.lsrk').open('w') as f:
        f.write((work/'syntax.lsrk').read_text()+'\n')
        # A long view need not force every single-line case to allocate
        # its buffer sizes. Only capacities change. Inputs stay ordered.
        def verifier(bucket):
            return f'cs_verify_vector_{bucket}' if bucket else 'cs_verify_vector'
        for bucket,caps in sorted(sizes.items()):
            dims=iter(caps)
            body=re.sub(r'(FixedArray\[u(?:8|32), )\d+\]',lambda m:m[1]+str(next(dims))+']',v)
            assert not list(dims)
            f.write(body.replace('fn cs_verify_vector(',f'fn {verifier(bucket)}(')+'\n')
        for i,(bucket,frame) in enumerate(lexer):
            f.write(f'\npub fn test_cli_tokens_{i}() -> bool:\n  return {verifier(bucket)}({literal(frame)})\n')
    (work/'deep_test.lsrk').write_text((work/'syntax.lsrk').read_text()+'\n'+
                                      (oracle/'deep.in').read_text()+'\n'+'\n'.join(large))
    print(len(lexer),len(large),len(plans)-1,'token, large, plan')
    return large


if __name__=='__main__':
    emit_vectors(Path.cwd(),Path(__file__).parent)

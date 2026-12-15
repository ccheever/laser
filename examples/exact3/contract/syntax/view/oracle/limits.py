"""Reissue frozen requests with exactly enough space, then one less."""
from trace import frames, encode
from pathlib import Path

def boundaries():
    seen=set()
    for x in frames([]):
        op,pos,tokens,text,f,rows,keys,names,ctx,status,k,g,result,out,events=x
        state=(op,f[0],status)
        if out and state not in seen:
            seen.add(state)
            yield x,0,len(out)
        key=(op,f[0],events[2::4])
        if events and key not in seen:
            seen.add(key)
            yield x,2,len(events)
        if status>=400 or rows==result: continue
        # The child may read rows written before this call. Only shrink at
        # reservations, never below already published data on a resume.
        changed=max(i for i,(a,b) in enumerate(zip(rows,result)) if a!=b)+1
        word=None
        if op in (1,2,9,11,27): word=changed
        if op==6 and f[0]==0 and status==103: word=g[13]
        if op==6 and f[0]==2 and changed==f[13]+1: word=changed
        if op==12 and not f[0]: word=4
        if op in (14,28) and not f[0]: word=(changed+1)//2*2
        if op==22 and status==101: word=2*(g[8]+1)
        if op==25 and status==101 and changed>2*f[11]: word=changed
        if op==30 and g[11]>f[11]: word=g[11]
        key=(op,f[0],'rows')
        if word and key not in seen:
            seen.add(key)
            yield x,1,word

def emit_limits():
    with Path('tight.lsrk').open('w') as stream:
        for i,(item,field,limit) in enumerate(boundaries()):
            data=''.join('\\x%02x'%c for c in b''.join(map(encode,item)))
            caps=[512,320,64]
            caps[field]=limit
            print(f'pub fn test_cs_view_op{item[0]}_bound{i}() -> bool:',file=stream)
            print(f'  let data=b"{data}"',file=stream)
            for shrink in (0,1):
                caps[field]-=shrink
                status=['CS_TEXT_FULL','CS_TOKEN_FULL','CS_STACK_FULL'][field] if shrink else '0'
                call=f'cs_view_replay(data:, bytes: {caps[0]}, slots: {caps[1]}, marks: {caps[2]}, refused: {status})'
                print('  return '+call if shrink else '  if not '+call+': return false',file=stream)

if __name__=='__main__':
    emit_limits()

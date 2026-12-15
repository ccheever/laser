def lit(data):
    if isinstance(data,str):data=data.encode()
    return 'b"'+''.join(f'\\x{b:02x}' for b in data)+'"'

def fields(cp):
    domain,channel,version,root,seq,targets,floor,stamp,time=cp
    hashes=root+targets+(stamp or [])
    return (f'domain: {lit(domain)},channel: {lit(channel)},hashes: {lit(hashes)},'
            f'version: {version},seq: {seq},floor: {floor},time: {time}')

def check_case(row):
    kind,header,src,answer=row
    if kind=='role':
        keys,threshold,msg=header
        return (f'return xtc_trust_publish_threshold(keys: {lit(bytes.fromhex(keys))},rows: {lit(bytes.fromhex(src))},'
                f'msg: {lit(bytes.fromhex(msg))},threshold: {threshold})=={str(answer).lower()}')
    if kind=='origin':
        domain,channel,version,digest,auto,keys,threshold=header
        if isinstance(answer,str):
            reason,hashes,seq,floor,time=answer,[],0,0,0
        else:
            d,c,v,root,seq,targets,floor,stamp,time=answer
            assert (d,c,v,bytes(root).hex(),stamp is not None)==(domain,channel,version,digest,auto)
            reason,hashes='',root+targets+(stamp or [])
        return (f'return xtc_test_origin(s: {lit(bytes.fromhex(src))},domain: {lit(domain)},channel: {lit(channel)},'
                f'root: {lit(bytes.fromhex(digest))},keys: {lit(bytes.fromhex(keys))},version: {version},'
                f'automated: {str(auto).lower()},threshold: {threshold},reason: {lit(reason)},'
                f'hashes: {lit(hashes)},seq: {seq},floor: {floor},time: {time})')
    if kind=='format':
        assert len(answer.encode())<640
        return f'return xtc_cp_test_format(header: {lit(header)},{fields(src)},expected: {lit(answer)})'
    assert kind=='parse'
    pre=''
    if isinstance(src,list):
        b,n=src
        pre=f'var big: FixedArray[u8, {n}]=fixed_new()\n\tfor i in 0..<{n}:\n\t\tbig[i]={b}\n\t'
        raw='big.as_slice()'
    else:
        raw=lit(bytes.fromhex(src))
    if isinstance(answer,str):
        error=answer
        assert 0<len(error.encode())<96
        length,cp,sigs=0,['','',0,[],0,[],0,None,0],[]
    else:
        error=''
        length,cp,sigs=answer
    packed=b''.join(k.encode()+bytes(s) for k,s in sigs)
    return (pre+f'return xtc_cp_test_parse(s: {raw},header: {lit(header)},reason: {lit(error)},'
            f'signatures: {lit(packed)},length: {length},{fields(cp)})')

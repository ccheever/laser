def lit(data):
    if isinstance(data,str):data=data.encode()
    return 'b"'+''.join(f'\\x{b:02x}' for b in data or [])+'"'

def val(v):
    if isinstance(v,(bool,int)):return str(v).lower()
    return lit(v)

def call(fn,names,values):
    assert len(names.split())==len(values)
    return "return "+fn+'('+','.join(name+': '+val(v) for name,v in zip(names.split(),values))+')'

def check_case(row):
    if row[0]=='load':
        event,(path,limit,code),op=row[1:]
        return call('xtc_test_state_load','event path limit code op',[event,path,limit,code,op])
    if row[0] in ("encode","decode"):return state(row)
    if row[0]=='exchange':
        trace,armed,tag,ticket=row[1]
        return call('xtc_test_exchange','events armed refusal error',[bytes(x for event in trace for x in event),armed,tag,ticket])
    key,*args=row
    if key=='age':
        a,b,warn=args.pop() or [22,23,2]
        return call('xtc_client_test_age','now signed current prior core a b tag',args+[a,b,int(warn)])
    if key=='text':
        return call('xtc_client_test_text','status previous tool age ahead warn expected',args)
    if key=='head':
        err=args.pop()
        assert not err or err==['toolchain.trust-head-mismatch','origin head.json disagrees with signed trust targets metadata',None]
        return call('xtc_trust_bridge_head','head seq commit revision target platform record manifest pin core',args)+'=='+val(not err)
    if key=='receipt':
        old,saved,date,seq,signed,head,tag=args
        return call('xtc_update_receipt','old saved dated date seq signed head',[old,saved,date is not None,date or 0,seq,signed,head])+'=='+str(tag)
    assert key=='cache'
    flags,lens,ids,(same,log)=args
    buf=b''.join(n.to_bytes(2,'big') for n in log)
    return call('xtc_client_test_cache','flags lens d i p j same log',[flags,lens,*ids,same,buf])

def state(row):
    kind,*args,err=row
    if err:assert err[0]=='toolchain.trust-state-invalid' and err[2] is None
    if kind=='decode':
        raw,fields=args
        assert len(raw)<=4096
        tag=0
        if err:
            prefix='repair .exact/trust-state.json: '
            tag=['malformed trust state JSON','invalid timestamp_sha256 hex','invalid timestamp_floor_keys','invalid targets_sha256 hex'].index(err[1][len(prefix):])+1
    else:
        fields,raw=args
        if err:assert err[1]=='root envelope must be UTF-8'
    domain,channel,root,counts,stamp,targets,history=fields or ['', '', [], [0]*4, [], [], None]
    keys=bytearray()
    ends=bytearray()
    for k in history or []:
        keys.extend(k.encode())
        ends.extend(len(keys).to_bytes(4,'little'))
    nums=b''.join(x.to_bytes(8,'little') for x in counts)
    vals=[domain,channel,root,nums,stamp,targets,history is not None,keys]
    names='domain channel root num stamp targets history keys'
    guard=''
    if err:
        guard='if not '+call('xtc_test_state_reason','tag expected',[tag if kind=='decode' else 5,err[1]])[7:]+': return false\n\t'
    if kind=='decode':
        return guard+call('xtc_test_decode','s tag '+names,[raw,tag]+vals)
    return guard+call('xtc_test_encode',names+' ends expected',vals+[ends,raw])

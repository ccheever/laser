def lit(data):
    if isinstance(data,str):data=data.encode()
    return 'b"'+''.join(f'\\x{b:02x}' for b in data or [])+'"'

def val(v):
    if isinstance(v,(bool,int)):return str(v).lower()
    return lit(v)

def call(fn,names,values):
    assert len(names.split())==len(values)
    return fn+'('+','.join(name+': '+val(v) for name,v in zip(names.split(),values))+')'

def check_case(row):
    kind,*args=row
    if kind=='legs':
        passed,status,counts,commands,data,ranges,expected=args
        assert len(counts)==6 and len(ranges)<=68
        counters=b''.join(n.to_bytes(8,'little') for n in counts)
        spans=b''.join(n.to_bytes(4,'little') for n in ranges)
        return 'return '+call('xtc_test_legs','passed status counters commands data bounds ok expected',
                              [passed,status,counters,commands,data,spans,expected is not None,expected])
    def check(fn,words,inputs,result):
        return 'return '+call('xtc_'+fn,words,inputs)+'=='+val(result)
    if kind=='ack_limit':
        return check('test_publish_ack_limit','n line hash',args[:-1],args[-1])
    if kind=='ack':
        return check('backup_ack','data hash truncated',args[:-1],args[-1])
    if kind=='backed':
        event,raw,encoded,data,sigs,seen,tag,error=args
        assert len(encoded)==72 and all(len(s)==128 for s in sigs)
        if error:assert error[0]=={2:'toolchain.backup-pending',3:'toolchain.ledger-behind'}[tag] and error[2] is None
        return 'return '+call('xtc_test_publish_backed','event raw encoded data sigs seen tag',
            [event,raw,encoded,data,''.join(sigs),seen+1 if seen is not None else 0,tag])
    if kind=='stage':
        action,size,cut,trace,written,visible,tag,error=args
        buf=b''.join(bytes((op,event))+value.to_bytes(8,'little') for op,event,value in trace)
        assert bool(error)==(tag in (1,2,3,7))
        return 'return '+call('xtc_test_publish_stage','action size events written visible outcome',
             [action,size,buf,written,visible,tag])
    if kind=='receipt':
        (a,d,h),raw,encoded,data,current,tag,error=args
        (b,e,k),buf=current if current else (([],[],[]),[])
        wire=lambda values:b''.join(n.to_bytes(8,'little') for n in values)
        assert len(encoded)==225
        if error:assert error[0]=={2:'toolchain.backup-pending',3:'toolchain.ledger-behind'}[tag] and error[2] is None
        return 'return '+call('xtc_test_publish_receipt','a d h raw encoded data b e k buf tag',
            [wire(a),d,h,raw,encoded,data,wire(b),e,k,buf,tag])
    if kind=='sequence':
        n,want,error=args
        if error:assert error==['toolchain.sequence-exhausted','the signing sequence is exhausted; use a new stream',None]
        return check('ledger_next','sequence',[n],want or 0)
    if kind=='line':return check('ledger_line','bytes',args[:-1],args[-1])
    if kind=='accept':return check('ledger_accept','rows sequence prior target',args[:-1],args[-1])
    if kind=='clock':return check('publish_clock','now signed_at',args[:-1],args[-1])
    if kind=='hex':return check('qualify_hex','value size',args[:-1],args[-1])
    if kind=='age':
        text,want,error=args
        if error:assert error==['toolchain.usage','invalid age',None]
        return check('publish_age','raw',[text],want or 0)
    if kind=='command':
        cmd,status,art,code,digest,want=args
        return check('qualify_command','command status artifacts has_exit zero has_digest digest',
            [cmd,status,art,code is not None,code==0,digest is not None,digest or ''],want)
    fn='xtc_test_publish_'+kind
    if kind=='action':
        words,tag=args
        buf=bytearray()
        ends=bytearray()
        for w in words:
            buf.extend(w.encode())
            ends.extend(len(buf).to_bytes(4,'little'))
        return 'return '+call(fn,'args data expected',[buf,ends,tag])
    if kind=='floor':
        (d,c,a,h),(e,k,b,i),tag,error=args
        if error:assert error[0]==('toolchain.immutable-conflict' if tag in (3,5,7) else 'toolchain.trust-refused') and error[2] is None
        v=b''.join(n.to_bytes(8,'little') for n in a+b)
        return 'return '+call(fn,'d c e k v h i expected',[d,c,e,k,v,h,i,tag])
    if kind=='freshness':
        if args[-1]:assert args[-1][0]=='toolchain.usage' and args[-1][-1] is None
        args=args[:-1]
    return 'return '+call(fn,{'name':'id expected','freshness':'raw expected seconds','backup':'d c expected',
        'main':'unix success code expected'}[kind],args)

def lit(data):
    if isinstance(data,str):data=data.encode()
    return 'b"'+''.join(f'\\x{b:02x}' for b in data)+'"'

def check_case(row):
    k,*args=row
    yes=str(args[-1]).lower()
    if k=='gunzip':
        data,bound,reason,raw=args
        tag=['','unexpected end of file','invalid gzip header','gzip header field too long',
             'corrupt gzip stream does not have a matching checksum','incomplete deflate stream',
             'corrupt deflate stream','expected a complete bounded tar archive'].index(reason)
        assert len(raw)<=2048
        return f'return xtc_test_gunzip(bytes: {lit(data)},bound: {bound},expect: {tag},raw: {lit(raw)})'
    if k=='retain':
        integer,n,rows,result=args
        text=str(n) if n!=-(1<<63) else '(-9223372036854775807-1)'
        return f'return xtc_archive_retention(integer: {str(integer).lower()},keep: {text},rows: {rows})=={result}'
    if k=='live':
        hashes,name,tag=args
        return f'return xtc_archive_live(hashes: {lit(hashes)},name: {lit(name)})=={tag}'
    if k=='parts':
        u,ids=args
        return f'return xtc_test_parts(usage: {u},expected: {lit(ids)})'
    if k=='directory':
        name,state,ops,seen=args
        return f'return xtc_test_directory(name: {lit(name)},state: {state},ops: {lit(ops)},seen: {yes})'
    if k=='entry':
        c,t,value=args
        return f'return xtc_test_entry(c: {c},target: {lit(t)},expected: {lit(value)})'
    if k=='wire':
        import struct
        v,c,commit,target,files,parts,expected=args
        def loan(rows):
            data=bytearray()
            meta=bytearray()
            for k,h,size,mode in rows:
                data.extend(k.encode())
                mid=len(data)
                data.extend(h.encode())
                meta.extend(struct.pack('<4Q',mid,len(data),size,int(mode)))
            return lit(data),lit(meta)
        keys,items=loan(files)
        pins,slots=loan(parts)
        return (f'return xtc_test_wire(version: {v},component: {c},commit: {lit(commit)},target: {lit(target)},'
                f'keys: {keys},items: {items},pins: {pins},slots: {slots},expected: {lit(expected)})')
    if k in ('tar','tar_error'):
        if k=='tar_error':
            return f'return xtc_test_tar(name: {lit(args[0])},data: b"",exec: false,refused: true,expected: {lit(args[1])})'
        name,data,executable,record=args
        return (f'return xtc_test_tar(name: {lit(name)},data: {lit(bytes.fromhex(data))},'
                f'exec: {str(executable).lower()},refused: false,expected: {lit(bytes.fromhex(record))})')
    if k=='extract':
        import struct
        trace,result=args
        data=bytearray()
        for name,raw,pin,reply,job,reason in trace:
            values=[name.encode(),bytes.fromhex(raw),pin.encode(),bytes.fromhex(reason)]
            data.extend(struct.pack('<15Q4H',*reply,*job,*map(len,values)))
            for part in values:data.extend(part)
        return f'return xtc_test_unpack(steps: {len(trace)},wire: {lit(data)})'
    if k=='pin':
        fields,valid,text=args
        strings=[s.encode() for key,value in fields for s in [key,value or '']]
        return (f'return xtc_test_pin(data: {lit(b"".join(strings))},lengths: {lit(list(map(len,strings)))},'
                f'strings: {lit([int(v is not None) for k,v in fields])},valid: {str(valid).lower()},expected: {lit(text)})')
    if k=='boot':
        words,host,win,op,flags,i,j,reason=args
        parts=[bytes.fromhex(s) for s in words]
        return (f'return xtc_test_boot(words: {lit(b"".join(parts))},lengths: {lit(list(map(len,parts)))},'
                f'supported: {str(host).lower()},windows: {str(win).lower()},op: {op},flags: {flags},first: {i},last: {j},'
                f'expected: {lit(reason)})')
    if k=='transaction':
        u,count,trace,result,effects=args
        data=bytearray()
        for name,a,b,reply,op,i,flags,tag,reason in trace:
            values=[name.encode(),bytes.fromhex(a),bytes.fromhex(b),bytes.fromhex(reason)]
            data.extend([*reply,op,i,flags,tag,*map(len,values)])
            for v in values:data.extend(v)
        return f'return xtc_test_parts_trace(usage: {u},count: {count},steps: {len(trace)},data: {lit(data)})'
    if k=='manifest':
        v,c,t,host,commit,names,parts,error=args
        lengths=b''.join(len(name.encode()).to_bytes(2,'little') for name in names)
        fields=[s for part in parts for s in part[:2]]
        sizes=b''.join(x[2].to_bytes(8,'little') for x in parts)
        code,reason,fix=error or (None,'','')
        status={None:0,'toolchain.manifest-mismatch':1,'toolchain.unsafe-path':2}[code]
        return (f'return xtc_test_manifest(version: {v},c: {c},target: {lit(t)},host: {lit(host or "")},'
                f'check_host: {str(host is not None).lower()},commit: {lit(commit)},names: {lit("".join(names))},'
                f'lengths: {lit(lengths)},pins: {lit("".join(fields))},fields: {lit([len(s.encode()) for s in fields])},'
                f'sizes: {lit(sizes)},status: {status},reason: {lit(reason)},fix: {lit(fix or "")})')
    if k=='windows':
        names,reason=args
        lengths=b''.join(len(name.encode()).to_bytes(2,'little') for name in names)
        return (f'return xtc_test_windows(names: {lit("".join(names))},lengths: {lit(lengths)},'
                f'expected: {lit(reason or "")},refused: {str(reason is not None).lower()})')
    if k=='path':
        return f'return xtc_archive_safe(name: {lit(args[0])})=={yes}'
    if k=='hex':
        return f'return xtc_archive_hex(s: {lit(args[0])},n: {args[1]})=={yes}'
    if k=='mode':
        leaf,target,mode,expected=args
        return f'return xtc_archive_executable(path: {lit(bytes.fromhex(leaf))},target: {lit(target)},mode: {mode},unix: true)=={yes}'
    if k=='digest':
        raw,digest=args
        return f'return xtc_test_archive_digest(data: {lit(bytes.fromhex(raw))},expected: {lit(digest)})'
    assert k=='limit'
    raw,limit,zipped,reason=args
    return (f'return xtc_test_archive_limit(raw: {lit(bytes.fromhex(raw))},limit: {limit},'
            f'zipped: {lit(bytes.fromhex(zipped))},expected: {lit(reason)})')

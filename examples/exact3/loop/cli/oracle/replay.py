import json,struct
from pathlib import Path

def lit(raw):
    if isinstance(raw,str): raw=raw.encode()
    return 'b"'+''.join('\\x%02x'%b for b in raw)+'"'

def pack(words):
    return lit(b''.join(struct.pack('<Q',v) for v in words))

def checks(name,body):
    return '\npub fn test_lo_cli_'+name+'() -> bool:\n\tfacets no_gc, fuel\n\t'+'\n\t'.join(body+['return true'])+'\n'

def parser():
    cases,quotes=json.loads(Path('oracle/args.json').read_text())
    result=[]
    for i,(args,out,failure) in enumerate(cases):
        raw=''.join(s+'\0' for s in args)
        body=[f'let input={lit(raw)}','var s: FixedArray[u64, 80]=fixed_new()',
              'var r: FixedArray[u64, 6]=fixed_new()', 'var dst: FixedArray[u8, 1536]=fixed_new()']
        replies=[]
        for j,a in enumerate(args):
            if a=='--message-file': replies.append((3,0))
            if a=='--tier' and args[0]=='hourly':
                if args[j+1]=='weekly': replies.append((20,-1))
                else: replies.append((20,['hourly','daily','all'].index(args[j+1])))
        for j,(op,value) in enumerate(replies+[(0,0)]):
            body.append(f'if lo_cli_step(action: {int(j>0)}, operation: 1, input:, edit state: s.as_mut_slice(), edit bytes: dst.as_mut_slice(), reply: r.as_slice())!={op}: return false')
            if op:
                body.extend(['r[0]=s[1]','r[3]=s[2]','r[4]=s[3]'])
                body.append('r[2]=1' if value<0 else f'r[1]={value}')
        if 'Err' in out:
            error=out['Err']
            body.append('if s[11]!=1: return false')
            if 'weekly' not in args:
                body.append(f'if lo_cli_reason(code: as_u32(s[15]), input:, op: s[19], arg: s[40], edit dst: dst.as_mut_slice())!={len(error.encode())}: return false')
                body.append(f'if not dst.as_slice().eq_at(0,{lit(error)}): return false')
            cmd=args[0] if args else ''
            body.extend([f'if lo_cli_failure(command: {lit(cmd)}, reason: {lit(error)}, edit dst: dst.as_mut_slice())!={len(failure.encode())}: return false',
                         f'if not dst.as_slice().eq_at(0,{lit(failure)}): return false'])
        else:
            v=out['Ok']
            op=v[0]
            body.append(f'if s[11]!=0 or s[17]!={op}: return false')
            items=[]
            if op<=6:
                _,root,cache,deny,base,rng,remeasure,branch,owner,override,msg,budget,build,flag,prune,tier,items=v
                vs=[root if root!='/cwd' else None, cache[5:] if cache.startswith('/cwd/') else cache if cache!='cache' or '--cache' in args else None,
                    deny[5:] if deny and deny.startswith('/cwd/') else deny,base if base!='main' else None,rng,remeasure,branch,owner,override,
                    msg if msg is None or not msg.startswith('file:') else None, msg[5:] if msg and msg.startswith('file:') else None]
                for ix,x in enumerate(vs,23):
                    if x is None: body.append(f'if s[{ix}]!=LO_CLI_EMPTY: return false')
                    else: body.append(f'if not lo_cli_is(text: input, span: s[{ix}], word: {lit(x)}): return false')
                body.append(f'if s[20]!={budget} or s[21]!={build} or s[22]!={int(flag)} or s[34]!={prune} or s[35]!={tier}: return false')
            if op==7:
                body.append(f'if s[38]!={int(v[1]!=None)} or s[37]!={v[1] or 0}: return false')
            if op in (8,10,11): items=v[1]
            if op==8: body.append(f'if s[22]!={int(v[2])}: return false')
            body.append(f'if s[39]!={len(items)}: return false')
            for ix,x in enumerate(items,42):
                body.append(f'if not lo_cli_is(text: input, span: s[{ix}], word: {lit(x)}): return false')
        result.append(checks('args_'+str(i),body))
    body=['var dst: FixedArray[u8, 128]=fixed_new()']
    for raw,q in quotes:
        body.append(f'if lo_cli_quote(name: {lit(raw)}, edit dst: dst.as_mut_slice())!={len((q or "").encode())}: return false')
        if q: body.append(f'if not dst.as_slice().eq_at(0,{lit(q)}): return false')
    result.append(checks('quotes',body))
    return ''.join(result)

def samples(file):
    docs,drifts,times=json.loads(Path('oracle/measurements.json').read_text())
    result=[]
    if file in ('all','document','edit','bytes'):
        for i,(raw,path,id,values,expected) in enumerate(docs):
            body=['var events: FixedArray[u32, 512]=fixed_new()', 'var text: FixedArray[u8, 512]=fixed_new()',
                'var dst: FixedArray[u8, 512]=fixed_new()', 'var v: FixedArray[u64, 7]=fixed_new()']
            body.extend(f'v[{j}]={v}' for j,v in enumerate(values))
            body.append(f'let n=lo_cli_document(raw: {lit(raw)}, file: {lit(path)}, id: {lit(id)}, values: v.as_slice(), edit events: events.as_mut_slice(), edit text: text.as_mut_slice(), edit dst: dst.as_mut_slice())')
            if expected is None: body.append('if n!=LO_CLI_EMPTY: return false')
            else: body.append(f'if n!={len(expected.encode())} or not dst.as_slice().eq_at(0,{lit(expected)}): return false')
            result.append(checks('doc_'+str(i),body))
    if file in ('all','reading','bytes'):
        for i,(raw,ok,timed,one,limit,expected,passed) in enumerate(drifts):
            body=['var files: FixedArray[u64, 8]=fixed_new()','var dst: FixedArray[u8, 160]=fixed_new()',
                f'let n=lo_cli_drift(log: {lit(raw)}, success: {str(ok).lower()}, timeout: {str(timed).lower()}, one: {str(one).lower()}, ceiling: {limit}, edit files: files.as_mut_slice(), edit dst: dst.as_mut_slice())',
                f'if n!={(int(passed)<<32)+len(expected.encode())} or not dst.as_slice().eq_at(0,{lit(expected)}): return false']
            result.append(checks('drift_'+str(i),body))
    if file in ('all','landing'):
        body=[]
        for a,b,truncate,nearest in times:
            body.append(f'if lo_cli_millis(a: {a}, b: {b}, nearest: false)!={truncate}: return false')
            body.append(f'if lo_cli_millis(a: {a}, b: {b}, nearest: true)!={nearest}: return false')
        result.append(checks('millis',body))
    return ''.join(result)

def traces():
    units,cases=json.loads(Path('oracle/traces.json').read_text())
    result=[]
    for index,(ids,check,fail,actions,error) in enumerate(cases):
        data=bytearray(8*(3+len(ids)+5*len(units)))
        def span(s):
            if s is None: return (1<<64)-1
            raw=s.encode()
            start=len(data)
            data.extend(raw)
            return start<<32|len(raw)
        words=[int(check),len(ids),len(units)]+[span(s) for s in ids]
        for name,prepare,cmd,file,gate in units:
            words.extend([span(name),span(prepare),span(cmd),span(file),int(gate)])
        for i,w in enumerate(words): struct.pack_into('<Q',data,i*8,w)
        sequence=[]
        for tag,*args in actions:
            row=ms=budget=0
            if tag==22: row,ms=args
            elif tag==25: row=ord(args[0])
            elif tag in (23,24):
                row=next(i for i,u in enumerate(units) if u[0]==args[0])
                _,ms,budget=args[1:]
            sequence.extend([tag,row,ms,budget])
        body=[f'let input={lit(data)}',f'let trace={pack(sequence)}',
            'var s: FixedArray[u64, 64]=fixed_new()','var dst: FixedArray[u8, 256]=fixed_new()',
            'var r: FixedArray[u64, 6]=fixed_new()',
            'var op=lo_cli_step(action: 0, operation: 2, input:, edit state: s.as_mut_slice(), edit bytes: dst.as_mut_slice(), reply: r.as_slice())',
            f'for i in 0..<{len(actions)}:',
            '\tlet tag=trace.read_u64_le(i*32)',
            '\tlet row=trace.read_u64_le(i*32+8)',
            '\tlet ms=trace.read_u64_le(i*32+16)',
            '\tif op==0 or s[11]!=4 or s[4]!=tag or s[1]!=as_u64(i+1) or s[13]!=s[1]: return false',
            '\tif tag==20 and s[5]!=30: return false',
            '\tif tag==22 and (s[19]!=row or s[5]!=1200): return false',
            '\tif tag==23 or tag==24:',
            '\t\tif s[30]!=row or s[26]!=ms or s[27]!=trace.read_u64_le(i*32+24): return false',
            '\t\tif s[21]!=0 or s[22]!=50 or s[23]!=51 or s[24]!=75 or s[25]!=100: return false',
            '\tif tag==24 and op!=3: return false',
            '\tif tag==25 and (op!=4 or as_u64(input[as_u32(s[7])])!=row): return false',
            '\tif tag<24 and op!=20: return false',
            '\tr[0]=s[1]','\tr[1]=ms','\tr[4]=s[3]',f'\tr[5]={0 if fail else 1}',
            '\top=lo_cli_step(action: 1, operation: 2, input:, edit state: s.as_mut_slice(), edit bytes: dst.as_mut_slice(), reply: r.as_slice())',
            f'if op!=0 or s[11]!={int(bool(error))}: return false']
        if error:
            code=16 if not ids else 17 if 'no unit;' in error else 18
            body.extend([f'if s[15]!={code}: return false',
                'let id=input.tail(as_u32(s[34]>>32)).take(as_u32(s[34]))',
                f'if lo_cli_problem(code: {code}, id:, log: b"", edit dst: dst.as_mut_slice())!={len(error.encode())}: return false',
                f'if not dst.as_slice().eq_at(0,{lit(error)}): return false'])
        else:
            body.append(f'if s[12]!={sum(a[0]==25 for a in actions)} or s[28]!={sum(a[0]==22 and fail for a in actions)}: return false')
        result.append(checks('trace_'+str(index),body))
    return ''.join(result)

def pool(items):
    data=bytearray()
    spans=[]
    for item in items:
        if type(item)==int:
            spans.append(item)
            continue
        raw=item.encode()
        spans.append(len(data)<<32|len(raw))
        data.extend(raw)
    return lit(data),spans

def bits(value):
    return struct.unpack('<Q',struct.pack('<d',value))[0]

def previous():
    records,cmd,prep,ms,expected=json.loads(Path('oracle/historical.json').read_text())
    rows=[]
    for line in records.splitlines():
        row=json.loads(line)
        rows.extend([row['command'],row['build_prepare'],bits(row['seconds']),bits(row['build_seconds']),0])
    text,w=pool(rows+[cmd,prep])
    body=['var answer: FixedArray[u64, 1]=fixed_new()',f'var w: FixedArray[u64, {len(rows)}]=fixed_new()']
    body.extend(f'w[{i}]={v}' for i,v in enumerate(w[:-2]))
    for i,key in enumerate([w[-1],(1<<64)-1]):
        body.append(f'if not lo_cli_previous(text: {text}, rows: w.as_slice(), command: {w[-2]}, prep: {key}, tool: LO_CLI_EMPTY, measured: {ms}, edit answer: answer.as_mut_slice()) or answer[0]!={bits(expected[i])}: return false')
    return Path('oracle/historical.lsrk').read_text()+checks('historical',body)

def responses():
    result=[]
    for i,(name,m,s,measured,selected,error) in enumerate(json.loads(Path('oracle/responses.json').read_text())):
        body=['var dst: FixedArray[u8, 2048]=fixed_new()','var w: FixedArray[u64, 13]=fixed_new()']
        def expect(call,answer):
            body.append(f'if {call}!={len(answer.encode())} or not dst.as_slice().eq_at(0,{lit(answer)}): return false')
        for f,values,answer in [
            ('measurement',[name,name,'1','2','3','4',0,1,2,3,(1<<64)-1,(1<<64)-1,84],m),
            ('selection',[name,9,name,'cargo test',0,0,'z','true',1,0],s)]:
            text,w=pool(values)
            body.extend(f'w[{j}]={x}' for j,x in enumerate(w))
            expect(f'lo_cli_{f}(text: {text}, w: w.as_slice().take({len(w)}), edit dst: dst.as_mut_slice())',answer)
        for selection,option,rows,errors,answer in [('false',1,[m,m],[name,'other'],measured),('true',30000,[s],[],selected)]:
            text,w=pool(rows+errors)
            body.extend(f'w[{j}]={x}' for j,x in enumerate(w))
            expect(f'lo_cli_report(selection: {selection}, option: {option}, text: {text}, rows: w.as_slice().take({len(rows)}), errors: w.as_slice().tail({len(rows)}).take({len(errors)}), edit dst: dst.as_mut_slice())',answer)
        cmd='gate' if not name else 'defects' if name=='a' else 'hourly'
        expect(f'lo_cli_failure(command: {lit(cmd)}, reason: {lit(name)}, edit dst: dst.as_mut_slice())',error)
        result.append(checks('response_'+str(i),body))
    return ''.join(result)

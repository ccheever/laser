from pathlib import Path

def replay():
    body=["@export_abi","pub fn test_ses_origin_drain() -> bool:",
          "\tvar cell=SesOriginObserver(action: 0, slot: 0)",
          "\tif ses_origin_observe(edit door: cell)!=0: return false"]
    for i,row in enumerate(Path("oracle/observe.tsv").read_text().splitlines()):
        a,b,c,d,r=row.split()
        body.extend([f"\tcell=SesOriginObserver(action: 5, slot: {i+1})",
              f"\tif ses_origin_observe(edit door: cell)!={i+1}: return false",
              f"\tif ses_origin_drained(outstanding: {a}, unsaved: {b}, unstored: {c}, failed: {d})!={str(r=='1').lower()}: return false",
              "\tif ses_origin_observe(edit door: cell)!=0: return false"])
    return "\n".join(body)+"\n\treturn true\n"+portable()+sentences()

def literal(s):
    return 'b"'+''.join(chr(c) if 32<=c<=126 and c not in (34,92) else f'\\x{c:02x}' for c in s.encode())+'"'

def test(name,lines):
    return '@export_abi\npub fn test_ses_origin_'+name+'() -> bool:\n'+''.join('\t'+line+'\n' for line in lines)+'\treturn true\n'

def sentences():
    import json
    cases=Path('oracle/sentences.tsv').read_text().splitlines()
    body=['var dst: FixedArray[u8,512]=fixed_new()']
    for line in cases:
        args,expected=line.split('\t')
        a,b,c,d=args.split(',')
        text='\n'.join(json.loads(expected))
        n=len(text.encode())
        call=f'ses_origin_sentence(unsaved: {a}, refused: {b}, unconfirmed: {c}, wait: {d}, edit dst: dst.as_mut_slice()'
        body.append(f'if {call}.take_mut({n}))!={n}: return false')
        if n:
            body.append(f'if not dst.as_slice().eq_at(0,{literal(text)}): return false')
            body.append(f'if {call}.take_mut({n-1}))!= -1: return false')
    for size in (0,1,22,68,69,70,71):
        body.append(f'if ses_origin_sentence(unsaved: 2, refused: 0, unconfirmed: 0, wait: 200, edit dst: dst.as_mut_slice().take_mut({size}))!= -1: return false')
    for a,b,c in [(1,2,0),(1,1,1)]:
        body.append(f'if ses_origin_sentence(unsaved: {a}, refused: {b}, unconfirmed: {c}, wait: 0, edit dst: dst.as_mut_slice())!= -2: return false')
    return Path('oracle/sentences.lsrk').read_text()+'\n'+test('sentences',body)

def portable():
    import json
    tests=Path('oracle/private.lsrk').read_text()+'\n'
    for i,row in enumerate(Path('oracle/guards.tsv').read_text().splitlines()):
        sources,registered,text=row.split('\t')
        body=[f'let opened=ses_origin_observed(sources: {sources}, registered: {registered}, token: 1)', 'let result=opened.action']
        if text!='-':
            body += ['var dst: FixedArray[u8,64]=fixed_new()', 'if result==3: return false',
                f'if ses_origin_message(tag: 21+result, name: b"", path: b"", id: b"", detail: b"", file: b"", generated: b"", edit dst: dst.as_mut_slice())!={len(text)}: return false',
                f'if not dst.as_slice().eq_at(0,{literal(text)}): return false']
        else: body+=['if result!=3: return false']
        tests+=test('guard'+str(i),body)
    cases=['var dst: FixedArray[u8,128]=fixed_new()']
    for code,label in enumerate(Path('oracle/labels.txt').read_text().splitlines(),16):
        msg=label+' at line 1 column 0'
        cases+=[f'if ses_origin_error(s: b"", code: {code}, cursor: 0, edit dst: dst.as_mut_slice())!={len(msg)}: return false',
                f'if not dst.as_slice().eq_at(0,{literal(msg)}): return false']
    tests+=test('error_labels',cases)
    for i,line in enumerate(Path('oracle/vectors.tsv').read_text().split('\n')):
        if not line: continue
        tag,*fields=line.split('\t')
        args=['var dst: FixedArray[u8,512]=fixed_new()']
        if tag=='host':
            text,value=fields
            obj=json.loads(text)
            key,entry=next(iter(obj.items()))
            args=[]
            def kind(v):
                if v is None: return 2
                return {str:1,dict:3,list:4}.get(type(v),5)
            args.append(f'var row=ses_origin_record(variants: {len(obj)}, key: {literal(key)}, kind: {kind(entry)})')
            if isinstance(entry,dict):
                for k,v in entry.items():
                    width=len(v) if isinstance(v,(dict,list)) else 0
                    call=f'ses_origin_field(edit row:, key: {literal(k)}, kind: {kind(v)}, width: {width})'
                    if k=='range' and (isinstance(v,dict) or isinstance(v,list) and len(v)==2):
                        args.append(f'if not {call}: return false')
                        for j,(key_,child) in enumerate(v.items() if isinstance(v,dict) else [("",item) for item in v]):
                            args.append(f'if not ses_origin_range(edit row:, key: {literal(key_)}, index: {j}, kind: {kind(child)}): return false')
                    else: args.append(f'if {call}: return false')
            args+=[f'let inner=ses_origin_host(row)',
                   f'if ses_origin_admit(fixed: true, op: 39, inner:)!={value}: return false']
        elif tag=='admit':
            op,inner,value=fields
            args=[f'if ses_origin_admit(fixed: true, op: {op}, inner: {inner})!={value}: return false',
                  f'if not ses_origin_admit(fixed: false, op: {op}, inner: {inner}): return false']
        elif tag=='json':
            ok,s,value=fields
            s=json.loads(s)
            value=json.loads(value)
            args+=['var cursor: FixedArray[u32,1]=fixed_new()',f'let n=ses_origin_manifest(s: {literal(s)}, edit cursor: cursor.as_mut_slice(), edit dst: dst.as_mut_slice())']
            if ok=='true':
                args+=[f'if n!={len(value.encode())} or not dst.as_slice().eq_at(0,{literal(value)}): return false']
            else: args+=['if n>= -2: return false']
        elif tag=='path':
            s,value,parent=fields
            args+=[f'if ses_origin_path(path: {literal(s)}, edit dst: dst.as_mut_slice())!={len(value.encode())}: return false',
                   f'if not dst.as_slice().eq_at(0,{literal(value)}): return false',
                   f'if ses_origin_parent({literal(value)})!={parent}: return false']
        else:
            code,generated,detail,text=fields if tag=='message' else ('24','false','',fields[0])
            name='kept' if code=='8' else 'notes'
            extra='/app/.shells/app.json' if generated=='true' else ''
            call=f'ses_origin_message(tag: {code}, name: {literal(name)}, path: b"/path/\\xcf\\x80", id: b"dev.exact.notes", detail: {literal(detail)}, file: b"/app/app.json", generated: {literal(extra)}, edit dst: dst.as_mut_slice()'
            n=len(text.encode())
            args+=[f'if {call}.take_mut({n-1}))!={n}: return false',f'if {call}.take_mut({n}))!={n}: return false',f'if not dst.as_slice().eq_at(0,{literal(text)}): return false']
        tests+=test(tag+str(i),args)
    return tests

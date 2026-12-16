import json
from pathlib import Path

def lit(value):
    if isinstance(value,str): value=value.encode()
    return 'b"' + ''.join('\\x%02x'%b for b in value) + '"'

def test(name, statements):
    body=''.join('\t'+s+'\n' for s in ['facets fuel',*statements,'return true'])
    return f'\npub fn test_lo_receipts_{name}() -> bool:\n'+body

def check(expr):
    return 'if not ('+expr+'): return false'

def expect(text,word,expected):
    return check(f'lo_receipts_eq(text: {text}, a: {word}, b: {lit(expected)})')

def words(strings):
    data=bytearray()
    spans=[]
    for s in strings:
        value=s.encode()
        spans.append((len(data)<<32)|len(value))
        data.extend(value)
    return lit(data),spans

def array(name,values):
    return [f'var {name}: FixedArray[u64,{max(1,len(values))}]=fixed_new()',
            *[f'{name}[{i}]={v}' for i,v in enumerate(values)]]

def grammar():
    for i,line in enumerate(Path('oracle/grammar.tsv').read_text().splitlines()):
        tag,value,*rest=line.split('\t')
        s=lit(bytes.fromhex(value))
        if tag=='p':
            yield test(f'path_{i}', [check(f'lo_receipts_partial({s})=={rest[0]}')])
        elif tag=='c':
            body=['var names: FixedArray[u64,16]=fixed_new()',f'let cmd={s}',
                  check(f'lo_receipts_cargo(command: cmd, edit names: names.as_mut_slice())=={len(rest)}')]
            for j,name in enumerate(rest):
                body.append(expect('cmd',f'names[{j}]',bytes.fromhex(name)))
            yield test(f'cargo_{i}',body)
        else:
            log,result,*rows=rest
            body=[f'let diff={s}',f'let log={lit(bytes.fromhex(log))}',
                  'var w: FixedArray[u64,32]=fixed_new()',
                  'let code=lo_receipts_history(diff:, log:, edit rows: w.as_mut_slice())']
            if result=='err':
                msg=bytes.fromhex(rows[0])
                body += [check('code>LO_RECEIPTS_BAD'),'var dst: FixedArray[u8,64]=fixed_new()',
                         check(f'lo_receipts_diagnostic(code: as_u32(code&0xffffffff), path: b"", edit dst: dst.as_mut_slice())=={len(msg)}'),
                         check(f'dst.as_slice().eq_at(0,{lit(msg)})')]
            else:
                body.append(check(f'code=={len(rows)}'))
                for j,row in enumerate(rows):
                    if row.startswith('-'):
                        path=bytes.fromhex(row[1:])
                        body += [expect('diff',f'w[{j*7}]',path),check(f'w[{j*7+5}]==LO_RECEIPTS_NONE')]
                    else:
                        *fields,rank=row[1:].split(',')
                        for k,field in enumerate(fields):
                            value=bytes.fromhex(field)
                            word=f'w[{7*j+k}]'
                            if value==b'absent': body.append(check(f'{word}==LO_RECEIPTS_NONE'))
                            else: body.append(expect('log' if k==5 else 'diff',word,value))
                        body.append(check(f'w[{7*j+6}]=={rank}'))
            yield test(f'history_{i}',body)

def contract():
    for i,(tag,*args) in enumerate(json.loads(Path("oracle/contract.json").read_text())):
        if tag=='key':
            command,tools,budget,parts,key=args
            text,spans=words([command,tools,*parts])
            digest=''.join(key[k] for k in ['hash','gate_version','command','tools','budget','inputs'])
            body=array("src",spans)+[
                f'var spans: FixedArray[u64,{len(spans)+2}]=fixed_new()',
                'var data: FixedArray[u8,256]=fixed_new()',
                'var w: FixedArray[u8,512]=fixed_new()',
                'var dst: FixedArray[u8,384]=fixed_new()']
            call=f'lo_receipts_key(budget: {budget}, source: src.as_slice(), text: {text}, edit spans: spans.as_mut_slice(), edit data: data.as_mut_slice(), edit work: w.as_mut_slice(), edit hex: dst.as_mut_slice())'
            n=8*(len(spans)+2)+sum(s&0xffffffff for s in spans)+len("unit-inputs-v21")+len(str(budget))
            body += [check(f'{call}=={n}'),check(f'dst.as_slice().eq_at(0,b"{digest}")')]
        elif tag=='lookup':
            pairs,selected,reason,tools,changes,inputs=args
            fields=[]
            for name,bits in [['u',0],*pairs]:
                fields.append(name)
                fields.extend('b' if bits&(1<<j) else 'a' for j in range(5))
            text,spans=words(fields)
            labels=['gate version','command','tools','budget','inputs']
            mask=32 if changes is None else sum(1<<labels.index(c) for c in changes)
            assert (tools!=[])==bool(mask&4) and inputs==bool(mask&48)
            body=array('keys',spans)+[
                f'let code=lo_receipts_rerun(keys: keys.as_slice(), text: {text})',
                check(f'code=={(selected<<32)|mask}'),
                'var dst: FixedArray[u8,80]=fixed_new()',
                check(f'lo_receipts_reason(mask: as_u32(code&0xffffffff), edit dst: dst.as_mut_slice())=={len(reason)}'),
                check(f'dst.as_slice().eq_at(0,{lit(reason)})')]
        elif tag=='tools':
            a,b,names=args
            text,spans=words(s for m in [a,b] for pair in sorted(m.items()) for s in pair)
            offset=2*len(a)
            body=array('a',spans[:offset])+array('b',spans[offset:])+[
                f'let text={text}', 'var names: FixedArray[u64,10]=fixed_new()',
                check(f'lo_receipts_changed_tools(prior: a.as_slice().take({offset}), current: b.as_slice().take({len(b)*2}), text:, edit names: names.as_mut_slice())=={len(names)}')]
            for j,name in enumerate(names): body.append(expect('text',f'names[{j}]',name))
        else:
            assert tag=='path'
            cache,revision,path=args
            body=['var dst: FixedArray[u8,80]=fixed_new()',
                  check(f'lo_receipts_qualification_path(cache: {lit(cache)}, revision: {lit(revision)}, edit dst: dst.as_mut_slice())=={len(path.encode())}'),
                  check(f'dst.as_slice().eq_at(0,{lit(path)})')]
        yield test(f'contract_{i}',body)

def all_tests():
    return ''.join(grammar())+''.join(contract())+Path('oracle/private.in').read_text()+Path('oracle/boundaries.in').read_text()+''.join(listing())+''.join(parts())

def listing():
    for i,line in enumerate(Path('oracle/listing.tsv').read_text().splitlines()):
        tag,side,hexdata,pos,code,*rest=line.split('\t')
        data=bytes.fromhex(hexdata)
        body=[f'let listing={lit(data)}','var row: FixedArray[u64,5]=fixed_new()',
              check(f'lo_receipts_listing(side: {side}, cursor: {pos}, listing:, edit result: row.as_mut_slice())=={code}')]
        if rest:
            for j,name in enumerate(rest[:3]):
                body.append(expect('listing',f'row[{j+1}]',bytes.fromhex(name)))
            body+=[check(f'row[4]=={rest[3]}'),check(f'row[0]>{pos} and row[0]<={len(data)}')]
        yield test(f'listing_{i}',body)

def parts():
    for i,line in enumerate(Path("oracle/parts.tsv").read_text().splitlines()):
        tag,src,nums,kind,*values=line.split('\t')
        answer=[bytes.fromhex(v) for v in values]
        length=sum(map(len,answer))
        err=2<<60 if kind=='err' else 0
        body=array('rows',nums.split(','))+[
              'var scratch: FixedArray[u8,128]=fixed_new()',
              'var dst: FixedArray[u8,512]=fixed_new()',
              'var spans: FixedArray[u64,5]=fixed_new()',
              f'let text={lit(bytes.fromhex(src))}']
        call='lo_receipts_parts(unit: b"u", rows: rows.as_slice(), text:, edit tmp: scratch.as_mut_slice(), edit spans: spans.as_mut_slice(), edit dst: dst.as_mut_slice()'
        body+=[check(call+f'.take_mut(0))=={err+length}'),check(call+f')=={err+length}')]
        if err:
            body+=[check(f'dst.as_slice().eq_at(0,{lit(answer[0])})')]
        else:
            body+=[check(f'spans[0]=={len(answer)}')]
            for j,s in enumerate(answer):
                body.append(expect('dst.as_slice()',f'spans[{j+1}]',s))
        yield test(f'parts_{i}',body)

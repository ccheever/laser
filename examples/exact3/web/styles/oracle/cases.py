import json
from pathlib import Path as P

def literal(s):
    if isinstance(s,str): s=s.encode()
    return 'b"'+''.join('\\x%02x'%x for x in s)+'"'

def tests(group, calls):
    lines=[]
    for i,call in enumerate(calls):
        if i%16==0:
            lines.append(f'pub fn test_web_styles_{group}_{i}() -> bool:\n\tfacets fuel')
        lines.append('\tif not '+call+': return false')
        if i%16==15: lines.append('\treturn true')
    if len(calls)%16: lines.append('\treturn true')
    return '\n'.join(lines)+'\n'

def options():
    lines=[P('oracle/option.lsrk').read_text()]
    calls=[]
    for row in P('oracle/options.jsonl').read_text().splitlines():
        slot,mut,rest,ends,raw,want,result=json.loads(row)
        params=literal(slot+mut+rest+ends)
        code=literal(raw)
        calls.append(f'web_styles_option_case(args: {params}, m: {len(mut)}, code: {code}, expected: {want})')
        if want==-2:
            calls.append(f'web_styles_option_reason({literal(result["Err"])})')
    return '\n'.join(lines+[tests('options',calls)])

def frames():
    calls=[]
    for row in P('oracle/frames.jsonl').read_text().splitlines():
        index,expr,rules,result=json.loads(row)
        calls.append(f'web_styles_frames_case(expr: {literal(expr)}, rules: {literal(rules)}, expected: {literal(result)})')
    return P('oracle/frames.lsrk').read_text()+'\n'+tests('frames',calls)

def style_cases():
    from struct import pack
    def load(name): return list(map(json.loads,P(f'oracle/{name}.jsonl').read_text().splitlines()))
    def batches(group,records):
        for i in range(0,len(records),32):
            data=b''.join(pack('<H',len(b))+b for b in records[i:i+32])
            yield f'pub fn test_web_styles_group_{group}_{i}() -> bool:\n\tfacets fuel\n\treturn web_styles_group_test(group: {group}, data: {literal(data)})'
    table=[]
    aux=load('aux')
    idx=0
    for i,_,name,tag,p,prop,_ in load('table'):
        row,pattern,part,height,_=aux[i]
        assert row==i
        sel=0 if not part else (1 if part[0]==':active' else 2)+part[1]*256
        table.append(pack('<BBBBHBBB',i,tag,p,idx,sel,height,pattern,len(name))+name.encode()+prop.encode())
        if tag==0: idx+=1
    layout=[pack('<BI',0,sel)+s.encode() for sel,s in aux[256:]]
    for flags,mark,css in load('layout'):
        layout.append(pack('<BHB',1,flags,{None:0,'h':1,'b':2,'r':4}[mark])+(b'hr' if flags&64 else b'h2')+css.encode())
    styles=[]
    for i,present,text,result,(kind,bits,word) in load('styles'):
        raw=(word if kind else text).encode()
        want=next(iter(result.values())).encode()
        text=text.encode()
        styles.append(pack('<BBBQHHB',i,present,kind,bits,len(text),len(raw),'Err' in result)+text+raw+want)
    return '\n'.join([P('oracle/styles.lsrk').read_text(),*batches(1,table),*batches(2,layout),*batches(3,styles)])+'\n'

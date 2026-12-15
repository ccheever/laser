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

def length_cases():
    calls=[]
    for row in P("oracle/lengths.jsonl").read_text().splitlines():
        s,mask,pct,cq,result=json.loads(row)
        flags=pct+2*cq+4*('Err' in result)
        expected=next(iter(result.values()))
        calls.append(f'web_styles_scan_case(text: {literal(s)}, expected: {literal(expected)}, mask: {mask}, flags: {flags})')
    return P('oracle/lengths.lsrk').read_text()+'\n'+tests('lengths',calls)

def projections():
    calls=[]
    for row in P("oracle/fonts.jsonl").read_text().splitlines():
        name,src,url,found,a,b,c,d,italic,result=json.loads(row)
        expected=next(iter(result.values()))
        calls.append(f'web_styles_font_case(name: {literal(name)}, src: {literal(src)}, url: {literal(url)}, found: {str(found).lower()}, a: {a}, b: {b}, c: {c}, d: {d}, italic: {str(italic).lower()}, expected: {literal(expected)})')
    for row in P("oracle/controls.jsonl").read_text().splitlines():
        state,style,value,css,expected=json.loads(row)
        calls.append(f'web_styles_control_case(state: {state}, id: {style}, value: {literal(value)}, css: {literal(css)}, expected: {literal(expected)})')
    return P('oracle/projection.lsrk').read_text()+'\n'+tests('fonts',calls)

def requests():
    names=[f'web_styles_name_case(id: {i}, exists: {str(name is not None).lower()}, want: {literal(name or "")})'
           for i,name in map(json.loads,P('oracle/names.jsonl').read_text().splitlines())]
    # Printer rows from the pinned Rust match, columns in adapter tag order.
    replies=[[255]*13 for _ in range(11)]
    for p,tags in enumerate([[2],[2,4],[1,2],[1],[5,6],[7],[1],[3,8,9,10,11],[],[1],[1]]):
        for t in tags: replies[p][t]=t
    replies[8][1]=14
    return P('oracle/requests.lsrk').read_text()+'\n'+tests('css_names',names)+f"""
pub fn test_web_styles_row_requests() -> bool:
	facets fuel
	let table={literal(bytes(sum(replies,[])))}
	for p in 0..<11:
		for t in 0..<13:
			let want=as_u32(table[p*13+t])
			if web_styles_request(id: 255, printer: p, tag: t, present: true, relative: false)!=want: return false
			if web_styles_request(id: 0, printer: p, tag: t, present: true, relative: true)!=12: return false
			if web_styles_request(id: 0, printer: p, tag: t, present: false, relative: true)!=0: return false
	if web_styles_request(id: 256, printer: 2, tag: 1, present: true, relative: false)!=255: return false
	if web_styles_request(id: 62, printer: 11, tag: 1, present: false, relative: false)!=255: return false
	return web_styles_request(id: 62, printer: 7, tag: 1, present: true, relative: false)==13
"""

def dials():
    from struct import pack
    calls=[]
    for i,row in enumerate(P('oracle/dials.jsonl').read_text().splitlines()):
        bindings,nodes,theme,selected,count,inherit,auth=json.loads(row)
        raw=b''.join(pack('<BH',*r) for r in bindings)
        members=b''.join(pack('<HBHH',*r) for r in nodes)
        pairs=b''.join(pack('<HH',len(n.encode()),len(v.encode()))+n.encode()+v.encode() for n,v in theme)
        want=b''.join(pack('<HH',*r) for r in selected)
        calls.append(f'web_styles_dials(bindings: {literal(raw)}, nodes: {literal(members)}, theme: {literal(pairs)}, selected: {literal(want)}, count: {count}, inherited: {str(inherit).lower()}, authored: {str(auth).lower()}, mapped: {str(i<6).lower()})')
    assert len(calls)==7
    return P('oracle/dials.lsrk').read_text()+'\n'+tests('dials',calls)

def families():
    from struct import pack
    calls=[]
    fonts=list(map(json.loads,P('oracle/fonts.jsonl').read_text().splitlines()))
    for first in fonts:
        for second in fonts:
            records=text=b''
            expected=''
            failed=0
            for name,src,url,found,a,b,c,d,italic,result in (first,second):
                offsets=[]
                for field in (name,src,url):
                    text+=field.encode()
                    offsets.append(len(text))
                records+=pack('<9H',*offsets,found,a,b,c,d,italic)
                if not failed:
                    if found: expected+=result['Ok']
                    else: failed,expected=1,result['Err']
            calls.append(f'web_styles_font_batch(records: {literal(records)}, text: {literal(text)}, want: {literal(expected)}, missing: {failed})')
    return P('oracle/families.lsrk').read_text()+'\n'+tests('family_batches',calls)

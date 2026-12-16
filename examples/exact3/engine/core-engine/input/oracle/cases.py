import re,json,random

def gesture_inputs(tree):
    table=json.loads((tree/'scene/tables/scene.json').read_text())
    ids={''.join(x.capitalize() for x in k.split('-')):i for k,i in table['native_events']}
    source=(tree/'engine/core-engine/src/gesture_commit.rs').read_text().split('#[cfg(test)]')[1]
    cases=[(ids[k],s) for k,s in re.findall(r'(?:NativeEvent::|\()([A-Z]\w+), "([^"]*)"',source)]
    cases.extend((ids['TransformGeometry'],v) for v in re.findall(r'"([^"]*)"',source.split('for invalid in [')[1].split(']')[0]))
    assert len(cases)==17, cases
    cases.extend((i,'') for i in range(40))
    cases.extend((i,'x') for i in (9,10,14,15,37))
    for tag in [11,12,16,29]:
        for first in ['0','-0','-1','1e40','3.4028234663852886e38','3.40282348e38','NaN','inf','1 ','+3.','4e-330','0'*254,'0'*255]:
            cases.append((tag,first+',1'))
        cases.extend((tag,v) for v in ['1,1e100','1,2,','1,','1','1,NaN','0,-0'])
    for tag,good in [(24,'1,1,1,1'),(13,'1,2,3,4,5,6'),(25,'1,2,3,4,1,1,15'),(26,'1,2,3,4,0,0,0'),(27,'1,2,3,4,0,0,0')]:
        cases.append((tag,good))
        for i in range(len(good.split(','))):
            a=good.split(',')
            a[i]='1e40'
            cases.append((tag,','.join(a)))
    cases.extend((26,'1,2,3,4,'+s) for s in ['-1,0,0','1,2,1','1,1,0.2','1,1,-1','1,0,15','0,0,5','0,1,10'])
    cases.extend((13,'1,2,'+s+',4,5,6') for s in ['-1','1e-46','1e-45','1e100'])
    rng=random.Random(342)
    cases.extend((rng.choice([11,12,16,29]),f'{rng.random()},{rng.randrange(100)}') for _ in range(12))
    return ''.join(f'{i}\t{s}\n' for i,s in dict.fromkeys(cases))

def replay(rows):
    tests=[]
    for j,line in enumerate(rows.splitlines()):
        tag,text,code,words=line.split('\t')
        if j%12==0:
            tests.append(f'@export_abi\npub fn test_ce_input_gesture_{j}() -> bool:\n\tvar a:FixedArray[u64,13]=fixed_new()')
        tests.append('\tfor i in 0..<13:\n\t\ta[i]=99')
        tests.append(f'\tif ce_parse_core_gesture_commit(kind:{tag},appkit:true,total:{len(text.encode())},value:b"{text}",edit dst:a.as_mut_slice())!={code}: return false')
        for i,v in enumerate(json.loads(words)[:int(code)>>8]):
            tests.append(f'\tif a[{i}]!={v}: return false')
        if int(code)>>8<13:
            tests.append(f'\tfor i in {int(code)>>8}..<13:\n\t\tif a[i]!=99: return false')
        if j%12==11: tests.append('\treturn true')
    if tests[-1]!='\treturn true': tests.append('\treturn true')
    return '\n'.join(tests)+'\n'

def domains(tree,work):
    src=tree/'engine/core-engine/src'
    scroll=(src/'input_scroll.rs').read_text()
    size=(src/'submit.rs').read_text()
    host=(src/'host_commands.rs').read_text()
    data=(src/'input.rs').read_text()
    def cut(body,a,b):
        start=body.index(a)
        return body[start:body.index(b,start)]
    key=cut(data,'fn check_key_bytes','\n}')+'\n}'
    password=cut(data,'fn secure(control:','\n}')+'\n}'
    scroll=cut(scroll,'let finite = |s:', 'let completed = record.phase')
    size=cut(size,'if request != 0 || value.len() > 64','let Some(id) = self.displayed')
    scheme=cut(host,'match raw.trim()', '};').replace('_ => continue','_ => 255')+'}'
    (work/'bodies.rs').write_text(key+'\n'+password+'\n'+
        'fn scroll(text:&str)->Result<(f64,Option<f64>),Verdict>{let mut out=None;let v=(||{'+scroll+'out=Some((offset,maximum));Verdict::Accepted})();out.ok_or(v)}\n'+
        'fn native_size(request:u64,value:&str)->Result<Option<(f32,f32)>,Verdict>{let mut out=None;let v=(||{'+size+'out=Some(size);Verdict::Accepted})();out.ok_or(v)}\n'+
        'fn scheme(raw:&str)->u8{'+scheme+'}\n')
    cases=['','0','-0','0/-0','/','1/0','-9/1','2/','/3','4/0/1','1,0','1,2','-0,0',
       '0,0','0,1','1e39,1','1,1e39','1e-46,2','1e-45,2','1,2,','1.25,2e5','0'*61+'1,1','0'*62+'1,1',
       'light',' dark ','SyStEm','AUTO','\u2002DARK\t','\u00a0','white','darkx','password','PaSsWoRd','Password1','passwOrd ']
    cases+=re.findall(r'"([+0-9./eNaInf-]+)"',(src.parent/'tests/scroll_speed_1250.rs').read_text())
    cases+=re.findall(r'r#"(\[.*?\])"#',(src/'reorder.rs').read_text())+['{bad']
    (work/'domains.txt').write_text('\n'.join(dict.fromkeys(cases))+'\n')

def literal(data):
    return 'b"'+''.join('\\x%02x'%x for x in data)+'"'

def domain_tests(rows):
    tests=['''fn ce_input_check_text(s:Slice[u8],request,code,x,y,status,w,h,scheme,secure,valid,before:u64) -> bool:
	var a:FixedArray[u64,2]=fixed_new()
	var b:FixedArray[u32,2]=fixed_new()
	var c:FixedArray[u8,1024]=fixed_new()
	var d:FixedArray[u32,5]=fixed_new()
	a[0]=91
	a[1]=91
	b[0]=92
	b[1]=92
	if as_u64(ce_report_scroll(text:s,edit dst:a.as_mut_slice()))!=code or a[0]!=x or a[1]!=y: return false
	if as_u64(ce_input_size(request:,value:s,edit size:b.as_mut_slice()))!=status: return false
	if as_u64(b[0])!=w or as_u64(b[1])!=h: return false
	if as_u64(ce_input_scheme(s))!=scheme or ce_input_password(s)!=(secure!=0): return false
	if as_u64(scene_parse_reorder_drop_payload(raw:s,edit dst:c.as_mut_slice(),edit ends:d.as_mut_slice()))!=valid: return false
	return as_u64(d[4])==before
''']
    for i,line in enumerate(rows.splitlines()):
        if i%10==0:
            tests.append(f'@export_abi\npub fn test_ce_input_domains_{i}() -> bool:')
        tag,a,b,c=line.split('\t')
        if tag=='key':
            tests.append(f'\tif ce_key_payload_bound(kind:{a},bytes:{b})!={c}: return false')
        else:
            params=','.join(f'{name}:{v}' for name,v in zip('code x y status w h scheme secure valid before'.split(),json.loads(c)))
            tests.append(f'\tif not ce_input_check_text(s:{literal(bytes.fromhex(b))},request:{a},{params}): return false')
        if i%10==9: tests.append('\treturn true')
    if tests[-1]!='\treturn true':tests.append('\treturn true')
    return '\n'.join(tests)+'\n'

def captures(rows):
    result=[]
    nav=[]
    seen=set()
    for line in rows.splitlines():
        case,tag,*v=line.split('\t')
        if tag=='nav':
            nav.append(v)
            continue
        if tag=='reorder' and line in seen: continue
        seen.add(line)
        test=[f'@export_abi\npub fn test_ce_input_trace_{len(result)}() -> bool:']
        def array(name,ty,vals):
            test.append(f'var {name}:FixedArray[{ty},{len(vals)}]=fixed_new()')
            for i,n in enumerate(vals):
                if n: test.append(f'{name}[{i}]={n}')
        if tag=='height':
            mounted,carried,kind,handle,name,raw,expected=v
            name=json.loads(name)
            chain=json.loads(raw)
            test.extend(['var state:FixedArray[u64,6]=fixed_new()',
                f'var op=ce_input_height_release_allowed(mounted:{mounted},carried:{carried},kind:{kind},length:{len(name)},key:{handle},edit state:state.as_mut_slice())'])
            def flag(x): return str(bool(x)).lower()
            for key,live,layout,display,disabled,parent,target,_,_,_,*ident in chain:
                test.extend(['if op==2:',f'\tif state[1]!={key}: return false',
                    f'\top=ce_input_height_row(mounted:{flag(live)},layout:{flag(layout)},display:{display},disabled:{flag(disabled)},parent:{flag(parent)},key:{target},id_length:{len(ident)},name:{literal(name)},id:{literal(ident)},edit state:state.as_mut_slice())'])
            for key,*_,border,tag_id,bits in [row[:10] for row in chain]:
                test.extend([f'if op==3 and state[1]=={key}:',
                    f'\treturn ce_input_height_style(border:{flag(border)},tag:{tag_id},raw:{bits})=={expected}'])
            test.append(f'return op=={int(expected=="true")}')
        elif tag=='reorder':
            a,b=map(json.loads,v)
            array('rows','u64',a)
            test.extend([f'var work:FixedArray[u32,{len(a)//3}]=fixed_new()',
                f'var dst:FixedArray[u32,{len(a)//12*30}]=fixed_new()',
                f'if ce_input_publish_reorder(rows:rows.as_slice(),edit work:work.as_mut_slice(),edit dst:dst.as_mut_slice())!={len(b)//10}: return false'])
            for i,n in enumerate(b):test.append(f'if dst[{i}]!={n}: return false')
            test.append('return true')
        elif tag=='admit':
            k,r,t,g,h,answer=v
            call=f'ce_input_admit(kind:{k},revision:{r},reported:{t},generation:{g},actual:{h},key:false,hover:false,'
            test.append(f'var op={call}step:0,allowed:false)')
            for i,(kind,ok) in enumerate(nav,1):
                assert kind==(k if i==1 else '35')
                test.append(f'if op!={35-i}: return false')
                test.append(f'op={call}step:{i},allowed:{ok})')
            test.append(f'if op==32: op+={35 if len(nav)>1 else k}')
            test.append(f'return op=={answer}')
            nav=[]
        elif tag in ('drag','retry'):
            k,request,answer=v
            test.append(f'return ce_input_drag(kind:{k},request:{request},retry:{str(tag=="retry").lower()})=={answer}')
        elif tag=='payload':
            pool,accept,reject,wire,event,fields=v
            expected=json.loads(fields)
            test.append('var field:FixedArray[u64,11]=fixed_new()')
            test.append(f'if ce_native_local_drop(pool:{literal(json.loads(pool))},accept:{accept},reject:{reject},wire:{literal(json.loads(wire))},event:{event},edit dst:field.as_mut_slice())!={0 if expected else 5}: return false')
            for i,n in enumerate(expected):test.append(f'if field[{i}]!={n}: return false')
            test.append('return true')
        else: raise ValueError(tag)
        result.append('\n\t'.join(test))
    assert not nav
    return '\n'.join(result)+'\n'

import collections, gzip, json, os, re, shutil
from pathlib import Path

def lit(text):
    return 'b"'+''.join('\\x%02x'%x for x in text.encode())+'"'

def verify_base(root):
    latest=max(p for p in (root/'../../../base/snapshot').iterdir() if p.name.isdigit() and p.is_dir())
    for path in (root/'vendor/base').glob('*.lsrk'):
        assert path.read_bytes()==(latest/path.name).read_bytes(),path
        print(path.name,'snapshot',latest.name)
    return latest.name

def stage(root,work):
    for f in (root/'vendor/base').glob('*.lsrk'): shutil.copy(f,work)
    cli=Path(os.environ.get('COMPONENT_PARENT',root.parent))
    for rel in ['shared.lsrk','shared/diagnostics.lsrk','shared/compile_call.lsrk']:
        shutil.copy(cli/rel,work)
    parts=[(root/(name+'.lsrk')).read_text() for name in ['dispatch','alias','growth','parity','lifetime']]
    body='\n'.join(parts)
    return '\n'.join([x for x in body.splitlines() if x.startswith('from ')]+
                     [x for x in body.splitlines() if not x.startswith('from ')])+'\n'

def replay(root,info):
    rows=list(map(json.loads,gzip.open(root/'oracle/trace.jsonl.gz')))
    bykind=collections.Counter(r[0] for name,r in rows)
    info['observations']=dict(bykind)
    tests=collections.defaultdict(list)
    def case(group,expr):
        tests[group].append(expr)
    for line in (root/'oracle/growth.tsv').read_text().splitlines():
        label,a,b,value=line.split('\t')
        case('growth',f'cli_component_growth(before: {a}, after: {b})=={value}')
    alias=[]
    text={}
    for name,r in rows:
        if r[0]=='compare':
            _,label,a,b,d,t=r
            route=1 if a!=b else 0 if a else 2 if not d else 4 if t else 3
            case('parity',f'cli_component_pair(compiled: {lit(a)},inline_id: {lit(b)},definitions: {d},tests: {t})=={route}')
        if r[0]=='style':
            _,prop,one,two,a,b,same,ok=r
            values=a+b
            idx=[values.index(v) for v in values]
            case('style',f'cli_component_style(a: {idx[0]},b: {idx[1]},other_a: {idx[2]},other_b: {idx[3]},same_tree: {str(same).lower()})=={int(ok)}')
        if r[0]=='alias': alias.append(r[1:])
        if r[0]=='texts': text.setdefault(name.split('::')[-1],[]).append(r[1:])
        if r[0]=='compile':
            status=r[2][0]
            stage=12 if status=='syntax' else 19
            err=int(isinstance(status,str))
            case('compile',f'cli_component_request(mode: 0,completed: {stage},errors: {err})=={4294967297*err if err else 0}')
    # Probe every truncation point of the writer, including a partial index.
    code=(root/'oracle/control.lsrk').read_text()
    for links,expected in alias:
        n=len(expected.encode())
        code+=f"""
pub fn test_cli_component_cases_alias_{links}() -> bool:
	facets no_gc, fuel
	var buf: FixedArray[u8,{n+1}]=fixed_new()
	if cli_component_alias_chain(links: 0,edit dst: buf.as_mut_slice())!=-2: return false
	if cli_component_alias_chain(links: {links},edit dst: buf.as_mut_slice())!={n}: return false
	if cli_component_alias_chain(links: {links},edit dst: buf.as_mut_slice().take_mut({n}))!={n}: return false
	if not buf.as_slice().eq_at(0,{lit(expected)}): return false
	for i in 0..<{min(n,200)}:
		if cli_component_alias_chain(links: {links},edit dst: buf.as_mut_slice().take_mut(i))!=-1: return false
	return cli_component_alias_chain(links: {links},edit dst: buf.as_mut_slice().take_mut({n-1}))==-1
"""
    for mode in range(5):
        stages=[s for s in range(12,20) if not mode or s!=17]
        for last,nxt in zip([0]+stages,stages+[0]):
            case('request',f'cli_component_request(mode: {mode},completed: {last},errors: 0)=={nxt}')
            if last: case('request',f'cli_component_request(mode: {mode},completed: {last},errors: 2)==4294967297')
    # Supply the counter initializers and visibility events from the authored
    # programs. Expected text always comes from the runner, in observed order.
    def child(prefix,steps):
        observations,=[v for k,v in text.items() if k.startswith(prefix)]
        body=f'\npub fn test_cli_component_cases_{prefix}() -> bool:\n'
        keys=sorted(set(s[0] for s in steps))
        body+=f'\tvar slots: FixedArray[CliComponentCounter,{len(keys)}]=fixed_new()\n'
        for ix,(key,start,press,read) in enumerate(steps):
            body+=f'\tlet value_{ix}=cli_component_step(edit rows: slots.as_mut_slice(),slot: {keys.index(key)},visible: {str(start>=0).lower()},initial: {max(start,0)},pressed: {str(press).lower()},accepted: true)\n'
            if read is not None:
                name,values=observations[read]
                assert name==key
                expected=int(values[0]) if values else -1
                body+=f'\tif value_{ix}!={expected}: return false\n'
        return body+'\treturn true\n'
    code+=child('hiding_a_when',[
        ('c',5,False,0),('c',5,True,None),('c',5,True,1),('c',105,False,2),
        ('c',-1,False,3),('other',210,False,4),('other',210,True,5),('other',-1,False,None),
        ('c',105,False,6),('other',210,False,7)])
    code+=child('a_match_arm',[('c',1,False,0),('c',1,True,None),('c',2,False,2),
                                ('c',-1,False,None),('c',10,False,3)])
    code+=child('a_fills_child',[('c',0,False,None),('c',0,True,None),('c',0,True,0),
                                  ('c',-1,False,1),('c',0,False,2)])
    info['vector_counts']={k:len(v) for k,v in tests.items()}
    for group,expressions in tests.items():
        for i in range(0,len(expressions),16):
            code+=f'\npub fn test_cli_component_cases_{group}_{i}() -> bool:\n'
            for e in expressions[i:i+16]: code+='\tif not ('+e+'): return false\n'
            code+='\treturn true\n'
    return code

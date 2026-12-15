from pathlib import Path
import shutil,json

def stage(run,oracle,w):
    from integration import install_fix
    src=w/'input'
    ops=src/'ops'
    ops.mkdir(parents=True)
    stock=run.tree/'cli/src/ops'
    shutil.copy(stock/'fix.rs',ops)
    shutil.copytree(stock/'fix',ops/'fix')
    shutil.copy(oracle/'input_cases.rs',ops)
    for name in ['schedule.json','record-cases.jsonl']:shutil.copy(oracle/name,ops)
    target=(stock/'mod.rs').read_text()
    (ops/'target.rs').write_text(target[target.index('pub(crate) fn target_at('):])
    parse=Path('parse/oracle/adapter/parse.rs').read_text()
    (ops/'parse.rs').write_text(parse[parse.index('pub(crate) struct Reader'):parse.index('    fn fix(')]+'}\n')
    out=[]
    for name,flags in [('stockinput',[]),('kinput',['--cfg','typed','-L','.','-lstatic=manual'])]:
        if flags:install_fix(Path('oracle').resolve(),src)
        run.link(ops/'input_cases.rs',name,*flags)
        text=run.run(w/name)
        out.append(text)
        run.report[name]=len(json.loads(text))
    if out[0]!=out[1]:
        for i,(a,b) in enumerate(zip(*map(json.loads,out))):
            if a!=b:raise AssertionError((i,a,b))
        raise AssertionError('different size or representation')
    assert messages(out[0],oracle)==json.loads((oracle/'messages.json').read_text())
    print('Compared',run.report['kinput'],'input cases',flush=True)

def messages(capture, oracle):
    from order import words, string
    import re
    rows=json.loads(capture)
    cases=[json.loads(line) for line in (oracle/'record-cases.jsonl').read_text().splitlines()]
    result=[]
    for i,row in enumerate(rows):
        if not row[2] or row[2][0]['id']!='fix.records-malformed':continue
        d=row[2][0]
        f,=d['fixes']
        argv=f['action']['argv']
        if i==0 or i==len(rows)-1:
            tag,arg=4,1 if i==0 else 4
        else:
            tag,arg=cases[i-1][1][0],0
        detail=''
        if not tag:
            tag=3
            m=re.fullmatch(r'record (\d+) of `records` is not a record: (.+)',d['message'])
            arg=int(m[1])
            detail=m[2]
        policy=0 if not d['range'] else 1 if d['range']['file']=='command' else 2
        payload=words(policy)+b''.join(string(d[key]) for key in ('message','lost','expected'))
        payload+=string(f['title'])+words(len(argv))+b''.join(map(string,argv))+string(d['actual'] or '')
        result.append(['records',tag,arg,detail,list(payload)])
    return result

def replay(oracle):
    from replay import lit
    from order import words
    out=[(oracle/'input.lsrk').read_text()]
    for i,line in enumerate((oracle/'record-cases.jsonl').read_text().splitlines()):
        s,v=json.loads(line)
        out.append(f"""pub fn test_xcli_records_{i}() -> bool:
	facets fuel
	return xcli_f_parse_test(s: {lit(bytes(s))}, expected: {lit(words(*v))})""")
    for i,(path,tag,arg,detail,data) in enumerate(json.loads((oracle/'messages.json').read_text())):
        out.append(f"""pub fn test_xcli_message_{i}() -> bool:
	facets fuel
	return xcli_f_message_test(path: {lit(path)}, detail: {lit(detail)}, tag: {tag}, arg: {arg}, expected: {lit(bytes(data))})""")
    for i,(stdin,length,failure,expected) in enumerate([
        (False,0,0,0),(True,4,0,0),(True,16777216,0,0),(False,16777217,0,4),
        (True,16777218,0,4),(False,0,1,1),(True,0,2,2),(False,10,2,2),
        (False,65537,0,0),(False,16777216,0,0)]):
        out.append(f"""pub fn test_xcli_read_{i}() -> bool:
	facets fuel
	return xcli_f_read_test(stdin: {str(stdin).lower()}, length: {length}, failure: {failure}, expected: {expected})""")
    return '\n'.join(out)+'\n'

def compare(run,oracle,w):
    run.link(oracle/'reader.rs','reader','-L','.','-lstatic=manual')
    raw=run.run(w/'reader').splitlines(True)
    stats=json.loads(raw.pop())
    assert ''.join(raw).encode()==(oracle/'record-cases.jsonl').read_bytes()
    assert stats['total']==sum(stats['counts'])==1000000 and all(stats['counts'][16:])
    print('Generated records and envelopes',stats,flush=True)
    run.report['record_generator']=stats
    stage(run,oracle,w)

def mutations(run,body,tests):
    import re
    seeds=[
        ('stdin','path.len==1 and path[0]==45','path.len==2 and path[0]==45','read_1'),
        ('bounded read','let remain=16777217-end','let remain=16777218-end','read_2'),
        ('over limit','if end>16777216: state[3]=4','if end>16777217: state[3]=4','read_3'),
        ('interrupted','if op==3 and reply==3: return 3','if op==3 and reply==3: return 0','read_8'),
        ('close file','if op==3 and state[4]==1','if op==3 and state[4]==2','read_7'),
        ('classify object','result[0]=1','result[0]=2','records_2'),
        ('receipt','receipt=tag==3','receipt=tag==1','records_7'),
        ('ill typed argv','tag!=6: valid=false','tag!=6: valid=true','records_9'),
        ('repeated key','if key==1:', 'if key==3:', 'records_12'),
        ('syntax','result[0]=tag','result[0]=tag+1','records_14'),
        ('position','if at>before: pos+=at-before-1','if at>before: pos+=at-before','records_19'),
        ('missing','arg==1, description: detail','arg==2, description: detail','message_0'),
        ('record index','bits: as_u64(arg)','bits: as_u64(arg+1)','message_1'),
        ('expected','a result envelope from','a result from','message_2'),
        ('fix title','See what `fix` reads','See `fix` input','message_3'),
        ('syntax text','EOF while parsing a string','EOF in string','message_13'),
        ('limit text','input exceeds 16777216','input exceeds 16777215','message_38'),
    ]
    parts=re.split('(?=pub fn test_xcli_)',tests)
    defs=[]
    labels=[]
    for i,(label,before,after,case) in enumerate(seeds):
        module='read' if case.startswith('read_') else 'records'
        source=Path('fix',module+'.lsrk').read_text().rstrip()
        assert body.count(source)==1 and source.count(before)==1,(label,before)
        controller=source.replace('@export_abi\n','')
        test=next(t for t in parts if t.startswith('pub fn test_xcli_'+case+'('))
        text=controller.replace(before,after)+'\n'+parts[0]+test
        for name in re.findall(r'\bfn (xcli_\w+)\(',controller+parts[0]):
            text=text.replace(name+'(',name+'_fault'+str(i)+'(')
        defs.append(text.replace('pub fn test_xcli_','pub fn test_xcli_fault'+str(i)+'_'))
        labels.append(label)
    result=run.replay(body,'\n'.join(defs),True)
    assert result['failed']==len(seeds) and not result['passed'],result
    print('Refused input changes',labels,flush=True)
    return labels

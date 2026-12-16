"""Instrument the constructor, open selector and terminal effect test."""
from pathlib import Path
import harness as h
import watch


def kernel():
    pieces=[]
    for path,names in [('vendor/base/006/text',['base_scalar','base_validate']),
                       ('vendor/kernel/schema/common',['sc_utf8']),
                       ('engine/lib',['ce_link_mask']),('engine/launch',['ce_open']),
                       ('origin/terminal_companion',['ce_origin_acted'])]:
        text=Path('../'+path+'.lsrk').read_text().replace('pub fn ','fn ')
        for name in names:
            a=text.index('fn '+name+'(')
            pieces.append(('@export_abi\n' if name.startswith('ce_') else '')+text[a:text.index('\n\n',a)])
    return '\n'.join(pieces)+'\n'


def install(adapted):
    src=h.tree/h.package/'src'
    path=src/'lib.rs'
    code=path.read_text()
    mask='(links.property_mask & allow_mask) & !TABS | tabs(&plan)'
    start=code.index('        let routed = ROUTES && self.plan.router.is_some();',code.index('    fn open_with_seed('))
    stop=code.index('                let mut writes = Vec::new();',start)
    original=code[start:stop]
    if adapted:
        code=watch.once(code,mask,'ce_bindings::ce_link_mask(links.property_mask, allow_mask, TABS, tabs(&plan)).unwrap()')
        code=watch.once(code,original,'''
        let action=ce_bindings::ce_open(ROUTES,self.plan.router.is_some(),self.session.is_some(),url.as_bytes()).unwrap();
        let routed=matches!(action,4|5);
        let canonical=match action {
            4|5=>exact_core_route::canonical_url(&self.plan,Some(url))?,
            2|3=>url.into(),
            1=>return Err(Refusal {reason:Reason::UnknownRoute,detail:url.into(),fix:"open / for a plan without routes"}),
            _=>panic!("invalid open action {action}"),
        };
        if matches!(action,3|5) {
            if action==5 {
''')
    else:
        code=watch.once(code,mask+';',mask+''';
        ce_request(1,&[links.property_mask as u64,allow_mask as u64,TABS as u64,tabs(&plan) as u64,property_mask as u64],"");''')
        observed=original.replace('let canonical = match', '''let observe=|action|ce_request(2,&[ROUTES as u64,self.plan.router.is_some() as u64,self.session.is_some() as u64,action],url);
        let canonical = match''').replace('return Err(Refusal {','observe(1); return Err(Refusal {')
        observed=observed.replace('if self.session.is_some() {','if self.session.is_some() {\n            observe(if routed {5} else {3});')
        code=watch.once(code,original,observed)
        a=code.index('        let inputs = self',start)
        code=code[:a]+'        observe(if routed {4} else {2});\n'+code[a:]
        code+='''
fn ce_request(kind:u32, facts:&[u64], text:&str) {
    use std::io::Write;
    TAPE.with(|out|{
        let mut f=out.borrow_mut();
        for n in [0u32,kind,facts.len() as u32,text.len() as u32] { f.write_all(&n.to_le_bytes()).unwrap(); }
        for n in facts { f.write_all(&n.to_le_bytes()).unwrap(); }
        f.write_all(text.as_bytes()).unwrap();
    });
}
'''
    path.write_text(code)
    path=src/'terminal_companion.rs'
    code=(h.rust/h.package/'src/terminal_companion.rs').read_text()
    a=code.index('        let acted = !changed.is_empty()')
    b=code.index('        if acted || routed',a)
    params=['!changed.is_empty()', 'session.root_font_preference() != font_before',
            'session.open_modals() != modals_before.as_deref()', 'session.commands().len() as u64',
            'cmds_before as u64', 'session.queued_terminal_work_count() as u64', 'work_before as u64']
    if adapted:
        new='        let acted=ce_bindings::ce_origin_acted('+','.join(params)+').unwrap();\n'
    else:
        new=code[a:b]+'        crate::ce_request(3,&['+','.join('('+p+') as u64' for p in params)+',acted as u64],chord);\n'
    path.write_text(code[:a]+new+code[b:])


def decode(path):
    import struct
    raw=path.read_bytes()
    pos=0
    turns=[]
    requests=[]
    while pos<len(raw):
        header,=struct.unpack_from('<I',raw,pos)
        pos+=4
        if header:
            turns.append(header)
            continue
        tag,n,length=struct.unpack_from('<3I',raw,pos)
        pos+=12
        assert n=={1:5,2:4,3:8}[tag]
        fields=struct.unpack_from('<'+str(n)+'Q',raw,pos)
        pos+=8*n
        value=raw[pos:pos+length].decode('utf-8')
        pos+=length
        requests.append([len(turns),tag,fields,value])
    assert pos==len(raw) and (turns or requests),path
    return turns,requests


def harvest(configs):
    import base64
    import json
    import roster
    tape=h.work/'turns.jsonl'
    launch=h.work/'requests.jsonl'
    records={}
    with tape.open('w') as calls, launch.open('w') as requests:
        for cfg in configs:
            expected=set(roster.cases(cfg))|set(roster.support(cfg))
            folder=h.work/(cfg+'-inputs')
            assert {p.name for p in folder.iterdir()}==expected,expected^{p.name for p in folder.iterdir()}
            for name in sorted(expected):
                key=cfg+'/'+name
                turns,extra=decode(folder/name)
                records[key]=dict(dispatch=len(turns),requests=len(extra))
                if turns:
                    index={}
                    order=bytes(index.setdefault(row,len(index)) for row in turns)
                    calls.write(json.dumps([key,list(index),base64.b64encode(order).decode('ascii')])+'\n')
                if extra:
                    requests.write(json.dumps([key,extra])+'\n')
    return tape,launch,records


def verify(path):
    import json
    import os
    import struct
    import subprocess
    import replay_cases
    import replay
    code=Path('oracle/requests.lsrk').read_text()
    n=0
    counts=[0,0,0,0]
    for line in path.read_text().splitlines():
        case,rows=json.loads(line)
        buf=bytearray()
        for prior,tag,fields,s in rows:
            counts[tag]+=1
            buf.extend(struct.pack('<I',tag))
            buf.extend(struct.pack('<'+str(len(fields))+('Q' if tag==3 else 'I'),*fields))
            if tag==2:
                buf.extend(struct.pack('<I',len(s.encode())))
                buf.extend(s.encode())
        literal='b"'+''.join('\\x%02x'%i for i in buf)+'"'
        code+=f'\n@export_abi\nfn test_ce_requests_{n}() -> bool:\n\treturn ce_contract_requests({literal})\n'
        n+=1
    src=kernel()
    assert src.count('properties&allow')==1
    mutant=src.replace('properties&allow','properties|allow')
    result=replay.verify(h.work,'requests',src,code,n,mutant,'union link mask instead of intersecting')
    test=h.work/'requests.lsrk'
    for name,key,replacement in [('root','if opened: return 3','if not opened: return 3'),
                                 ('terminal','writes or font or modals','writes or modals')]:
        assert src.count(key)==1
        try:
            test.write_text(src.replace(key,replacement)+code)
            cmd=[os.environ['LASER'],'test',test.name,'--json','--native-timeout-ms','3600000']
            negative=subprocess.run(cmd,cwd=h.work,capture_output=True,text=True)
            data=json.loads(negative.stdout)
            assert negative.returncode==1 and not data['ok'] and data['failed']>0
            assert [(e['path'],e['status']) for e in data['entries']]==[(test.name,'complete')]
            result[name+'_failures']=data['failed']
            result['commands'].append('replace '+key+' with '+replacement)
        finally:
            test.write_text(src+code)
    result['counts']=dict(zip(['link_mask','open','terminal'],counts[1:]))
    return result

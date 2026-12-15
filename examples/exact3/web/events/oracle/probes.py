"""Exercise the generated Rust interface with one observed non-default result per operation."""
import json, re
from pathlib import Path

def value(x):
    if isinstance(x,str): x=list(x.encode())
    if isinstance(x,dict): x=x["words"]
    if isinstance(x,list): return '&'+str(x)
    return str(x).lower()

def probes(work,run):
    body=(work/'webevents.rs').read_text()
    cases={}
    for line in Path('oracle/vectors.jsonl').open():
        row=json.loads(line)
        op=row[0]
        if op=='lower':
            _,kind,window,flags,word=row
            if flags:
                cases.setdefault('web_events_row',f'assert_eq!(k::web_events_row({kind},{window}).unwrap().dom,{kind+1});')
                cases.setdefault('web_events_lower',f'assert_eq!(k::web_events_lower({kind},{window}).unwrap(),{flags});')
            op,args,out='text',[kind,window],word
        else:
            args,out=row[1:3]
        name='web_'+op if 'pub fn web_'+op+'(' in body else 'web_events_'+op
        if name in cases or not out or (isinstance(out,int) and out<0):continue
        assert 'pub fn '+name+'(' in body
        vals=[value(v) for v in args]
        if op=='patch':vals+=['&mut [0;8192]','&mut [0;8192]']
        if op=='chords':vals+=['&mut [0;1024]','&mut [0;64]']
        if op=='policy':vals.append('&mut [0;8]')
        if op=='press_map':vals.append('&mut [0;'+str(5*(len(row[3])-2))+']')
        if op in ('press_rows','press_map'): vals.append('&mut [0;'+str(len(row[3]))+']')
        if isinstance(out,str): vals.append('&mut dst')
        call='k::'+name+'('+','.join(vals)+').unwrap()'
        if isinstance(out,str):
            case='let n='+call+' as usize;assert_eq!(&dst[..n],'+value(out)+');'
        else:
            case='assert_eq!('+call+','+value(out)+');'
        cases[name]=case
    for name in cases:
        signature=rf'(pub fn {name}\(.*?\) -> Result<\w+, LaserError> \{{)'
        body,n=re.subn(signature,rf'\1 if std::env::var("SKIP_BINDING").as_deref()==Ok("{name}") {{return Ok(Default::default())}}',body)
        assert n==1
    code='mod k {\n'+body+'\n}\nfn main(){let mut dst=[0u8;65536];\n'+'\n'.join(cases.values())+'\n}'
    (work/'probes.rs').write_text(code)
    run('rustc','--edition=2021','-O',work/'probes.rs','-L',work,'-lstatic=webevents','-o',work/'probes')
    run(work/'probes')
    for name in cases:run('env','SKIP_BINDING='+name,work/'probes',fail=True)
    return sorted(cases)

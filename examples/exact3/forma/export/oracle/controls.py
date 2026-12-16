"""Require real ABI returns and reject a live stock answer at each public entry."""
from pathlib import Path
import re
import shutil
import subprocess
import check as c


def exports():
    return sorted(re.findall(r'@export_abi\s+pub fn (\w+)\(',
        '\n'.join(p.read_text() for p in Path('export').glob('*.lsrk'))))


def instrument():
    path=c.abi/'forma.rs'
    source=path.read_text()
    pin=re.search(r'laserc \(git ([0-9a-f]+)\)',source)[1]
    assert c.compiler_pin().startswith(pin), pin
    trace=c.work/'receipts'
    if trace.exists():
        shutil.rmtree(trace)
    trace.mkdir()
    # Record only after successful status conversion in the actual FFI binding.
    poison={
        'forma_export_pretty':"dst[0]=b'!';",
        'forma_export_context_map':'dst[..4].fill(0);out_ret=4;',
        'forma_export_metadata':'dst[..4].fill(0);out_ret=4;',
        'forma_export_choose':'dst[..4].fill(0);out_ret=4;',
        'forma_export_own_digest':'out_ret=0;',
        'forma_import_marks_of':'out_ret=0;',
    }
    for name in exports():
        start=source.index('pub fn '+name+'(')
        pos=source.index('    Ok(out_ret)',start)
        assert 'laser_'+name+'(' in source[start:pos] and 'from_status(st)?' in source[start:pos]
        if name in poison:
            edit='    if out_ret!=u32::MAX && crate::corrupt("'+name+'") {'+poison[name]+'}\n'
            source=source[:pos]+edit+source[pos:]
            pos+=len(edit)
        source=source[:pos]+'''    {
        static FIRST: std::sync::Once = std::sync::Once::new();
        FIRST.call_once(|| {
            if let Some(dir)=std::env::var_os("FORMA_EXPORT_TRACE") {
                std::fs::write(std::path::PathBuf::from(dir).join("NAME"),b"returned").unwrap();
            }
        });
        NOTIFY
    }
'''.replace('NOTIFY',('if out_ret!=u32::MAX ' if name in poison else '')+'{crate::export_note("NAME");}').replace('NAME',name)+source[pos:]
    source+='''
thread_local! {
    static EXPECT: std::cell::Cell<&'static str> = const { std::cell::Cell::new("") };
}
fn corrupt(name:&str)->bool{
    EXPECT.get()==name && std::env::var_os("FORMA_EXPORT_POISON").is_some()
}
pub fn expect_export(name:&'static str){ EXPECT.set(name) }
fn export_note(name:&str){ if EXPECT.get()==name {EXPECT.set("")} }
pub fn export_returned()->bool {EXPECT.get().is_empty()}
'''
    c.write(path,source)
    return trace


# Public path, arguments and a required successful return inside that entry.
CALLS={
    'dtcg':('export','&fold,&v','pretty'),
    'is_own':('export','&doc','context_map'),
    'digest':('export','&doc','metadata'),
    'reimport':('export','&doc,&[],src,&v','choose'),
    'reimport_against':('export','&doc,Some(&doc),&[],src,&v','choose'),
    'own_digest':('','src,&v','own_digest'),
    'marks_of':('import','src,&[f::Op::SetDial{name:"accent".into(),value:"red".into()}],&v','marks_of')
}
HEADER=r'''
use exact_forma as f;
fn main(){
    let src="forma t\n\ntheme\n  x = #fff\n";
    let v=f::Vocab::default();
    let fold=f::check(src,&v).unwrap();
    let doc=f::export::dtcg(&fold,&v).unwrap();
    let entry=std::env::args().nth(1).unwrap();
'''


def driver(entries, integrated, skip=None):
    body=HEADER+'    let answer=match entry.as_str(){\n'
    for name in entries:
        module,args,required=CALLS[name]
        abi='forma_import_marks_of' if name=='marks_of' else 'forma_export_'+required
        api='::'.join(filter(None,('f',module,name)))
        body+='        "'+name+'"=>{\n'
        if integrated:
            body+='            laser_forma::expect_export("'+abi+'");\n'
        if name==skip:
            body+='            std::io::read_to_string(std::io::stdin()).unwrap()\n'
        else:
            body+='            format!("{:?}",'+api+'('+args+'))\n'
        body+='        },\n'
    body+=r'''        "bad_baseline"=>format!("{:?}",f::export::reimport_against(&doc,Some("{"),&[],src,&v)),
'''
    body+='        _=>unreachable!(),\n    };\n    print!("{answer}");\n'
    if integrated:
        body+='    if !laser_forma::export_returned() {eprintln!("missing K return for {entry}");std::process::exit(1)}\n'
    return body+'}\n'


def controls(stock, target, trace):
    src=target/'forma/src'
    paths=sorted([*src.glob('export*.rs'),*(src/'export').glob('*.rs')])
    texts=[p.read_text().split('#[cfg(test)]')[0] for p in paths]
    public=sorted(re.findall(r'^pub fn (\w+)\(', '\n'.join(texts),re.M))
    assert public==sorted(CALLS),public
    direct=set(re.findall(r'\b(?:k|laser_forma)::(\w+)\(', '\n'.join(texts))) & set(exports())
    suite={p.name for p in trace.iterdir()}
    assert suite <= direct, suite-direct
    assert len(paths)==6
    assert not any(re.search(r'derive\([^)]*(?:Serialize|Deserialize)|serde_json::from_str',s) for s in texts)
    for folder in (stock,target):
        args=[]
        for skip in ([None]+public if folder==target else [None]):
            name='export_control'+('_'+skip if skip else '')
            c.write(folder/('forma/examples/'+name+'.rs'),driver(public,folder==target,skip))
            args+=['--example',name]
        c.cargo(folder,'build','-p','exact-forma',*args,env={'FORMA_ABI':str(c.abi)})
    base=c.target_dir/'release/examples/export_control'
    test=c.target_dir/'integrated/release/examples/export_control'
    rejected=[]
    changed=[]
    env={'FORMA_EXPORT_TRACE':str(trace)}
    for name in public:
        expected=c.run(base,name)
        assert expected and c.run(test,name,env=env)==expected,name
        fault=test.with_name(test.name+'_'+name)
        p=subprocess.run([fault,name],text=True,input=expected,capture_output=True)
        assert p.stdout==expected and p.returncode!=0 and 'missing K return for '+name in p.stderr,(name,p)
        rejected.append(name)
        altered=c.run(test,name,env={'FORMA_EXPORT_POISON':'1'})
        assert altered and altered!=expected,('K answer discarded',name)
        changed.append(name)
    invalid='bad_baseline'
    assert c.run(base,invalid)==c.run(test,invalid,env=env)
    actual={p.name for p in trace.iterdir() if p.read_bytes()==b'returned'}
    print('Final ABI returns',len(actual),'missing',sorted(direct-actual),flush=True)
    assert actual==direct,(actual-direct,direct-actual)
    c.stage['runtime']=dict(abi=exports(),direct=sorted(direct),suite=sorted(suite),returned=sorted(actual))
    c.stage['stock_answer_controls']=dict(entries=public,refused=rejected,changed_by_k=changed)
    print('Stock answer controls refused',len(rejected),'of',len(public),flush=True)

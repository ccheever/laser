"""Call every stock declaration at representative values, retaining its actual output."""
import re,shutil
def prepare(r,s):
    for name in ['refusal','cause']:
        shutil.copy(r/'src'/(name+'.rs'),s)
    rows=re.findall(r'^    (\w+)\((.*?)\) = "E(\d+)":', (r/'src/refusal.rs').read_text(),re.M)
    out=[]
    for name,params,code in rows:
        args=[]
        for item in params.split(', '):
            if not item: continue
            ty=item.split(': ')[1]
            v=['171','4','7'][len(args)]
            args.append({'String':'"Ray".into()', 'Fragment':'refusal::frame_messages().0',
                        "&'static str":'"Ray"'}.get(ty,v))
        out.append(f'    sample("{name}",refusal::{name}({",".join(args)}));')
    assert len(out)==119
    (s/'declarations.rs').write_text('fn declarations(){\n'+'\n'.join(out)+'\n}\n')
    tests=(r/'tests/refusals.rs').read_text()
    integers=tests[tests.index('fn integers()'):].split('\n}')[0]+'\n}\n'
    (s/'integers.rs').write_text(integers)
    rule=(r/'src/rule.rs').read_text()
    args=(r/'tests/history.rs').read_text()
    start=args.rindex('#[derive',0,args.index('pub(crate) struct Args'))
    args=args[start:args.index('\n}',start)+2]
    pause=rule[rule.index('fn pause_only('):].split('\n}')[0]+'\n}\n'
    (s/'original_pause.rs').write_text(args+'\n'+pause)
    driver=(r/'tests/rollback_refusal.rs').read_text()
    (s/'original_driver.rs').write_text(driver[driver.index('#[derive'):driver.index('fn atomic(')])
    source=(r/'src/search.rs').read_text()
    (s/'changed.rs').write_text(source[source.index('pub(crate) fn changed_frames('):])
    original=rule[rule.index('#[derive'):rule.index('impl Recorder {')]
    take=rule[rule.index('    pub(crate) fn take('):rule.index('/// A capsule that supplies')]
    (s/'original_rule.rs').write_text(original+'\nimpl Cursor {\n'+take)
    history=(r/'src/history.rs').read_text()
    (s/'original_archive.rs').write_text(history[history.index('fn invalid('):])
    test=(r/'tests/round.rs').read_text()
    stem=test[test.index('    let record = |extra:'):test.index('    assert!(crate::history::decoded')]
    (s/'round_chunk.rs').write_text('fn fixture(extra:&[u8],tail:&[u8],tag:u16)->Vec<u8>{\n'+stem+'chunk(record(extra,tag),tail)\n}\n')
    replay=(r/'src/replay.rs').read_text()
    helpers=replay[replay.index('    type At<'):replay.index('    let saved = Inputs::read')]
    mutate=replay[replay.index('    fn mutate(shape:'):replay.index("    /// A fixture's bytes.")]
    (s/'original_same.rs').write_text(helpers+'\n'+mutate)
    # Evaluate the original macro under both cfg selections without
    # enabling cfg(test) for unrelated modules in the harvest driver.
    lib=(r/'src/lib.rs').read_text()
    enum=(r/'tests/faults.rs').read_text()
    names=re.findall(r'^    (\w+),$',enum,re.M)
    body=lib[lib.index('macro_rules! fault'):lib.index('pub(crate) use fault;')]
    test=body.replace('#[cfg(test)]','').replace('#[cfg(not(test))]','#[cfg(any())]')
    lines=[enum,'struct Choice { fault: Fault }','fn faults(){', test]
    for a,b in zip(names,names[1:]+names[:1]):
        lines.append(f'let c=Choice{{fault:Fault::{a}}};')
        for want in (a,b):
            lines.append(f'vector("fault",&[1,c.fault as u8,Fault::{want} as u8,fault!(c,{want}) as u8]);')
    lines+=[body,'vector("fault",&[0,0,0,fault!(c,None) as u8]);','}']
    (s/'fault.rs').write_text('\n'.join(lines))
    with (s/'cases.rs').open('a') as f:
        f.write('''
pub fn extra_tag(bytes:&[u8],tag:u16,required:bool)->Vec<u8>{
    let mut p=parts(bytes);
    p.push((tag,required,vec![]));
    sealed(&p)
}
''')
    with (s/'cases.rs').open('a') as f:
        f.write('''
pub fn boundary_parts(bytes:&[u8])->Vec<Vec<u8>>{
    let p=parts(bytes);
    let mut v=Vec::new();
    for tag in [5,6,8,9,10,11,13,20,23,24,25] {
        for n in [7,9] {
            let mut q=p.clone();
            q.iter_mut().find(|x| x.0==tag).unwrap().2.resize(n,0);
            v.push(sealed(&q));
        }
    }
    let mut later=p.clone();
    later.iter_mut().find(|x| x.0==20).unwrap().2=1u64.to_le_bytes().to_vec();
    v.push(sealed(&later));
    let mut missing=p.clone();
    missing.iter_mut().find(|x| x.0==9).unwrap().2=2u64.to_le_bytes().to_vec();
    v.push(sealed(&missing));
    let mut duplicate=p.clone();
    let i=p.iter().position(|x|x.0==21).unwrap();
    duplicate.insert(i,p[i].clone());
    v.push(sealed(&duplicate));
    v
}
''')

"""Instrument a disposable oracle copy at the Rust module boundaries."""
import collections, json, os, re, shutil, subprocess
from pathlib import Path as P

def collect(work,stage,run):
    from integrate import focus, offline, expected_cases
    rust=P(os.environ['RUST_TREE'])
    tree=work/'linked'
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    src=tree/'web/src'
    orig=rust/'web/src'
    shutil.copy(rust/'web/build.rs',tree/'web/build.rs')
    shutil.copy('oracle/capture.rs',src/'draw_capture.rs')
    shutil.copy('oracle/adapter/wire.rs',src/'draw_wire.rs')
    (src/'lib.rs').write_text((orig/'lib.rs').read_text()+'\nmod draw_capture;\nmod draw_wire;\n')
    def wrap(file,signature,name,body):
        source=(orig/file).read_text()
        assert source.count(signature)==1
        into=signature+'\n        use crate::draw_capture::{save,hex};\n'+body+'\n    }\n'+signature.replace('fn '+name+'(', 'fn original_'+name+'(')
        (src/file).write_text(source.replace(signature,into))
    wrap('drawing_layout.rs','fn read(args: &[SurfaceType]) -> Result<Self, String> {','read',r'''
        let result=Self::original_read(args);
        let wire=hex(&crate::draw_wire::wire(args));
        let (code,data,size,mask)=match &result {
            Ok(layout)=>{
                let mut set=BTreeSet::new();
                layout.writers(&mut set);
                let mask=set.iter().fold(0, |bits,k| bits | (1u32<<(*k as u32)));
                (0,layout.descriptor(),layout.fixed_input_bytes(),mask)
            },
            Err(msg)=>(5,msg.clone(),0,0),
        };
        let data=hex(data.as_bytes());
        save(format!("layout\t0\t{wire}\t0\t{code}\t{data}\t{size}\t{mask}"));
        result''')
    wrap('drawing_module.rs','fn check(bytes: &[u8], pages: u64, layout: &Layout) -> Result<Module, String> {','check',r'''
        let result=original_check(bytes,pages,layout);
        let (code,data,pixels)=match &result {
            Ok(m)=>(0,hex(&m.bytes),m.pixels as u8),
            Err(msg)=>(5,hex(msg.as_bytes()),0)
        };
        let descriptor=hex(&serde_json::to_vec(layout).unwrap());
        save(format!("module\t{pages}\t{}\t{descriptor}\t{code}\t{data}\t{pixels}",hex(bytes)));
        result''')
    wrap('drawing.rs','fn turn(source: &str, runtime: Option<(&str, bool)>) -> Result<String, String> {','turn',r'''
        let result=original_turn(source,runtime);
        let (code,msg)=match &result { Ok(s)=>(0,s),Err(e)=>(5,e) };
        let (script,viewport)=runtime.unwrap_or_default();
        let mode=runtime.is_some() as u8 + viewport as u8;
        save(format!("turn\t{mode}\t{}\t{}\t{code}\t{}",hex(source.as_bytes()),hex(script.as_bytes()),hex(msg.as_bytes())));
        result''')
    path=work/'captured.tsv'
    path.unlink(missing_ok=True)
    env=dict(os.environ,DRAW_CAPTURE=str(path),RUST_TEST_THREADS='2',
             EXACT_CALTRAIN_SITE=str(work/'stock-site'),EXACT_COMMIT_WINDOWS_DRAWING=str(work/'stock-window'),
             NODE_OPTIONS='--require="'+str(P('oracle/tempdir.cjs').resolve())+'"')
    data=run(*offline(),'cargo','test','--offline','--locked','--no-fail-fast','-p','exact-static-web',
             *focus(),cwd=tree,env=env)
    passed=sum(map(int,re.findall(r'(?m)^test result: ok\. (\d+) passed',data)))
    assert passed==len(expected_cases())+1, (passed,data[-1800:])
    rows=[line.split('\t') for line in path.read_text().splitlines()]
    names={row[6]:row[3] for row in rows if row[1]=='layout' and row[5]=='0'}
    seen=collections.defaultdict(collections.Counter)
    unique=set()
    for row in rows:
        case,kind=row[:2]
        seen[case][kind]+=1
        if kind=='module':
            row[4]=names[row[4]]
        unique.add('\t'.join(row[1:]))
    stage.update(passed=passed,observed=dict(sorted(seen.items())),calls=len(rows),unique=len(unique))
    (work/'test-cases.tsv').write_text('\n'.join(sorted(unique))+'\n')
    missing={name.replace('drawing::hooks::','drawing::') for name in expected_cases()}-set(seen)
    assert not missing, sorted(missing)
    print('Rust calls',len(rows),'unique',len(unique),'cases',len(seen),flush=True)
    (src/'draw_capture.rs').unlink()
    return sorted(unique)

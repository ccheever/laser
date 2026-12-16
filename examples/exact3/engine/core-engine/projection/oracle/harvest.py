from pathlib import Path as P
import os, shutil, subprocess, re

flags='--cfg exact_native --cfg exact_typography --cfg exact_canvas_images --cfg exact_vectors'
env=dict(os.environ,RUSTFLAGS=flags,CARGO_PROFILE_TEST_DEBUG='0',RUST_TEST_THREADS='1',LEAN_NUM_THREADS='2')
work=P(env['TMPDIR'])
tree=work/'tree'
original=P(env['RUST_TREE'])
package=tree/'engine/core-engine'
src=package/'src'

def prepare():
    if not tree.exists():
        shutil.copytree(original,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target','.lake'))
    for name in ['Cargo.lock','engine/core-engine/Cargo.toml','engine/core-engine/build.rs',
                 'engine/core-engine/src/routing.rs','engine/core-engine/src/native.rs','engine/core-engine/src/publish.rs',
                 'engine/core-engine/src/state.rs','engine/core-engine/src/publication.rs','engine/core-engine/src/image_sizes.rs',
                 'engine/core-engine/src/publication/structure.rs']:
        shutil.copy(original/name,tree/name)

def cargo(name,*args):
    cmd=['cargo','test','--offline','--locked','-p',*args]
    path=work/(name+'.log')
    print(name,*cmd,flush=True)
    with path.open('w') as log:
        r=subprocess.run(cmd,env=env,cwd=tree,stdout=log,stderr=subprocess.STDOUT)
    text=path.read_text()
    if r.returncode:
        print(text[-2200:],flush=True)
    return dict(command=' '.join(cmd),exit=r.returncode,
                passed=sum(map(int,re.findall(r'test result: .*? (\d+) passed;',text))),
                ignored=sum(map(int,re.findall(r'; (\d+) ignored;',text))))

def trace():
    prepare()
    for name in ['image','flags','splice','change','walk']:
        env['CE_'+name.upper()]=str(work/name)
        (work/name).write_text('')
    path=src/'image_sizes.rs'
    code=path.read_text()
    start=code.index('    fn apply_image_sizes(')
    end=code.index('{',start)+1
    wrap=code[start:end]+'''
        let (words, bytes, _) = self.projection_loan(scene_session,scene_revision,scene_generation,sizes,check_primary_snapshot);
        let mut actual=Vec::<u64>::new();
        let verdict = self.original_apply(scene_session,scene_revision,scene_generation,sizes,check_primary_snapshot,&mut actual);
        use std::io::Write as _;
        let mut f = std::fs::OpenOptions::new().append(true).open(std::env::var("CE_IMAGE").unwrap()).unwrap();
        writeln!(f,"[{:?},{:?},{},{:?}]",words,bytes,verdict as u32,actual).unwrap();
        verdict
    }
'''
    path.write_text(code[:start]+P('oracle/adapter/loans.rs').read_text()+wrap+code[start:].replace('fn apply_image_sizes(', 'fn original_apply(',1)
        .replace('check_primary_snapshot: bool,','check_primary_snapshot: bool, actual: &mut Vec<u64>,',1)
        .replace('        self.record(\n            Cause::Event(Event::Observed {','''
        actual.extend([updates.len() as u64,record.session,record.revision,record.generation as u64,
            record.node as u64,record.node_generation as u64,record.kind as u64,record.phase as u64]);
        for (_,node,g,size) in &updates {
            actual.extend([*node as u64,*g as u64,size.map_or(0,|(w,h)|(w.to_bits() as u64)|((h.to_bits() as u64)<<32))]);
        }
        self.record(
            Cause::Event(Event::Observed {''',1))
    path=src/'publication.rs'
    code=path.read_text()
    at=code.index('        #[cfg(exact_native)]\n        let (flags, preview)')
    path.write_text(code[:at]+P('oracle/adapter/flags.rs').read_text()+'''
        {
            use std::io::Write as _;
            let mut f=std::fs::OpenOptions::new().append(true).open(std::env::var("CE_FLAGS").unwrap()).unwrap();
            writeln!(f,"[{:?},{}]",facts,flags).unwrap();
        }
'''+code[at:])
    code=path.read_text()
    at=code.index('        for record in numbers.walk')
    code=code[:at]+"""
        let (packet,children,roots,_)=projection_inputs(&reader,&self.roots,!entries.rows.is_empty())?;
        let mut observed=Vec::<u32>::new();
"""+code[at:]
    code=code.replace('            let host = record.map_err(fault)?;',"""
            let host = record.map_err(fault)?;
            let index=packet.chunks_exact(6).position(|r|r[0]==ce_slot_bits(host.row.id)).unwrap();
            observed.extend([index as u32,host.node,host.outlet.unwrap_or(0)]);
""",1)
    at=code.index("        if self.back_guards && !tables.sides.entries.is_empty()")
    path.write_text(code[:at]+"""
        {
            use std::io::Write as _;
            let mut f=std::fs::OpenOptions::new().append(true).open(std::env::var("CE_WALK").unwrap()).unwrap();
            writeln!(f,"[{:?},{:?},{:?},{},{:?}]",packet,children,roots,!entries.rows.is_empty(),observed).unwrap();
        }
"""+code[at:]+'\n'+P('oracle/adapter/reader.rs').read_text())
    path=src/'publication/structure.rs'
    path.write_text(path.read_text().replace('    fn new(at:',P('oracle/splice.rs').read_text()+'    fn original_new(at:',1)
                    .replace('    fn ordered_items(',P('oracle/change.rs').read_text()+'    fn original_ordered_items(',1))
    with path.open('a') as f:
        f.write('\n#[cfg(test)] mod projection_oracle { use super::*;\n'+P('oracle/order.rs').read_text()+'''
        #[test] fn compare_order(){assert_eq!(cases(),include_str!("projection_order.jsonl"));}
        }
''')
    shutil.copy('oracle/order.jsonl',path.parent/'projection_order.jsonl')
    extra=package/'tests/projection_extra.rs'
    extra.write_text((package/'tests/wave2_image_sizes.rs').read_text().split('#[test]')[0]+P('oracle/extra.rs').read_text())
    results=[]
    for case in ['native_views','wave2_image_sizes','projection_extra']:
        result=cargo('trace_'+case,'exact-core-engine','--test',case)
        results.append(result)
        if not result['exit']: assert result['passed']>0
    extra.unlink()
    results.append(cargo('trace_order','exact-core-engine','--lib','publication::structure'))
    return results

if __name__=='__main__':
    print(trace())

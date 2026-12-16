"""Compile the pinned functions verbatim alongside the adapter under test."""
import os
import re
from pathlib import Path
import subprocess as sp
from responses import instrument, refused

src = Path(os.environ.get('RUST_TREE','.'))/'semantics/difftest/src'

def shrink(build, rounds):
    exposed = '''
pub fn ranges(events:&[Event])->Vec<std::ops::Range<usize>> {groups(events)}
pub fn normalized(p:&Plan,c:&mut Case)->(Vec<String>,Vec<usize>) {normalize(p,c)}
'''
    for name,file in [('original',src/'shrink.rs'),('adapted',Path('oracle/adapter.rs'))]:
        body=file.read_text().split('#[cfg(test)]\nmod tests {')[0]
        if name=='adapted':
            bypass = {'groups':'vec![]','run':'Err("skipped".into())',
                      'runner':'Shrunk{case:case.clone(),observation:vec![],kept:vec![],candidates:0}',
                      'divergence':'Ok((case.clone(),0))','normalize':'(vec![],vec![])'}
            for i,(entry,early) in enumerate(bypass.items()):
                branch=' if crate::SKIP.get()==Some(&'+str(i)+') { return '+early+'; }'
                body,n=re.subn(r'\bfn '+entry+r'\b[^{]*\{',lambda m:m.group()+branch,body)
                assert n==1
        (build/f'{name}.rs').write_text(body+exposed)
    (build/'main.rs').write_text(Path('oracle/shrink.rs').read_text()+'''
mod original;
mod adapted;
#[allow(unused_imports)] mod bindings {include!("abi/shrink.rs");}
use bindings::ffi as dt_ffi;
''')
    instrument(build,len(bypass))
    sp.run(['rustc','--edition=2021','-O','--cfg','test','-Adead_code',build/'main.rs',
            '-L',build,'-l','static=shrink','-o',build/'shrink'],check=True)
    result = sp.run([build/'shrink',str(rounds)],check=True,stdout=sp.PIPE,stderr=sp.PIPE)
    for i,entry in enumerate(bypass):
        fault=sp.run([build/'shrink','15',str(i)],capture_output=True)
        refused(fault,entry,build)
    return result.stdout,dict(jobs=rounds,attempts=int(result.stderr.split()[4]),bypasses=list(bypass),reply_controls=list(bypass),rust_substitutions=list(bypass))

def compare(build,rounds):
    lib=(src/'lib.rs').read_text()
    obs=(src/'observe.rs').read_text()
    def block(start,end):
        first=lib.index(start)
        return lib[first:lib.index(end,first)]
    body=(block('#[derive(Debug, Clone)]\npub enum Verdict','/// A case and its verdict')+
          block('pub fn seed_of','/// A case run on')+
          block('const BOUNDS:', '/// Classify the runner')+
          block('fn refusal_parts(', '/// Check a corpus case'))
    expose = ['compare','chunks','strip_lifted_component_lines']
    for name in expose:
        body=body.replace('fn '+name+'(', 'pub fn '+name+'(')
    (build/'original.rs').write_text('use crate::observe;\n'+body)
    body=Path('oracle/verdict.rs').read_text()
    for name in expose:
        body=body.replace('fn '+name+'(', 'pub fn '+name+'(')
    bypass={'seed_of':'0','strip_lifted_component_lines':'vec![]','chunks':'vec![]',
            'omitted_at':'false','dt_flat':'vec![]','compare':'Verdict::Agree'}
    for i,(name,answer) in enumerate(bypass.items()):
        branch=' if crate::SKIP.get()==Some(&'+str(i)+') {return '+answer+';}'
        body,n=re.subn(r'\bfn '+name+r'\b[^{]*\{',lambda m:m.group()+branch,body)
        assert n==1
    (build/'adapted.rs').write_text('use crate::{dt_ffi,Verdict};\n'+body)
    constants=re.findall(r'^pub const (?:MODULE_MOVED|OMITTED_COMMIT):.*$',obs,re.M)
    assert len(constants)==2
    tests=lib[lib.index('    fn lines(v:'):].rsplit('}',1)[0]
    run=re.findall(r'#\[test\]\s+fn (\w+)\(',tests)
    assert run
    (build/'main.rs').write_text(Path('oracle/compare.rs').read_text()+'''
mod original;
mod adapted;
#[allow(unused_imports)] mod bindings {include!("abi/compare.rs");}
use bindings::ffi as dt_ffi;
mod observe {'''+'\n'.join(constants)+'''}
mod examples {
use super::*;
use original::omitted_at;
'''+tests.replace('#[test]','')+'pub fn run(){'+''.join(name+'();' for name in run)+'}}')
    instrument(build,len(bypass))
    sp.run(['rustc','--edition=2021','-O','-Adead_code',build/'main.rs','-L',build,
            '-l','static=compare','-o',build/'compare'],check=True)
    r=sp.run([build/'compare',str(rounds)],stdout=sp.PIPE,stderr=sp.PIPE)
    if r.returncode:
        raise RuntimeError(r.stderr.decode()[-1500:])
    for i,entry in enumerate(bypass):
        fault=sp.run([build/'compare','15',str(i)],capture_output=True)
        refused(fault,entry,build)
    return r.stdout,dict(pairs=rounds,seeds=rounds,projections=rounds,tests=run,
                         captured=int(r.stderr.split()[-1]),bypasses=list(bypass),reply_controls=list(bypass),rust_substitutions=list(bypass))

def property_corpus(build,rounds):
    body=(src/'property_corpus.rs').read_text().replace('fn directive(', 'pub fn directive(')
    (build/'original.rs').write_text(body)
    body=Path('oracle/sidecar_adapter.rs').read_text()
    bypass={'companion':'None','load':'Ok(None)','cases':'Ok(None)',
            'check':'Ok(())','directive':'vec![]'}
    for i,(name,answer) in enumerate(bypass.items()):
        branch=' if crate::SKIP.get()==Some(&'+str(i)+') {return '+answer+';}'
        body,n=re.subn(r'\bfn '+name+r'\b[^{]*\{',lambda m:m.group()+branch,body)
        assert n==1
    for name in ['companion','directive','value']:
        body=body.replace('fn '+name+'(', 'pub fn '+name+'(')
    (build/'adapted.rs').write_text(body)
    pack=Path('oracle/verdict.rs').read_text()
    (build/'main.rs').write_text(Path('oracle/property_corpus.rs').read_text()+
                                 pack[pack.index('fn dt_pack'):pack.index('fn strip_lifted')])
    instrument(build,len(bypass))
    sp.run(['rustc','--edition=2021','-O','-Adead_code',build/'main.rs','-L',build,
            '-l','static=property_corpus','-o',build/'sidecar'],check=True)
    r=sp.run([build/'sidecar',str(rounds)],cwd=build,capture_output=True)
    if r.returncode:
        raise RuntimeError(r.stderr.decode()[-1500:])
    for i,entry in enumerate(bypass):
        fault=sp.run([build/'sidecar','20',str(i)],cwd=build,capture_output=True)
        refused(fault,entry,build)
    return r.stdout,dict(paths=rounds,directives=rounds,workflow_pairs=rounds,bypasses=list(bypass),reply_controls=list(bypass),rust_substitutions=list(bypass))

def gate(build,rounds):
    (build/'dt_directory.rs').write_text(Path('oracle/directory.rs').read_text())
    import json
    manifest=(src/'gate.rs').read_text()
    def block(start,end):
        lo=manifest.index(start)
        return manifest[lo:manifest.index(end,lo)]
    head='use crate::leanrun;\nuse std::path::Path;\n'+block('const REFRESH:', 'fn record_path(')
    mode=('fn mode(args:&[String])->Result<(bool,bool),String>{\n'+
          block('    let (derive, refresh) = match args','    let scripts = scripts()?;')+'Ok((derive,refresh))\n}\n')
    body=(head+'use sha2::{Digest,Sha256};\n'+mode+block('const PROGRAMS:', 'const REFRESH:')+
          block('fn hash(', 'fn lines(')+block('fn read_record(', 'fn decode_record(')+
          block('fn verify_derivation(', '#[cfg(test)]'))
    (build/'original.rs').write_text(body.replace('const PROGRAMS:', 'pub const PROGRAMS:').replace('\nfn ','\npub fn '))
    body=head+block('fn read_record(', 'fn check_checksum(')+Path('oracle/gate_adapter.rs').read_text()
    body+='''
fn wide_check(){
    use sha2::{Digest,Sha256};
    let mut rust=Sha256::new();
    let mut gate=GateDigest::new();
    let mut chunk=vec![0u8;GATE_LOAN];
    let mut count=0u64;
    for i in 0..65537u32 {
        chunk[..4].copy_from_slice(&i.to_le_bytes());
        rust.update(&chunk);
        gate.absorb(&chunk,GATE_LOAN);
        count+=chunk.len() as u64;
    }
    assert!(count>u32::MAX as u64);
    assert_eq!(gate.total,count);
    let actual=gate.seal(false);
    assert_eq!(actual,format!("{:x}",rust.finalize()).as_bytes());
    eprintln!("wide {count} {}",String::from_utf8(actual).unwrap());
}
'''
    bypass={'mode':'Ok((false,false))','programs':'vec![]','hash':'String::new()','digest':'vec![]',
            'order':'vec![]','frame':'()','inputs':'Ok(String::new())','check_checksum':'Ok(())',
            'publish':'Ok(())','write_record':'Ok(())','verify_derivation':'Ok(())',
            'streamed':'vec![]','header':'vec![]','same':'false','absorb':'()','seal':'vec![]'}
    for i,(name,answer) in enumerate(bypass.items()):
        branch=' if crate::SKIP.get()==Some(&'+str(i)+') {return '+answer+';}'
        body,n=re.subn(r'\bfn '+name+r'\b[^{]*\{',lambda m:m.group()+branch,body)
        assert n==1
    (build/'adapted.rs').write_text(body.replace('\nfn ','\npub fn '))
    pack=Path('oracle/verdict.rs').read_text()
    (build/'main.rs').write_text(Path('oracle/gate.rs').read_text()+
                                 pack[pack.index('fn dt_pack'):pack.index('fn strip_lifted')])
    artifacts=sp.check_output(['cargo','build','--offline','--locked','--profile','host-dev',
                               '--message-format','json','-p','sha2@0.10.9'],cwd=os.environ['RUST_TREE'])
    libs=[Path(f) for record in map(json.loads,artifacts.splitlines()) if record['reason']=='compiler-artifact'
          for f in record['filenames'] if f.endswith('.rlib')]
    sha,=[lib for lib in libs if lib.name.startswith('libsha2')]
    flags=[arg for d in sorted(set(lib.parent for lib in libs)) for arg in ['-L',f'dependency={d}']]
    instrument(build,len(bypass))
    sp.run(['rustc','--edition=2021','-O','-Cpanic=abort','-Adead_code',build/'main.rs',*flags,'--extern',f'sha2={sha}',
            '-L',build,'-l','static=gate','-o',build/'gates'],check=True)
    r=sp.run([build/'gates',str(rounds)],cwd=build,capture_output=True)
    if r.returncode:
        raise RuntimeError(r.stderr.decode()[-1500:])
    for i,entry in enumerate(bypass):
        fault=sp.run([build/'gates','8',str(i)],cwd=build,capture_output=True)
        refused(fault,entry,build)
    wide=re.search(r'^wide (\d+) ([0-9a-f]{64})$',r.stderr.decode(),re.M)
    assert wide and int(wide[1])>2**32
    return r.stdout,dict(wide_bytes=int(wide[1]),wide_sha256=wide[2],hashes=rounds,streamed_hashes=rounds,headers=rounds,equalities=rounds,frames=rounds,orders=rounds,bypasses=list(bypass),reply_controls=list(bypass),rust_substitutions=list(bypass),
                         inputs=r.stderr.decode().split()[-1])

def batch(build,rounds):
    manifest=(src/'lib.rs').read_text()
    head='use crate::*;\n'
    stock=manifest[manifest.index('pub fn compile('):manifest.index('/// Where generated modules')]
    stock+=manifest[manifest.index('pub fn check('):manifest.index('/// A copy of a Lean case')]
    (build/'original.rs').write_text(head+stock)
    body=Path('oracle/batch_adapter.rs').read_text().replace('fn dt_label(', 'pub fn dt_label(')
    bypass={'dt_label':'String::new()','compile':'Err("skipped".into())',
            'prepare':'Err(Verdict::Agree)','check':'Ok(vec![])',
            'dt_publish':'Outcome{case:case.clone(),observations:None,verdict:Verdict::Agree}',
            'dt_batch_bounds':'0..0','dt_workers':'vec![]'}
    for i,(name,answer) in enumerate(bypass.items()):
        branch=' if crate::SKIP.get()==Some(&'+str(i)+') {return '+answer+';}'
        body,n=re.subn(r'\bfn '+name+r'\b[^{]*\{',lambda m:m.group()+branch,body)
        assert n==1
    (build/'adapted.rs').write_text(head+body)
    (build/'main.rs').write_text(Path('oracle/batch.rs').read_text())
    instrument(build,len(bypass))
    sp.run(['rustc','--edition=2021','-O','-Adead_code',build/'main.rs','-L',build,
            '-l','static=batch','-o',build/'batches'],check=True)
    env=dict(os.environ,DIFFTEST_JOBS='2')
    r=sp.run([build/'batches',str(rounds)],cwd=build,capture_output=True,env=env)
    if r.returncode:
        raise RuntimeError(r.stderr.decode()[-1500:])
    for i,entry in enumerate(bypass):
        fault=sp.run([build/'batches','12',str(i)],cwd=build,capture_output=True,env=env)
        refused(fault,entry,build)
    return r.stdout,dict(plans=rounds,labels=rounds*2,bypasses=list(bypass),reply_controls=list(bypass),rust_substitutions=list(bypass))

def corpus(build,rounds):
    directory=Path('oracle/directory.rs').read_text()
    manifest=(src/'lib.rs').read_text()
    head='use crate::*;\n'
    def block(start,end):
        lo=manifest.index(start)
        return manifest[lo:manifest.index(end,lo)]
    stock=block('pub fn expectations_on(', '/// Drop chunks')
    (build/'original.rs').write_text(head+stock)
    body=Path('oracle/corpus_adapter.rs').read_text().replace('fn dt_sorted_files','pub fn dt_sorted_files')
    bypass={'corpus':'Ok((vec![],vec![]))','dt_sorted_files':'vec![]','dt_name':'String::new()','expectations_on':'Ok(())','collect':'Ok(())',
            'stored_variant':'s.clone()','stored_variants':'vec![]',
            'prerendered_variants':'vec![]',
            'explore':'Scripted{case:Default::default(),items:vec![],delivery:0}'}
    for i,(name,answer) in enumerate(bypass.items()):
        branch=' if crate::SKIP.get()==Some(&'+str(i)+') {return '+answer+';}'
        body,n=re.subn(r'\bfn '+name+r'\b[^{]*\{',lambda m:m.group()+branch,body)
        assert n==1
    branch=' if crate::SKIP.get()==Some(&'+str(len(bypass))+') {return Ok(());}'
    directory,n=re.subn(r'\bfn walk\b[^{]*\{',lambda m:m.group()+branch,directory)
    assert n==1
    bypass['walk']='Ok(())'
    (build/'dt_directory.rs').write_text(directory)
    (build/'adapted.rs').write_text(head+body)
    pack=Path('oracle/verdict.rs').read_text()
    (build/'main.rs').write_text(Path('oracle/corpus.rs').read_text()+
                                 pack[pack.index('fn dt_pack'):pack.index('fn strip_lifted')]+
                                 block('fn chunks(', '/// Check a corpus case')+
                                 block('pub fn seed_of(', '/// A case run on'))
    instrument(build,len(bypass))
    sp.run(['rustc','--edition=2021','-O','-Adead_code',build/'main.rs','-L',build,
            '-l','static=corpus','-o',build/'corpus_cases'],check=True)
    r=sp.run([build/'corpus_cases',str(rounds)],cwd=build,capture_output=True)
    if r.returncode:
        raise RuntimeError(r.stderr.decode()[-1500:])
    for i,entry in enumerate(bypass):
        fault=sp.run([build/'corpus_cases','32',str(i)],cwd=build,capture_output=True)
        refused(fault,entry,build)
    return r.stdout,dict(programs=rounds,path_orders=rounds,file_jobs=6,bypasses=list(bypass),reply_controls=list(bypass),rust_substitutions=list(bypass))

def record(build,rounds):
    import json
    manifest=(src/'gate.rs').read_text()
    table=manifest[manifest.index('const PROGRAMS:'):manifest.index('const REFRESH:')]
    body=manifest[manifest.index('        let cases: Vec<_> = scripts'):manifest.index('        if refresh {')]
    stock='''
fn stock(scripts:&[Scripted],prepared:&[Prepared],observations:&[Vec<String>],digest:&str)->Result<String,String>{
    let prepared=prepared.to_vec();
    let observations=observations.to_vec();
'''+body+'    Ok(bytes)\n}\n'
    inputs=Path('oracle/record.rs').read_text()
    adapter=Path('oracle/record_adapter.rs').read_text()
    # Selecting serde_json directly enables preserve_order. Resolve the
    # identical target features through a small pinned workspace dependency
    # to avoid rebuilding the entire runner against the second source root.
    artifacts=sp.check_output(['cargo','build','--offline','--locked','--profile','host-dev',
                               '--message-format','json','-p','exact-grants','--lib',
                               '--features','serde_json/raw_value',
                               '--target-dir',Path(os.environ['CARGO_TARGET_DIR'])/'dt/serde'],
                              cwd=os.environ['RUST_TREE'])
    built=[r for r in map(json.loads,artifacts.splitlines()) if r['reason']=='compiler-artifact']
    libs=[Path(f) for r in built for f in r['filenames'] if f.endswith('.rlib')]
    serde,=[Path(f) for r in built if r['target']['name']=='serde_json'
            and set(r['features'])=={'default','raw_value','std'} for f in r['filenames'] if f.endswith('.rlib')]
    flags=[arg for d in sorted(set(lib.parent for lib in libs)) for arg in ['-L',f'dependency={d}']]
    adapter=adapter.replace('    let mut text=', '    if std::env::args().nth(2).is_some(){return Ok(String::new())}\n    let mut text=',1)
    source=inputs+table+stock+adapter
    bypass=['dt_encode']
    (build/'main.rs').write_text(source)
    instrument(build,len(bypass))
    sp.run(['rustc','--edition=2021','-O','-Cpanic=abort','-Adead_code',build/'main.rs',*flags,'--extern',f'serde_json={serde}',
            '-L',build,'-l','static=record','-o',build/'records'],check=True)
    r=sp.run([build/'records',str(rounds)],cwd=build,capture_output=True)
    if r.returncode:
        raise RuntimeError(r.stderr.decode()[-1500:])
    cases,size=map(int,r.stderr.split())
    fault=sp.run([build/'records','8','skip'],cwd=build,capture_output=True)
    refused(fault,'dt_encode',build)
    return r.stdout,dict(encodings=rounds,streamed_encodings=rounds,zip_shapes=27,chunk_bytes=1024,cases=cases,bytes=size,bypasses=list(bypass),reply_controls=list(bypass),rust_substitutions=list(bypass))

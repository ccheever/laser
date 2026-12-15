from pathlib import Path
import os, shutil, re, audit
here=Path(__file__).resolve().parent

def stage(tree,work):
    stage=work/'workspace'
    def link(src,dst,skip):
        dst.mkdir(exist_ok=True)
        for f in src.iterdir():
            if f.name not in (skip,'.git','target'):
                if (dst/f.name).is_symlink(): (dst/f.name).unlink()
                (dst/f.name).symlink_to(f)
    link(tree,stage,'contract')
    link(tree/'contract',stage/'contract','lower')
    lower=stage/'contract/lower'
    if lower.exists(): shutil.rmtree(lower)
    shutil.copytree(tree/'contract/lower',lower)
    return stage,lower/'src'

def harvest(tree,work,run,installed=None):
    reference=work/'reference'
    reference.mkdir(exist_ok=True)
    workspace,lower=installed or stage(tree,reference)
    if installed:
        audit.expected(tree,lower)
        with (lower/'svg/hoist.rs').open('a') as f:
            f.write("""
#[cfg(test)]
pub(super) fn graphics_plain(nodes:&[Node],owners:&BTreeSet<u32>)->bool{
    let mut t=Tree::default();
    for n in nodes {t.add(n)}
    cl_ffi::cl_svg_plain(t.text.as_bytes(),&t.rows,&owners.iter().copied().collect::<Vec<_>>()).unwrap()
}
""")
        with (lower/'svg.rs').open('a') as f:f.write('\n'+(here/'adapter/probes.rs').read_text())
    (lower/'graphics_tree.rs').write_text((here/'adapter/tree.rs').read_text())
    shutil.copyfile(here/'adapter/projection.rs',lower/'graphics_projection.rs')
    shutil.copyfile(here/'adapter/catalog.rs',lower/'graphics_catalog.rs')
    raw=(lower.parent/'tests/svg_conditions.rs').read_text().replace('contract_lower::','crate::')
    # Record after the owner-deletion fixture has modified the checked tree.
    raw=re.sub(r'(?m)^( +)(?=(?:match crate::lower_all|let (?:plan|error) = crate::lower\())',
        r'\1super::inspect(&checked.expanded.root.view,&checked.expanded.owners);\n\1',raw)
    assert raw.count('super::inspect')==4
    with (lower/'lib.rs').open('a') as f:
        f.write('\n#[cfg(test)] mod graphics_inputs;\n')
    (lower/'graphics_inputs.rs').write_text((here/'trees.rs').read_text()+'\nmod colors {\n'+(here/'colors.rs').read_text()+(here/'roles.rs').read_text()+'\n}'+'\nmod fixtures {\n'+raw+'\n}\n')
    add_svg(lower,installed)
    log=run('adapter_capture' if installed else 'capture','cargo','test','--offline','--locked','-p','contract-lower','--lib','graphics_','--','--nocapture','--test-threads=1',cwd=workspace)
    return re.findall('VECTOR ([^\n]+)',log)

def integrate(tree,work,run,explore=False):
    from adapter.install import install
    stage_dir,lower=stage(tree,work)
    install(lower)
    fold_service(lower)
    names=audit.bindings(work)
    os.environ.pop('GRAPHICS_SKIP',None)
    os.environ.pop('GRAPHICS_GENERATE',None)
    ffi=work/'libcl_ffi.rlib'
    run('bindings','rustc','--edition=2024','--crate-type=rlib','--crate-name','cl_ffi',
        'bindings.rs','-O','-L','.','-l','static=graphics','-o',ffi)
    args=['-L',f'dependency={work}','--extern',f'cl_ffi={ffi}']
    os.environ.update(CARGO_ENCODED_RUSTFLAGS='\x1f'.join(args),
                      CARGO_ENCODED_RUSTDOCFLAGS='\x1f'.join(args),RUST_TEST_THREADS='2')
    results={}
    # The two complete suites include a real consumer of formats. Also
    # require a separate consumer that calls the graphics ABI at runtime.
    # Keep the full explorer run available independently, including its
    # stock census failures, with the original Cargo exit status.
    packages=['exact-explore-engine'] if explore else ['contract-lower','exact-core-eval','exact-explore-engine']
    for package in packages:
        args=[] if explore or package!='exact-explore-engine' else ['--test','findings']
        label=package+('-findings' if args else '')
        marker=work/(label+'.trace')
        if marker.exists(): shutil.rmtree(marker)
        marker.mkdir()
        os.environ['GRAPHICS_TRACE']=str(marker)
        log=run(label,'cargo','test','--offline','--locked','--no-fail-fast','-p',package,*args,cwd=stage_dir)
        counts=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',log)
        passed,failed,ignored=[sum(map(int,x)) for x in zip(*counts)]
        assert passed and not failed
        if package=='contract-lower':
            tests=re.findall(r'#\[test\]\s+fn (\w+)',(lower.parent/'tests/svg_conditions.rs').read_text())
            assert len(tests)==4 and all('test '+name+' ... ok' in log for name in tests)
        results[label]=dict(passed=passed,failed=failed,ignored=ignored,in_svg=(marker/'cl_svg_in_svg').exists(),calls=sorted(p.name for p in marker.iterdir()))
        assert results[label]['in_svg'],package+' did not call in_svg'
        print(label,results[label],flush=True)
    trace=work/'capture.trace'
    if trace.exists(): shutil.rmtree(trace)
    trace.mkdir()
    os.environ['GRAPHICS_TRACE']=str(trace)
    copied=harvest(tree,work,run,(stage_dir,lower))
    expected=(here/'vectors.jsonl').read_text().splitlines()
    for i,(r,k) in enumerate(zip(expected,copied)):
        assert r==k,(i,r[:320],k[:320])
    assert len(copied)==len(expected)
    results['adapter_vectors']=len(copied)
    results.update(audit.inspect(work,lower,names,expected,run))
    return results

def add_svg(lower,installed):
    adapter=(here/'adapter/lengths.rs').read_text()
    projection=adapter[adapter.index('fn project'):adapter.index('pub(crate) fn check_authored_names')]
    with (lower/'graphics_inputs.rs').open('a') as f:
        f.write('\nmod svg_probes {\n'+projection+(here/'svg.rs').read_text()+'\n}\n')
    with (lower/'svg.rs').open('a') as f:
        f.write('''
#[cfg(test)]
pub(crate) fn graphics_length(n:&str,t:&str)->Result<(),LowerError>{check_length_text(n,t,Span::default())}
#[cfg(test)]
pub(crate) fn graphics_attribute(tag:&str,inside:bool,a:&Attr,f:&dyn Fn(&Attr)->Result<(),LowerError>)->Result<(),LowerError>{
    check_svg_attrs_with(tag,inside,std::slice::from_ref(a),f)
}
''')

    # Give the private methods a real lowering context, with separate
    # output storage. Restore it before the fixture publishes anything.
    path=lower/'lib.rs'
    text=path.read_text().replace('    let lowered = lower_body(','''    #[cfg(test)] {
        let saved=std::mem::replace(&mut l.b,PlanBuilder::new(exact_kernel_style::SCHEMA_DIGEST, compiler_identity()));
        svg::graphics_samples::live(&mut l);
        l.b=saved;
    }
    let lowered = lower_body(''')
    path.write_text(text)
    choices=(here/'adapter/choices.rs').read_text().split('fn check_length(')[0]
    samples=(here/'motion.rs').read_text()
    if installed:
        samples=samples.replace('l.keyframes=prior;', 'super::graphics_audit::compare(l); l.keyframes=prior;')
        a=samples.index('            let r=match Keyframes::parse')
        b=samples.index('            println!',a)
        samples=samples[:a]+'''
            let mut dst=vec![0;2048];
            let code=cl_ffi::cl_svg_declare_keyframes(b"demo",css.as_bytes(),&mut vec![0.;160],&mut vec![0.;13056],&mut vec![0.;512],&mut dst).unwrap();
            let r=json!([code>>32,std::str::from_utf8(&dst[..code as u32 as usize]).unwrap()]);
'''+samples[b:]
    with (lower/'svg.rs').open('a') as f:
        f.write('\n#[cfg(test)] pub(crate) mod graphics_samples {use super::*;\n'+choices+samples+'\n}\n')

def fold_service(lower):
    # Use styles' projection for the constant and condition dependency.
    style=here.parents[1]/'styles/oracle/adapter'
    def read(name):
        source=re.sub(r'(\w+\.len\(\)) as u32',r'u32::try_from(\1).expect("fold count exceeds u32")',(style/name).read_text())
        return re.sub(r'(?m)^.*crate::tags::record\(.*$', '',source)
    (lower/'lower_fold_graph.rs').write_text(read('fold_graph.rs')+'\n'+read('fold_link.rs'))
    with (lower/'lib.rs').open('a') as f: f.write('\nmod lower_fold_graph;\n')
    path=lower/'keyframes.rs'
    raw=path.read_text()
    adapter=read('fold.rs').split('// The pinned private')[0]
    adapter=adapter[adapter.index('struct Reply'):adapter.index('\n}',adapter.index('pub(crate) fn condition'))+2]
    path.write_text(raw[:raw.index('pub(crate) fn constant(')]+'use crate::lower_fold_graph::FoldGraph;\n'+adapter+raw[raw.index('\n}',raw.index('pub(crate) fn condition'))+2:])

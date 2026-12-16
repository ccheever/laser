from pathlib import Path
import os,sys,re,shutil,subprocess,json,hashlib
here=Path(__file__).resolve().parent
root=here.parents[1]
bodies={
'tabs':'''pub(super) fn single_tab(n:&Node,o:&mut Vec<LowerError>){forward::tab(1,n,o)}
pub(super) fn search_tab(n:&Node,o:&mut Vec<LowerError>){forward::tab(2,n,o)}''',
'navigation_back':'pub(super) fn unnamed(c:&Checked,o:&mut Vec<LowerError>){forward::checked(3,c,o)}',
'nested_header':'pub(super) fn nested_header(n:&[Node],o:&mut Vec<LowerError>){forward::view(4,n,o)}',
'header_bar':'pub(super) fn route_header(n:&[Node],after:&[&Node],o:&mut Vec<LowerError>){assert!(after.is_empty());forward::view(5,n,o)}',
'title':'',
'routeless_header':'pub(super) fn check(c:&Checked,o:&mut Vec<LowerError>){forward::checked(6,c,o)}',
'launch':'''pub(super) fn launch_identity(c:&Component,f:&[FnDecl],o:&mut Vec<LowerError>){forward::launch(7,c,f,o)}
pub(super) fn keep_gated_by_pending(c:&Component,o:&mut Vec<LowerError>){forward::launch(8,c,&[],o)}''',
'screens':'''pub(super) fn screen_by_state(c:&Checked)->Vec<LowerError>{let mut o=vec![];forward::checked(9,c,&mut o);o}
pub(super) use super::forward::idents;''',
'root_replace':'pub(super) fn router(c:&Checked)->Vec<LowerError>{let mut o=vec![];forward::checked(10,c,&mut o);o}'}
def install(lower):
    w=lower/'warnings'
    shutil.copy(here/'project.rs',w)
    ids=set()
    for name,body in bodies.items():
        p=w/(name+'.rs')
        assert '#[test]' not in p.read_text()
        ids.update(re.findall(r'id: "([a-z-]+)"',p.read_text()))
        p.write_text(('use super::*;\n'+body+'\n') if body else '')
    (w/'forward.rs').write_text((here/'forward.rs').read_text()+'\nconst IDS:&[&str]=&'+json.dumps(sorted(ids))+';\n')
    with (lower/'warnings.rs').open('a') as f:f.write('\nmod project; mod forward;\n')
def test_profile(ref):
    # Limit compile cost of the dependent's third-party test dependencies.
    # Keep the workspace packages, optimized K library and benchmark as built.
    packages="""aho-corasick icu_casemap icu_normalizer icu_properties icu_segmenter
    idna num-bigint num-integer num-traits oxc_ast oxc_ast_macros oxc_ast_visit
    oxc_diagnostics oxc_ecmascript oxc_parser oxc_regular_expression oxc_span
    oxc_syntax phf_macros regex regex-automata regex-syntax toml toml_parser
    url winnow""".split()
    cfg=ref/'.cargo'
    assert not cfg.is_symlink()
    cfg.mkdir(exist_ok=True)
    (cfg/'config.toml').write_text(''.join(f'[profile.test.package.{pkg}]\nopt-level=0\n' for pkg in packages))

def stage(work,tree):
    # Shadow directories where files are installed. Other workspace inputs are read only.
    ref=work/'overlay'
    ref.mkdir(exist_ok=True)
    for d,private in [('',('contract','Cargo.lock','.cargo')),('contract',('lower',))]:
        dest=ref/d
        dest.mkdir(exist_ok=True)
        for p in (tree/d).iterdir():
            if p.name in private or p.name in ('.git','target'):continue
            q=dest/p.name
            if not q.is_symlink():q.symlink_to(p,target_is_directory=p.is_dir())
    test_profile(ref)
    crate=ref/'contract/lower'
    shutil.copytree(tree/'contract/lower',crate,dirs_exist_ok=True)
    install(crate/'src')
    ffi=crate/'wn_ffi'
    ffi.mkdir(exist_ok=True)
    (ffi/'Cargo.toml').write_text('[package]\nname="wn-ffi"\nversion="0.1.0"\nedition="2024"\n[lib]\npath="nav.rs"\n')
    (ffi/'build.rs').write_text('''fn main(){
        println!("cargo:rerun-if-env-changed=WN_LIB");
        let dir=std::env::var("WN_LIB").unwrap();
        println!("cargo:rustc-link-search=native={dir}");
        println!("cargo:rustc-link-lib=static=nav");
        println!("cargo:rerun-if-changed={dir}/libnav.a");
    }''')
    shutil.copy(work/'abi/nav.rs',ffi)
    with (crate/'Cargo.toml').open('a') as f:f.write('\n[dependencies.wn-ffi]\npath="wn_ffi"\n')
    lock=(tree/'Cargo.lock').read_text()
    k=lock.index('dependencies = [',lock.index('name = "contract-lower"'))+len('dependencies = [')
    (ref/'Cargo.lock').write_text(lock[:k]+'\n "wn-ffi",'+lock[k:]+'\n[[package]]\nname = "wn-ffi"\nversion = "0.1.0"\n')
    os.environ['WN_LIB']=str(work)
    return ref

# Compile the untouched visitors in a separate cfg(test) namespace.
# Each control still runs the forwarding code, then substitutes the
# original result. Removing the K answer must now go undetected by the
# row comparison, which is precisely the condition the bypass gate rejects.
def restore_controls(w,tree):
    original=w/'wn_stock'
    original.mkdir(exist_ok=True)
    stock=['use super::*;']
    ops={}
    dispatch=(root/'entry.lsrk').read_text()
    entries=sorted(map(int,re.findall(r'if op==(\d+):',dispatch)))
    for name in bodies:
        shutil.copy(tree/'contract/lower/src/warnings'/(name+'.rs'),original)
        stock.append('mod '+name+';')
        path=w/(name+'.rs')
        s=path.read_text().replace('pub(super) use super::forward::idents;',
            'pub(super) fn idents(e:&Expr,o:&mut Vec<String>){forward::idents(e,o)}')
        def instrument_body(match):
            fn,signature,body=match.groups()
            args=signature[1:signature.index(')')].split(',')
            names=','.join(arg.split(':')[0] for arg in args)
            if fn=='idents':op=11
            elif fn=='launch_identity':op=7
            elif fn=='keep_gated_by_pending':op=8
            else:op=int(re.search(r'forward::\w+\((\d+),',body)[1])
            assert op not in ops
            ops[op]=name+'::'+fn
            stock.append(f'pub(super) fn {fn}{signature}{{{name}::{fn}({names})}}')
            discard='let o=&mut Vec::new();' if 'o:&mut' in signature else ''
            return (f'pub(super) fn {fn}{signature}{{\n'
                f'#[cfg(test)] if std::env::var("WN_RESTORE").as_deref()==Ok("{op}") {{\n'
                f'    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {{ {discard}{body} }}));\n'
                f'    return wn_stock::{fn}({names});\n'
                f'}}\n{body}\n}}')
        path.write_text(re.sub(r'pub\(super\) fn (\w+)([^{]+)\{([^{}]*)\}',instrument_body,s))
    assert sorted(ops)==entries
    (w/'wn_stock.rs').write_text('\n'.join(stock)+'\n')
    with (w.parent/'warnings.rs').open('a') as f:
        f.write('\n#[cfg(test)] mod wn_stock;\n')
    return ops

def instrument(ref,tree):
    # Run the original visitors' input generator through the new call sites.
    # Keep its trace separate so that the stock suites must reach K themselves.
    from programs import programs
    lower=ref/'contract/lower/src'
    w=lower/'warnings'
    ops=restore_controls(w,tree)
    (w/'programs.rs').write_text(json.dumps(programs(tree),ensure_ascii=False))
    (w/'vectors.rs').write_text((here.parent/'vectors.rs').read_text().replace('"{op}\\t','"WN_{op}\\t'))
    with (lower/'warnings.rs').open('a') as f:
        f.write('\n#[cfg(test)] mod vectors;\n#[test] fn wn_vector_replay(){forward::growth_test();vectors::run()}\n')
    return ops

def run_suite(work,ref,package,run):
    trace=work/(package+'.trace')
    trace.unlink(missing_ok=True)
    os.environ['WN_TRACE']=str(trace)
    cmd=['cargo','test','--locked','--offline','-p']
    if package=='interfaces':
        cmd.extend(['contract-lower','--lib','warnings::wn_vector_replay','--','--exact','--nocapture'])
    elif package=='contract-lib':
        cmd.extend(['contract','--lib'])
    elif package=='multi_window_1212':
        cmd.extend(['contract','--test',package])
    elif package=='navigation':
        cmd.extend(['contract','--test','it','--','warnings::','launch_identity::','routeless_header::',
          'navigation_bar::','warnings_screens::','search_tab::','fixed_beside::',
          'miswiring::a_replace_','miswiring::a_select_after_','miswiring::navigation_back_'])
    elif package=='contract-lower':
        cmd.extend([package,'--','--skip','warnings::wn_vector_replay'])
    else:
        cmd.append(package)
    log=run(package,*cmd,cwd=ref)
    count=sum(map(int,re.findall(r'test result: ok\. (\d+) passed',log)))
    ignored=sum(map(int,re.findall(r'(\d+) ignored;',log)))
    calls=trace.read_bytes() if trace.exists() else b''
    result=dict(tests=count,ignored=ignored,calls=len(calls),ops=sorted(set(calls)))
    print(package,result,flush=True)
    assert count,package
    # The evaluator requests a plan without warnings. The CLI dependent
    # exercises all eleven operations against original test assertions.
    if package!='exact-core-eval':assert calls,package
    if package in ('interfaces','navigation'):assert result['ops']==list(range(1,12))
    if package=='multi_window_1212':assert 10 in result['ops']
    if package=='interfaces':
        rows=sorted(set(line[3:] for line in log.splitlines() if line.startswith('WN_')))
        assert rows==(here.parent/'vectors.tsv').read_text().splitlines()
        result['vectors']=len(rows)
    return result

def test(work,tree,run):
    ref=stage(work,tree)
    ops=instrument(ref,tree)
    results={}
    for package in ('contract-lower','interfaces','exact-core-eval','contract-lib','multi_window_1212','navigation'):
        results[package]=run_suite(work,ref,package,run)
        (work/'integration-progress.json').write_text(json.dumps(results,indent=2))
    rows=(here.parent/'vectors.tsv').read_text().splitlines()
    del os.environ['WN_TRACE']
    artifacts=run('artifacts','cargo','test','-p','contract-lower','--lib','--locked','--offline','--no-run','--message-format=json',cwd=ref)
    binary,=[j['executable'] for j in (json.loads(l) for l in artifacts.splitlines() if l.startswith('{')) if j.get('executable') and j['target']['name']=='contract_lower']
    def compare(op,restore,bypass=True):
        switch=dict(os.environ)
        if bypass:switch['WN_BYPASS']=str(op)
        else:
            trace=work/'restored.trace'
            trace.unlink(missing_ok=True)
            switch['WN_TRACE']=str(trace)
        if restore:switch['WN_RESTORE']=str(op)
        p=subprocess.run([binary,'--exact','warnings::wn_vector_replay','--nocapture'],cwd=ref/'contract/lower',
            env=switch,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        if p.returncode:
            assert p.returncode==101 and not restore,p.stdout[-600:]
            if op==7:assert 'invalid identity was accepted' in p.stdout,p.stdout[-500:]
            elif op==11:assert 'assertion `left == right` failed' in p.stdout,p.stdout[-500:]
            else:raise AssertionError(p.stdout[-500:])
            return False
        if not bypass:assert op in trace.read_bytes(),ops[op]
        actual=sorted(set(l[3:] for l in p.stdout.splitlines() if l.startswith('WN_')))
        assert all(l.startswith(str(op)+'\\t') for l in set(actual)^set(rows)),op
        return actual==rows
    disabled=[]
    restored=[]
    for op in sorted(ops):
        assert not compare(op,False),f'K bypass invisible for {ops[op]}'
        disabled.append(op)
        assert compare(op,True,False),f'original after K changed answers for {ops[op]}'
        assert compare(op,True),f'original Rust substitution changed answers for {ops[op]}'
        restored.append(op)
    results['interfaces'].update(entries=ops,entry_count=len(ops),refusal_count=len(restored),bypasses_refused=disabled,
        rust_substitutions_refused=restored)
    return results

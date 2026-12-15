from pathlib import Path
import shutil,re,os
def copy_workspace(rust,w,run):
    # The output directory may itself sit inside the reference checkout.
    if w.exists(): return
    def ignore(root, names):
        return [name for name in names if name in ('target','.git')
                or (Path(root)/name).resolve()==Path(os.environ['CARGO_TARGET_DIR'])]
    shutil.copytree(rust,w,symlinks=True,ignore=ignore)
def link(d,run):
    run('clang','-O3','-fPIC','-std=c11','-ffp-contract=off','-fstack-usage','-c',d/'port.c','-o',d/'port.o')
    run(os.environ.get('AR','ar'),'rcs',d/'libport.a',d/'port.o')
def integrate(d,rust,rel,pkg,dependent,run):
    w=d/'workspace'
    copy_workspace(rust,w,run)
    root=w/rel
    src=root/'src'
    for f in Path('oracle/adapter').glob('*.rs'):
        shutil.copyfile(f,src/f.name)
    shutil.copyfile(d/'port.rs',src/'bindings.rs')
    original=(rust/rel/'src/lib.rs').read_text()
    if '\n#[cfg(test)]\n' in original:
        with (src/'lib.rs').open('a') as f:
            f.write(original[original.rindex('\n#[cfg(test)]\n'):])
    (root/'build.rs').write_text('fn main(){println!("cargo:rustc-link-search=native='+str(d)+'");println!("cargo:rustc-link-lib=static=port");}\n')
    results={}
    for name in (pkg,dependent):
        log=run('cargo','test','--offline','--locked','--no-fail-fast','-p',name,'--','--test-threads=1',cwd=w,expect=None)
        (d/(name+'.log')).write_text(log)
        counts=re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',log)
        results[name]=dict(zip(('passed','failed','ignored'),map(sum,zip(*[map(int,row) for row in counts]))))
        results[name]['errors']=[s for s in log.splitlines() if s.startswith('error') or 'panicked at' in s or s.strip().startswith(('left:','right:'))]
        print(name,results[name],flush=True)
    return results

def cost_inputs(d,rust,rel,pkg,run):
    # Separate auxiliary targets only. No changes to the gated test, and
    # no installed companion left in either overlay on the next run.
    stock=d/'stock'
    copy_workspace(rust,stock,run)
    src=(rust/rel/'tests/cost_controls.rs').read_text()
    harness=src+'\n'+Path('oracle/cost_inputs.rs').read_text()
    answers=[]
    for root in (stock,d/'workspace'):
        companion=root/rel/'tests/k_cost_inputs.rs'
        companion.write_text(harness)
        try:
            log=run('cargo','test','--offline','--locked','-p',pkg,'--test','k_cost_inputs',
                    '--','--exact','replay_http_inputs','--nocapture',cwd=root)
            rows=re.findall(r'INPUT [^\n]+',log)
            assert rows
            answers.append(rows)
            (d/(root.name+'-inputs.txt')).write_text('\n'.join(rows)+'\n')
        finally:
            companion.unlink()
    assert answers[0]==answers[1], 'cost input counter divergence'
    assert Path('oracle/cost_vectors.txt').read_text()=='\n'.join(answers[0])+'\n', 'counter vectors changed'
    return len(answers[0])

def zero_credit(d,rust,rel,pkg,run):
    answers={}
    for root in (d/'stock',d/'workspace'):
        probe=root/rel/'tests/k_zero.rs'
        shutil.copyfile('oracle/zero.rs',probe)
        try:
            log=run('cargo','test','--offline','--locked','-p',pkg,'--test','k_zero','--','--nocapture',cwd=root)
            answers[root.name]=re.findall(r'ZERO [^\n]+',log)
        finally:
            probe.unlink()
    assert answers['stock'] and answers['stock']==answers['workspace'],answers
    return answers['stock']

def compare_stock(d,rust,run,results):
    # Keep the integration gate strict even when the reference also fails.
    control={}
    for name,actual in results.items():
        log=run('cargo','test','--offline','--locked','--no-fail-fast','-p',name,'--','--test-threads=1',cwd=rust,expect=None)
        (d/('stock-'+name+'.log')).write_text(log)
        counts=re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',log)
        totals=dict(zip(('passed','failed','ignored'),map(sum,zip(*[map(int,row) for row in counts]))))
        def failures(text):
            return sorted(re.findall(r'^test (\S+) \.\.\. FAILED$',text,re.M))
        def assertions(text):
            return [s.strip() for s in text.splitlines() if s.strip().startswith(('left:','right:'))]
        candidate=(d/(name+'.log')).read_text()
        assert counts and all(actual.get(k)==v for k,v in totals.items()),(name,totals,actual)
        assert totals['failed']==len(failures(log)) and failures(log)==failures(candidate),(name,'port failure: adapter failures differ from the unmodified Rust reference',failures(log),failures(candidate))
        assert assertions(log)==assertions(candidate),(name,'port failure: adapter assertion values differ from the unmodified Rust reference',assertions(log),assertions(candidate))
        assert not any(s.startswith('error') and 'test failed' not in s and 'target failed' not in s for s in log.splitlines()),log[-500:]
        control[name]=dict(**totals,failures=failures(log),assertions=assertions(log))
        print('stock',name,control[name],flush=True)
    return control

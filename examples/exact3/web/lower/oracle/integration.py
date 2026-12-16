"""Use only a scratch tree. Keep the original unit and integration tests."""
from pathlib import Path
import ast, os, sys, shutil, re, subprocess, json
from collections import Counter

adapter=Path('oracle/adapter')


def shared_module(name):
    path=(Path('../shared/adapter')/(name+'.rs')).resolve(strict=True)
    return f'#[allow(dead_code)] #[path={json.dumps(str(path))}] mod {name};\n'


def patch(tree,rust):
    src=tree/'web/src'
    def read(name):
        return (rust/'web/src'/name).read_text()
    c=read('expr_calls.rs')
    (src/'expr_calls.rs').write_text(c[:c.index('pub(crate) const fn check')]+
        (adapter/'calls.rs').read_text()+c[c.index('#[cfg(test)]'):])
    h=read('expr_helpers.rs')
    # Bind immutable K source bytes, with no Rust generation or runtime
    # cache. The original API and its unit tests borrow &'static str.
    backing=[]
    for i,literal in re.findall(r'(?m)^const WEB_LOWER_JS_(\d+): Slice\[u8\]=(b".*")$',Path('expr_helpers.lsrk').read_text()):
        assert int(i)==len(backing)
        name='helper-'+i+'.txt'
        (src/name).write_bytes(ast.literal_eval(literal))
        backing.append(f'include_str!("{name}")')
    assert len(backing)==18
    literals="const JS: [&str;18]=["+",".join(backing)+"];\n"
    (src/'expr_helpers.rs').write_text('use super::{Checked, Plan, Stdlib};\n'+
        h[h.index('#[derive'):h.index('impl Helper')]+
        'impl Helper {\n'+h[h.index('    pub(crate) const ALL'):h.index('    pub(crate) fn require')]+'}\n'+
        literals+(adapter/'helpers.rs').read_text())
    w=read('witness.rs')
    w=w[:w.index('fn build_witness_with_digest(')]+(adapter/'publish.rs').read_text()+(adapter/'witness.rs').read_text()+w[w.index('/// Validate a build-time'):]
    w=w[:w.index('    let actual_artifact =')]+(adapter/'validate_plan.rs').read_text()+(adapter/'validate.rs').read_text()
    (src/'witness.rs').write_text(w[:w.index('/// Deterministic')]+w[w.index('#[derive'):w.index('fn sha256_hex')]+
        shared_module('file_map')+(adapter/'files.rs').read_text()+w[w.index('/// Build a Stage 3'):])
    l=read('lowering.rs')
    l=l[:l.index('    fn known_value')]+l[l.index('    pub fn js('):]
    l=l[:l.index('fn call(plan:')]+(adapter/'fold.rs').read_text()+(adapter/'lower_call.rs').read_text()+l[l.index('fn lower_at('):]
    (src/'lowering.rs').write_text(l[:l.index('fn scalar_slot')]+
        (adapter/'reasons.rs').read_text()+(adapter/'closure.rs').read_text()+shared_module('plan_view')+(adapter/'walk.rs').read_text()+
        l[l.index('#[derive(Clone, Default)]'):])
    f=read('expr_finite.rs')
    f=f[:f.index('fn checked_number(')]+f[f.index('fn numeric_css('):]
    f=f.replace('format!("String({js})")','template_slot(&js)')
    (src/'expr_finite.rs').write_text(f[:f.index('impl DeriveFacts')]+
        (adapter/'facts.rs').read_text()+(adapter/'derive.rs').read_text()+
        f[f.index('/// Unfold a lazy'):])
    a=read('expr_analysis.rs')
    a=a[:a.index('    derive.unsettled')]+'''    capture(derive.unsettled,crate::active::numeric(plan,derive.ty),plan.str(derive.name))
'''+a[a.index('}\n\n/// Each region'):]
    a=a.replace('    *plan.facts.indexed.get_or_init(|| {','')
    a=a[:a.index('        crate::active::walk')]+'''        crate::lowering::reduce(plan,bindings.chain(regions).chain(handlers),1,"").0!=0
}

'''+a[a.index('pub(super) struct Navigation'):]
    a=a[:a.index('    result.is_ok()')]+'''    navigation(result.is_ok(),errors.len(),navigation.forwards)
}

'''+(adapter/'analysis.rs').read_text()+(adapter/'hints.rs').read_text()+a[a.index('// Function arguments'):]
    a=a.replace('    navigation(result.is_ok()', '    self::navigation(result.is_ok()')
    a=a[:a.index('    let (mut depth')]+'''    let rows:Vec<u32>=ops.iter().flat_map(|i| [i.pc as u32,i.op as u32,i.args[0] as u32]).collect();
    reuse(&rows,id as u32)
}

'''+a[a.index('pub(crate) fn constant'):]
    a=a[:a.index('    let mut scope = scope.clone();')]+'''    let scope=scope_with(scope,constant_flags);
'''+a[a.index('    let lowered = lower_checked'):]
    a=a[:a.index('    let mut scope = scope.clone();')]+'''    let scope=scope_with(scope,id_flags);
'''+a[a.index('    lower_checked(plan, code, &scope, None'):]
    (src/'expr_analysis.rs').write_text(a)
    a=read('expr_alternatives.rs')
    a=a[:a.index('    if bounded')]+'''    let (condition,yes,no)=&choice;
    let pack=|v:Evidence| v.leaves as u32 | ((v.literal as u32)<<8);
    let bits=choice_bits(pack(printed.credential),pack(yes.credential),pack(no.credential),
        condition.taken.map_or(0,|x|1+x as u32), bounded);
    printed.credential=Evidence{leaves:bits as u8,literal:bits&256!=0};
'''+a[a.index('    if !printed.credential.exceeded()'):]
    a=a[:a.index('pub(crate) fn matches(')]+(adapter/'fields.rs').read_text()+(adapter/'matches.rs').read_text()+a[a.index('fn beyond_limit'):]
    a=a[:a.index('fn lift(')]+(adapter/'lift.rs').read_text()+a[a.index('pub(super) fn concat('):]
    (src/'expr_alternatives.rs').write_text(a)
    # Preserve the callback for the expression owner's separate scope.
    v=read('visit_writes.rs')
    old='any_finite_alternative(plan, binding.expr, &scope, test)'
    assert v.count(old)==1
    (src/'visit_writes.rs').write_text(v.replace(old,old[:-1]+', u32::from(id==PropId::Autocomplete))'))


def integrate(work,rust,stage,clean):
    tree=work/'linked'
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    (tree/"target").mkdir(exist_ok=True)
    patch(tree,rust)
    args=['rustc','--edition=2021','-O','--crate-type=rlib','--crate-name','lower_abi',
          '-L',f'native={work}','-l','static=weblower',str(work/'weblower.rs'),'-o',str(work/'liblower_abi.rlib')]
    stage['commands'].append(clean(' '.join(args)))
    subprocess.run(args,check=True)
    env=dict(os.environ,LOWER_LIB=str(work),RUSTC_WRAPPER=str((adapter/'wrapper.py').resolve()),
             RUSTDOCFLAGS='-L dependency='+str(work)+' --extern lower_abi='+str(work/'liblower_abi.rlib'),
             NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"',
             RUST_TEST_THREADS='2')
    runner=[sys.executable,'-B',str(Path('../oracle/offline.py').resolve())] if sys.platform=='linux' else []
    failed=[]
    from batches import batches,discard
    def batch(tag,cmd,tests):
        args=runner+['cargo','test','--offline','--locked','--no-fail-fast']+cmd
        stage['commands'].append(clean(' '.join(args)))
        log=work/(tag+'.log')
        with log.open('w') as f:
            settings=dict(env,RUST_TEST_THREADS='1') if 'mechanism_matrix' in tests else env
            p=subprocess.run(args,cwd=tree,env=settings,stdout=f,stderr=subprocess.STDOUT)
        discard(tests)
        output=log.read_text()
        counts=Counter()
        for part in re.split(r'(?m)^\s*(?:Running [^\n]+\.rs \(|Doc-tests )',output)[1:]:
            results=re.findall(r'(?m)^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',part)
            if results:
                passed,bad,ignored=map(int,results[-1])
                counts.update(passed=passed,failed=bad,ignored=ignored)
        stage[tag]=dict(counts,exit=p.returncode)
        print(tag,stage[tag],flush=True)
        if p.returncode or not counts or (tag in ('unit','dependent','hourly') and not counts['passed']):
            failed.append(tag)
            dest=Path('oracle')/('failure-'+tag+'.txt')
            detail=re.sub(r'(?m)^test [^\n]+ \.\.\. (?:ok|ignored[^\n]*)\n','',output)
            dest.write_text(re.sub(r'(?m)[ \t]+$', '', clean(detail)))
            stage[tag]['output']=str(dest)
    # Run the long single-threaded publication matrix alongside the other
    # targets. Cargo serializes compilation in the shared target directory.
    from concurrent.futures import ThreadPoolExecutor
    jobs=list(batches(tree))
    batch(*jobs.pop(0))
    matrix=[job for job in jobs if 'mechanism_matrix' in job[2]]
    with ThreadPoolExecutor(max_workers=1) as pool:
        outstanding=[pool.submit(batch,*job) for job in matrix]
        for job in jobs:
            if job not in matrix:
                batch(*job)
        for future in outstanding:
            future.result()
    stage['complete']=not failed
    return failed


if __name__=='__main__':
    work=Path(os.environ['TMPDIR'])
    stage={'commands':[]}
    def clean(s):
        return s.replace(str(work),'$TMPDIR').replace(str(Path.cwd().parent),'$WEB').replace(os.environ['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR').replace(os.environ['HOME'],'$HOME')
    failed=integrate(work,Path(os.environ['RUST_TREE']),stage,clean)
    Path('oracle/integrated.json').write_text(json.dumps(stage,indent=2)+'\n')
    sys.exit(bool(failed))

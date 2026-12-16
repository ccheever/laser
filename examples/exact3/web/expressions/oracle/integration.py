from pathlib import Path
import os,re,shutil,subprocess,sys,json

sys.path.insert(0,str(Path('../oracle').resolve()))
import runpy
lead=runpy.run_path("../oracle/integration.py")
totals,diagnostics=lead["totals"],lead["diagnostics"]

def install(work,run,stage):
    tree=work/'reference'
    src=tree/'web/src'
    orig=Path(os.environ['RUST_TREE'])/'web/src'
    # The publisher test scans every .rs file, even an unlinked module.
    # Keep reference-only fixtures out of the adapter's production tree.
    for file in ('read_harvest.rs','web_harvest.rs'):
        (src/file).unlink(missing_ok=True)
    adapter=Path('oracle/adapter')
    dataset=(orig/'dataset.rs').read_text()
    shutil.copyfile('../shared/adapter/plan_view.rs',src/'shared_plan_view.rs')
    a=dataset.index('    if !dataset_reads_runtime',dataset.index('pub(crate) fn collect_native_props'))
    b=dataset.index('    let mut scope = scope.clone();',a)
    dataset=dataset[:a]+(adapter/'native.rs').read_text()+dataset[b:]
    a=dataset.index('pub(super) fn project_record')
    b=dataset.index('#[derive(Clone, Default)]',a)
    dataset=dataset[:a]+(adapter/'project.rs').read_text()+dataset[b:]
    dataset=dataset[:dataset.index('pub(crate) fn guarded_dataset_resources')]+(adapter/'walk.rs').read_text()+(adapter/'constant.rs').read_text()+dataset[dataset.index('pub(super) fn definitions()'):]
    dataset=dataset[:dataset.index('pub(crate) fn surface_colors')]+(adapter/'colors.rs').read_text()+dataset[dataset.index('pub(crate) fn snapshot_words'):]
    dataset=dataset[:dataset.rindex('pub(crate) fn guard_resource_turn')]+dataset[dataset.rindex('#[cfg(test)]'):]
    active=(orig/'active.rs').read_text()
    a=active.index('    visit(plan, codes, |i, pending|',active.index('pub(crate) fn reached('))
    b=active.index('    reached\n        .into_iter()',a)
    (src/'active.rs').write_text(active[:a]+
        '    reached.extend(crate::expr::dataset::reached_inputs(plan,&codes));\n'+active[b:])
    a=dataset.index('pub(super) fn definitions()')
    b=dataset.index('fn lower(plan:',a)
    (src/'dataset.rs').write_text(dataset[:a]+(adapter/'definitions.rs').read_text()+'\n'+dataset[b:])
    import ast
    retain=ast.literal_eval(next(line.split('=',1)[1] for line in Path('number_rows.lsrk').read_text().splitlines()
                                 if line.startswith('const WEB_EXPRESSIONS_RETAIN:')))
    assert retain==(orig/'number-retain.js').read_bytes()
    (src/'number-retain.js').write_bytes(retain)
    for name in ['expr_script.rs','number_rows.rs','dataset-format.rs']:
        shutil.copyfile(adapter/name,src/name)
    start=re.search(r'WEB_SCRIPT_START: Slice\[u8\]=b"([^"]+)"',Path('expr_script.lsrk').read_text())[1]
    (src/'script_start.txt').write_text(start)
    s=(orig/'expr.rs').read_text()
    s=s[:s.index('const ACTION')]+(adapter/'disposition.rs').read_text()+s[s.index('#[path = "expr_helpers.rs"]'):]
    s=s[:s.index('    pub(crate) fn frame_region')]+s[s.index('    pub(crate) fn row_item'):]
    s=s[:s.index('    pub(crate) fn owner(')]+(adapter/'frames.rs').read_text()+s[s.index('    pub(crate) fn slot('):]
    s=s[:s.index('    let ordered = scope.page')]+(adapter/'schedule.rs').read_text()+s[s.index('    let materialize ='):]
    s=s[:s.rindex('    if !choices.is_empty() || !joins.is_empty()')]+(adapter/'finish.rs').read_text()
    (src/'expr.rs').write_text(s)
    s=(orig/'expr_print.rs').read_text()
    s=s[:s.index('/// A constant as script')]+s[s.index('/// Apply the evaluator'):]
    s=s[:s.index('pub(super) fn joins_strings')]+s[s.index('pub(super) fn check_list'):]
    s=s[:s.index('pub(super) fn ordered_instruction')]+s[s.index('pub(crate) fn request_expr'):]
    s=s[:s.index('fn page_list_call')]+s[s.index('/// A standard call, folded'):]
    s=s[:s.index('/// `form`')]+(adapter/'printer.rs').read_text()+s[s.index('pub(super) fn unprojected_payload'):]
    (src/'expr_print.rs').write_text(s)
    h=(orig/'expr_helpers.rs').read_text()
    helpers=Path('../lower/oracle/adapter/helpers.rs').read_text()
    backing=[]
    for i,literal in re.findall(r'(?m)^const WEB_LOWER_JS_(\d+): Slice\[u8\]=(b".*")$',Path('../lower/expr_helpers.lsrk').read_text()):
        assert int(i)==len(backing)
        name='helper-'+i+'.txt'
        (src/name).write_bytes(ast.literal_eval(literal))
        backing.append(f'include_str!("{name}")')
    assert len(backing)==18
    literals="const JS: [&str;18]=["+",".join(backing)+"];\n"
    (src/'expr_helpers.rs').write_text('use super::{Checked, Plan, Stdlib};\n'+
        h[h.index('#[derive'):h.index('impl Helper')]+
        'impl Helper {\n'+h[h.index('    pub(crate) const ALL'):h.index('    pub(crate) fn require')]+'}\n'+
        literals+helpers.replace('lower_abi::','crate::expr_k::'))
    lib=src/'lib.rs'
    lib.write_text((orig/'lib.rs').read_text()+'\nextern crate expr_k;\n')
    build=tree/'web/build.rs'
    build.write_text((orig.parent/'build.rs').read_text().replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search={}", env!("EXPR_LIB"));
    println!("cargo:rerun-if-changed={}/libexpr_k.rlib",env!("EXPR_LIB"));'''))
    binding=work/'expressions.rs'
    if 'commands' in stage:
        binding=work/'observed.rs'
        def trace(m):
            return m[0]+'\n    if super::trace_enabled(){eprintln!("EXPR_CALL {} '+m[1]+'",std::thread::current().name().unwrap_or("-"));}'
        binding.write_text(re.sub(r'(?m)^pub fn (web_\w+)\([^\n]+\{',trace,(work/'expressions.rs').read_text())+'''
fn trace_enabled()->bool {
    static ENABLED:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    *ENABLED.get_or_init(||std::env::var_os("EXPR_TRACE").is_some())
}
''')
    run(stage,'rustc','--edition=2021','-O','--crate-type=rlib','--crate-name','expr_k','-L','native='+str(work),
        '-l','static=expressions',adapter/'lib.rs','-o',work/'libexpr_k.rlib',
        env=dict(os.environ,BINDINGS=str(binding)))
    return tree

def stock_failures(package,output):
    control='stock-'+package+'.txt'
    paths=[Path('../oracle/failures',control)]
    if package=='exact-static-web':
        paths.append(Path('../timers/oracle/failures/stock-browser.txt'))
    pattern=r'(?m)^test (.+) \.\.\. FAILED$'
    names=re.findall(pattern,output)
    known=set()
    used=[]
    for path in paths:
        if not path.exists(): continue
        keys=set(re.findall(pattern,path.read_text()))
        if keys.intersection(names): used.append(str(path))
        known.update(keys)
    return dict(controls=used,observed=len(names),names=sorted(names),missing=sorted(set(names)-known))

def integrate(work,run,stage,resume=False,relink=False):
    from batches import batches, release
    tree=work/'reference' if resume else install(work,run,stage)
    (tree/"target").mkdir(exist_ok=True)
    env=dict(os.environ,EXPR_LIB=str(work),EXACT_EXPR_CASES=str(work/'cases.json'),
             NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"')
    def clean(s):
        for key in ['TMPDIR','RUST_TREE','CARGO_TARGET_DIR','HOME']:
            s=s.replace(env[key],'$'+key)
        return s
    failures=[]
    selected=[('expressions','exact-static-web',['--lib','--','--nocapture','--test-threads=1','--include-ignored','expr_tests::','dataset::tests::','number_rows::tests::'])]
    if resume: selected=[]
    import itertools
    jobs=itertools.chain(selected,batches(tree,work))
    if relink: jobs=itertools.islice(jobs,3)
    # One long-running test process, one mutation worker and two Cargo jobs.
    # Leave the matrix binary in place until its child has exited.
    matrix=None
    attempted=[]
    for name,package,args in itertools.chain(jobs,[('drain','exact-static-web',[])]):
        if name=='drain':
            if matrix is None: break
            name='matrix'
            args=['--test','mechanism_matrix']
            result=matrix
            result.wait()
            path=work/'matrix.log'
            tracing=False
        else:
            attempted.extend(args[i+1] for i,flag in enumerate(args) if flag=='--test')
            if relink: name="relinked_"+name
            cmd=['cargo','test','--offline','--locked','--no-fail-fast','--manifest-path',str(tree/'Cargo.toml'),'-p',package]+args
            if sys.platform=='linux': cmd=['python3','-B','../oracle/offline.py']+cmd
            tracing=name.endswith("expressions")
            label=clean(('EXPR_TRACE=1 ' if tracing else '')+' '.join(cmd))
            stage['commands'].append(label)
            print(label,flush=True)
            path=work/(name+'.log')
            with path.open('w') as log:
                if name=='matrix':
                    matrix=subprocess.Popen(cmd,env=env,stdout=log,stderr=subprocess.STDOUT)
                    continue
                result=subprocess.run(cmd,env=dict(env,EXPR_TRACE="1") if tracing else env,stdout=log,stderr=subprocess.STDOUT)
        output=path.read_text()
        counts=totals(output)
        if name.startswith("web") or name=="matrix": release(output)
        stage[name]=dict(counts,exit=result.returncode)
        if tracing and counts.get('passed') and not result.returncode:
            from collections import Counter, defaultdict
            seen=defaultdict(Counter)
            for case,entry in re.findall(r'EXPR_CALL (\S+) (web_\w+)',output):
                seen[case][entry]+=1
            assert len(seen)==counts['passed'], (counts, sorted(seen))
            calls=dict(command=label,passed=counts['passed'],observed=seen)
            Path('oracle/calls.json').write_text(json.dumps(calls,indent=2,sort_keys=True)+'\n')
            stage[name].update(direct=len(seen),calls=sum(sum(row.values()) for row in seen.values()),trace='oracle/calls.json')
        print(name,stage[name],flush=True)
        if result.returncode or (not counts.get('passed') and name!='doc' and not counts.get('ignored')):
            stage[name]['output']=diagnostics(name,output,clean)
            matched=stock_failures(package,output)
            stage[name]['matched_stock']=matched
            # A Rust suite can be red on this host. Preserve the exit and
            # diagnostics, and fail on new test names or incomplete targets.
            sections=lead['sections'](output)
            complete=all('test result:' in part for part in sections)
            expected=sum(arg=='--test' for arg in args)
            if (name in ('expressions','doc') or result.returncode!=101 or not complete
                    or len(sections)<expected or not counts.get('failed')
                    or matched['observed']<counts['failed'] or matched['missing']
                    or 'could not compile' in output or 'process didn\'t exit successfully' in output):
                failures.append(name)
        (work/'integrated.json').write_text(json.dumps(stage,indent=2)+'\n')
        if not counts and name=='expressions': break
    stage['unexpected_failures']=failures
    stage['integration_targets']=attempted
    stage['integration_totals']={key:sum(value.get(key,0) for name,value in stage.items()
        if name.startswith('web') or name=='matrix') for key in ('passed','failed','ignored')}
    (work/'integrated.json').write_text(json.dumps(stage,indent=2)+'\n')
    if failures: raise RuntimeError('Adapter test failures in '+', '.join(failures))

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
    adapter=Path('oracle/adapter')
    dataset=(orig/'dataset.rs').read_text()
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
    s=s[:s.index('    let ordered = scope.page')]+(adapter/'schedule.rs').read_text()+s[s.index('    let materialize ='):]
    s=s[:s.rindex('    if !choices.is_empty() || !joins.is_empty()')]+(adapter/'finish.rs').read_text()
    (src/'expr.rs').write_text(s)
    s=(orig/'expr_print.rs').read_text()
    s=s[:s.index('/// `form`')]+(adapter/'printer.rs').read_text()+s[s.index('pub(super) fn unprojected_payload'):]
    s=s[:s.index('/// A constant as script')]+s[s.index('pub(super) fn optional_result'):]
    s=s[:s.rindex('pub(crate) fn page_read')]+s[s.index('pub(crate) fn request_expr'):]
    (src/'expr_print.rs').write_text(s)
    h=(orig/'expr_helpers.rs').read_text()
    helpers=Path('../lower/oracle/adapter/helpers.rs').read_text()
    (src/'expr_helpers.rs').write_text('use super::{Checked, Plan, Stdlib};\n'+
        h[h.index('#[derive'):h.index('impl Helper')]+
        'impl Helper {\n'+h[h.index('    pub(crate) const ALL'):h.index('    pub(crate) fn require')]+'}\n'+
        helpers.replace('lower_abi::','crate::expr_k::').replace(
            'JS[i].get_or_init(|| output(|b|crate::expr_k::web_lower_helper_source(i as u32,b).unwrap()))',
            'let s=output(|b|crate::expr_k::web_lower_helper_source(i as u32,b).unwrap()); JS[i].get_or_init(||s)'))
    lib=src/'lib.rs'
    lib.write_text((orig/'lib.rs').read_text()+'\nextern crate expr_k;\n')
    build=tree/'web/build.rs'
    build.write_text((orig.parent/'build.rs').read_text().replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search={}", env!("EXPR_LIB"));
    println!("cargo:rerun-if-changed={}/libexpr_k.rlib",env!("EXPR_LIB"));'''))
    run(stage,'rustc','--edition=2021','-O','--crate-type=rlib','--crate-name','expr_k','-L','native='+str(work),
        '-l','static=expressions',adapter/'lib.rs','-o',work/'libexpr_k.rlib',
        env=dict(os.environ,BINDINGS=str(work/'expressions.rs')))
    return tree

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
    selected=[('expressions','exact-static-web',['--lib','--','--include-ignored','expr_tests::','dataset::tests::','number_rows::tests::'])]
    if resume: selected=[]
    import itertools
    jobs=itertools.chain(selected,batches(tree,work))
    if relink: jobs=itertools.islice(jobs,3)
    for name,package,args in jobs:
        if relink: name="relinked_"+name
        cmd=['cargo','test','--offline','--locked','--no-fail-fast','--manifest-path',str(tree/'Cargo.toml'),'-p',package]+args
        if sys.platform=='linux': cmd=['python3','-B','../oracle/offline.py']+cmd
        label=clean(' '.join(cmd))
        stage['commands'].append(label)
        print(label,flush=True)
        path=work/(name+'.log')
        with path.open('w') as log:
            result=subprocess.run(cmd,env=env,stdout=log,stderr=subprocess.STDOUT)
        output=path.read_text()
        counts=totals(output)
        if name.startswith("web"): release(output)
        stage[name]=dict(counts,exit=result.returncode)
        print(name,stage[name],flush=True)
        if result.returncode or (not counts.get('passed') and name!='doc' and not counts.get('ignored')):
            stage[name]['output']=diagnostics(name,output,clean)
            failures.append(name)
        (work/'integrated.json').write_text(json.dumps(stage,indent=2)+'\n')
        if not counts and name=='expressions': break
    if failures: raise RuntimeError('Adapter test failures in '+', '.join(failures))

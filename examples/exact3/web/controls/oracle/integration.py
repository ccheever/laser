from pathlib import Path
import os, shutil, subprocess, json, re

work = Path(os.environ['TMPDIR']).resolve()
tree = work/'tree'
rust = Path(os.environ['RUST_TREE'])
root = tree/'web/src'
group = root/'control'
trace = work/'calls.jsonl'
suites = ['control_slice','native_controls','native_control_repairs']

def checkout(dest):
    if (dest/'.control-copy').is_file() and (dest/'.control-copy').read_text()==os.environ['EXACT3_PIN']:
        return
    # Work on a fresh copy. copytree cannot overwrite an existing symlink.
    import tempfile
    staging=Path(tempfile.mkdtemp(dir=work,prefix='copy-'))
    shutil.copytree(rust,staging,symlinks=True,dirs_exist_ok=True,ignore=shutil.ignore_patterns('target','.git'))
    (staging/'.control-copy').write_text(os.environ['EXACT3_PIN'])
    if dest.exists():
        dest.rename(staging.with_name(staging.name+'-previous'))
    staging.rename(dest)

def prepare():
    checkout(tree)
    for suite in suites:
        path=Path('web/tests',suite+'.rs')
        assert (rust/path).read_bytes()==(tree/path).read_bytes()
    for name in ['control.rs', 'lib.rs','../build.rs', *['control/'+n+'.rs' for n in
                 ['text','ordinary','admission','facts','gesture-values','needs']]]:
        shutil.copyfile(rust/'web/src'/name,root/name)
    trace.write_text('')

def append(path, body):
    path.write_text(path.read_text()+'\n'+body+'\n')

def edit(path, name, body, keep=False):
    src = path.read_text()
    pos = src.index('fn '+name+'(')
    i = src.index('{',pos)
    indent = re.match(' *',src[src.rfind('\n',0,pos)+1:])[0]
    j = src.index('\n'+indent+'}',i)
    old = src[i+1:j]
    if keep:
        body = 'let answer = (|| {'+old+'\n})();\n'+body+'\nanswer'
    path.write_text(src[:i+1]+'\n'+body+src[j:])

def capture():
    prepare()
    append(root/'control.rs',Path('oracle/adapter/flags.rs').read_text()+Path('oracle/capture.rs').read_text())
    for file,name,op,arg in [
        ('ordinary','ordinary_activation',0,'false'),('ordinary','ordinary_bootstrap',1,'startup'),
        ('text','text_activation',2,'adopting'),('text','text_history',3,'false')]:
        v = '&answer' if op==3 else 'answer.as_ref().unwrap()'
        call = f'self.capture_bytes({op},{arg},{v});'
        if op==2: call='if self.input_text(){'+call+'}'
        edit(group/(file+'.rs'),name,call,True)
    edit(group/'ordinary.rs','ordinary_rows','self.capture_rows(10,conditional,&answer);',True)
    edit(group/'text.rs','text_rows','self.capture_rows(20,false,hooks);',True)
    append(group/'needs.rs',Path('oracle/inputs.rs').read_text()+Path('oracle/needs.rs').read_text())
    edit(group/'needs.rs','needs','capture_needs(plan,&answer);',True)
    append(group/'admission.rs',Path('oracle/plan.rs').read_text()+Path('oracle/admit.rs').read_text())
    edit(group/'admission.rs','classify','capture_admission(plan,&answer);',True)
    cases = ['--test='+s for s in suites]
    command = ['cargo','test','--offline','--locked','--no-fail-fast','-p','exact-static-web',*cases]
    with (work/'harvest.log').open('w') as f:
        subprocess.run(command,cwd=tree,stdout=f,stderr=subprocess.STDOUT,check=True,
            env=dict(runtime(),CONTROL_TRACE=str(trace)))
    with (work/'admission.log').open('w') as f:
        subprocess.run(command[:-len(suites)]+['--lib','control::admission::tests::'],cwd=tree,
            stdout=f,stderr=subprocess.STDOUT,check=True,env=dict(runtime(),CONTROL_TRACE=str(trace)))
    data = {json.dumps(json.loads(row)[1],separators=(',',':')) for row in trace.read_text().splitlines()}
    for key in ['hooks','needs','admit']:
        subset=[r for r in sorted(data) if (json.loads(r)[0] if r.startswith('["') else 'hooks')==key]
        (work/(key+'.jsonl')).write_text(''.join(r+'\n' for r in subset))
    print(len(data))

def install():
    prepare()
    # Compare all the unmodified test files and inline suites before building.
    for test in (rust/'web/tests').rglob('*.rs'):
        assert test.read_bytes()==(tree/test.relative_to(rust)).read_bytes()
    bindings = (work/'controls.rs').read_text()
    # Count the return from the foreign function, before the bridge can
    # select a Rust result. No probes in either production tree.
    def instrument(m):
        return '''{
        static OMIT: std::sync::OnceLock<String> = std::sync::OnceLock::new();
        if OMIT.get_or_init(||std::env::var("CONTROL_OMIT").unwrap_or_default())=="'''+m[1]+'''" {
            use std::io::Write;
            static COUNT:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
            let n=COUNT.fetch_add(1,std::sync::atomic::Ordering::Relaxed);
            if n==0 {
                let path=std::env::var_os("CONTROL_CALLS").unwrap();
                let mut file=std::fs::OpenOptions::new().append(true).open(path).unwrap();
                writeln!(file,"{}\\t@omitted:'''+m[1]+'''",std::thread::current().name().unwrap_or("-")).unwrap();
            }
            assert!(n<4096,"omitted call prevented progress");
            return Ok(Default::default());
        }
    }
    '''+m[0]+'''
    if let Some(path)=std::env::var_os("CONTROL_CALLS") {
        use std::io::Write;
        let mut file=std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
        file.write_all(format!("{}\\t{}\\n",std::thread::current().name().unwrap_or("-"),"'''+m[1]+'''").as_bytes()).unwrap();
    }'''
    bindings = re.sub(r'let st = unsafe \{ laser_(web_control_\w+).*?;',instrument,bindings)
    engine=(work/'ce.rs').read_text()
    engine=re.sub(r'let st = unsafe \{ laser_(ce_(?:drive|lower|rebase))\(.*?;',instrument,engine)
    (work/'observed.rs').write_text(bindings+'\npub mod evaluator {\n'+engine+'\n}\n')
    subprocess.run(['rustc','--edition=2021','-O','--crate-type=rlib','--crate-name','web_controls_adapter',
        '-L','native='+str(work),'-l','static=controls','-l','static=ce',work/'observed.rs','-o',work/'libweb_controls_adapter.rlib'],check=True)
    append(root/'lib.rs','extern crate web_controls_adapter as control_ffi;')
    build=tree/'web/build.rs'
    build.write_text(build.read_text().replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search={}", env!("CONTROL_LIB"));
    println!("cargo:rerun-if-changed={}/libweb_controls_adapter.rlib", env!("CONTROL_LIB"));'''))
    for name in ['flags','hooks']:
        append(root/'control.rs',Path('oracle/adapter',name+'.rs').read_text())
    for name in ['facts','text','ordinary']:
        shutil.copyfile(Path('oracle/adapter',name+'.rs'),group/(name+'.rs'))

    needs=group/'needs.rs'
    types=needs.read_text().split('#[derive')[0].replace('use std::{collections::BTreeSet, path::Path};','use std::path::Path;')
    needs.write_text(types+Path('oracle/inputs.rs').read_text()+Path('oracle/adapter/needs.rs').read_text()+Path('oracle/adapter/value.rs').read_text())

    path=group/'admission.rs'
    src=path.read_text()
    rules=json.loads((group/'admission.json').read_text())
    strings=['('+json.dumps(r['class'])+','+('Some('+json.dumps(r['clause'])+')' if 'clause' in r else 'None')+')' for r in rules]
    src=src[:src.index('fn classify(')]+src[src.index('const AWAITED:'):]
    src=src[:src.index('#[derive(Clone, Copy, PartialEq, Debug)]')]+src[src.index("fn literal_type<'a>"):]
    src=src[:src.index('fn model(')]+src[src.index('fn codes('):]
    path.write_text(src)
    from adapter import cold
    cold.install(path,edit)
    edit(path,"notes<'a>",'    render_notes(decisions)')
    edit(path,"writer",'    assert!(k::web_control_writer(ABSENT as u8).unwrap(), "{WRITER_ABSENT}");')
    edit(path,"absent",'    (!k::web_control_writer(ABSENT as u8).unwrap()).then_some(WRITER_ABSENT)')
    edit(path,"hand", """    let linked=k::web_control_hand(1,wrapper.facts.early_input.get().is_some() as u32).unwrap();
    debug_assert!(linked!=0,"a wrapper classified its own part");
    if linked!=0 {let _=wrapper.facts.early_input.set(Rc::clone(verdict(document)));}""")
    edit(path,'mark',"""    if let Some(a)=absent {
        let field=|i|super::written(|d|k::web_control_mark(a.as_bytes(),i,d));
        text.insert_str(0,&field(0));
        let value=field(if result.is_null(){2}else{1});
        if !value.is_empty(){result["admitted_control_writer"]=value.into();}
    }""")
    append(path,'use super::k;\nconst CONTROL_STRINGS:[(&str,Option<&str>);17]=['+','.join(strings)+'];')
    append(path,Path('oracle/plan.rs').read_text()+Path('oracle/adapter/admit.rs').read_text())
    shutil.copyfile('oracle/adapter/gesture-values.rs',group/'gesture-values.rs')
    tests=(rust/'web/src/control/admission.rs').read_text().split('mod tests {',1)[1]
    assert tests in path.read_text()

def runtime():
    host=subprocess.check_output(['rustc','-vV'],text=True).split('host: ')[1].splitlines()[0]
    runner='CARGO_TARGET_'+host.replace('-','_').upper()+'_RUNNER'
    settings=dict(os.environ,CONTROL_LIB=str(work),
                  NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"')
    settings[runner]=str(Path('oracle/runner.sh').resolve())
    return settings

def cargo(label,package,flags,adapter=True,single=False):
    args=['cargo','test','--offline','--locked','--no-fail-fast','-p',package]
    settings=runtime()
    if single:
        args+=['-j','1']
        settings['RUST_TEST_THREADS']='1'
    if adapter:
        calls=work/(label+'.calls')
        calls.write_text('')
        if label in ['assigned','private']:calls.with_suffix('.plans').write_text('')
        settings['CONTROL_CALLS']=str(calls)
    cwd=tree
    if not adapter:
        cwd=rust
        if package=='exact-web-routes-check':
            cwd=work/'stock-routes'
            checkout(cwd)
    if package=='exact-web-routes-check':
        # The history and URL tests write reports relative to the checkout.
        (cwd/'target').mkdir(exist_ok=True)
    log=work/(label+'.log')
    print(label,flush=True)
    with log.open('w') as stream:
        p=subprocess.run(args+flags,cwd=cwd,stdout=stream,stderr=subprocess.STDOUT,env=settings)
    (work/(label+'.exit')).write_text(str(p.returncode))
    return p.returncode

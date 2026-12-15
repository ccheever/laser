from pathlib import Path
import os, shutil, subprocess, sys, json, re

work = Path(os.environ['CARGO_TARGET_DIR'])/'webcontrols'
tree = work/'tree'
rust = Path(os.environ['RUST_TREE'])
root = tree/'web/src'
group = root/'control'
trace = work/'calls.jsonl'
suites = ['control_slice','native_controls','native_control_repairs']

def prepare():
    if not (tree/'Cargo.toml').exists():
        shutil.copytree(rust,tree,symlinks=True,dirs_exist_ok=True,ignore=shutil.ignore_patterns('target','.git'))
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
            env=dict(os.environ,CONTROL_TRACE=str(trace)))
    with (work/'admission.log').open('w') as f:
        subprocess.run(command[:-len(suites)]+['--lib','control::admission::tests::'],cwd=tree,
            stdout=f,stderr=subprocess.STDOUT,check=True,env=dict(os.environ,CONTROL_TRACE=str(trace)))
    data = {json.dumps(json.loads(row)[1],separators=(',',':')) for row in trace.read_text().splitlines()}
    for key in ['hooks','needs','admit']:
        subset=[r for r in sorted(data) if (json.loads(r)[0] if r.startswith('["') else 'hooks')==key]
        (work/(key+'.jsonl')).write_text(''.join(r+'\n' for r in subset))
    print(len(data))

if __name__=='__main__':
    capture()

def install():
    prepare()
    bindings = (work/'controls.rs').read_text()
    # Count the return from the foreign function, before the bridge can
    # select a Rust result. No probes in either production tree.
    def instrument(m):
        return m[0]+'''
    if let Some(path)=std::env::var_os("CONTROL_CALLS") {
        use std::io::Write;
        let mut file=std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
        file.write_all(format!("{}\\t{}\\n",std::thread::current().name().unwrap_or("-"),"'''+m[1]+'''").as_bytes()).unwrap();
    }'''
    bindings = re.sub(r'let st = unsafe \{ laser_(web_control_\w+).*?;',instrument,bindings)
    (work/'observed.rs').write_text(bindings)
    subprocess.run(['rustc','--edition=2021','-O','--crate-type=rlib','--crate-name','web_controls_adapter',
        '-L','native='+str(work),'-l','static=controls',work/'observed.rs','-o',work/'libweb_controls_adapter.rlib'],check=True)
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
    types=needs.read_text().split('impl Needs {')[0].replace('Default, serde::Serialize','Default')
    needs.write_text(re.sub(r'(?m)^ +#\[serde.*?\]\n','',types)+Path('oracle/inputs.rs').read_text()+Path('oracle/adapter/needs.rs').read_text())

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

def linked(partial=True):
    install()
    args=['cargo','test','--offline','--locked','--no-fail-fast','-p','exact-static-web']
    if partial: args+=['--test='+s for s in suites]
    log=work/'linked.log'
    with log.open('w') as f:
        p=subprocess.run(args,cwd=tree,stdout=f,stderr=subprocess.STDOUT,
            env=dict(os.environ,CONTROL_LIB=str(work),CONTROL_CALLS=str(trace)))
    print('linked exit',p.returncode)

def full(run_install=True):
    if run_install: install()
    host=subprocess.check_output(['rustc','-vV'],text=True).split('host: ')[1].splitlines()[0]
    runner='CARGO_TARGET_'+host.replace('-','_').upper()+'_RUNNER'
    args=['cargo','test','--offline','--locked','--no-fail-fast']
    for package in ['exact-static-web','exact-web-routes-check']:
        log=work/(package+'.log')
        print('Running',package,flush=True)
        calls=work/(package+'.calls')
        calls.write_text('')
        settings=dict(os.environ,CONTROL_LIB=str(work),CONTROL_CALLS=str(calls),
            NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"')
        settings[runner]=str(Path('oracle/runner.sh').resolve())
        with log.open('w') as f:
            p=subprocess.run(args+['-p',package],cwd=tree,stdout=f,stderr=subprocess.STDOUT,env=settings)
        print(package,p.returncode,flush=True)

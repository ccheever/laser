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
    cases = ['--test='+s for s in suites]
    command = ['cargo','test','--offline','--locked','--no-fail-fast','-p','exact-static-web',*cases]
    with (work/'harvest.log').open('w') as f:
        subprocess.run(command,cwd=tree,stdout=f,stderr=subprocess.STDOUT,check=True,
            env=dict(os.environ,CONTROL_TRACE=str(trace)))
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
    needs.write_text(needs.read_text().split('impl Needs {')[0]+Path('oracle/inputs.rs').read_text()+Path('oracle/adapter/needs.rs').read_text())

def linked(partial=True):
    install()
    args=['cargo','test','--offline','--locked','--no-fail-fast','-p','exact-static-web']
    if partial: args+=['--test='+s for s in suites]
    log=work/'linked.log'
    with log.open('w') as f:
        p=subprocess.run(args,cwd=tree,stdout=f,stderr=subprocess.STDOUT,
            env=dict(os.environ,CONTROL_LIB=str(work),CONTROL_CALLS=str(trace)))
    print('linked exit',p.returncode)

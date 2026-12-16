"""Exercise imported provider K on Apple's own selection and settings inputs."""
import hashlib,json,os,re,shutil,subprocess,sys
from pathlib import Path
from test_reports import checked
import group_stage
root=Path(__file__).resolve().parents[1]
fixtures=root/'session/oracle/providers'
laser=os.environ['LASER']

def module(name,policy):
    folder='plan/observe' if name=='observe' else 'markdown'
    files=(fixtures/(name+'.order')).read_text().split()
    parts=[]
    for stem in files:
        rel=Path(folder)/(stem+'.lsrk')
        path=root/'session/vendor'/rel
        group_stage.check('session',rel,path,root.parent/rel)
        code=path.read_text()
        if name=='observe' and stem.startswith('vendor/'):
            code=re.sub(r'^(from .*|@export_abi)$','',code,flags=re.M)
            if stem.endswith('/digest'):
                code=re.sub(r'^(  )+',lambda m:'\t'*(len(m[0])//2),code,flags=re.M)
        parts.append(code)
    session=(root/'session/policy.lsrk').read_text()
    start=session.index('@export_abi\npub fn apple_session_'+policy+'(')
    parts.append(session[start:].split('\n\n')[0])
    return '\n'.join(parts)+'\n',len(files)

def vectors(work,mode):
    path=fixtures/'markdown.json'
    if mode!='build':
        source=Path(os.environ['RUST_TREE'])
        shutil.copyfile(source/'apple/src/mac_markdown.rs',work/'mac_markdown.rs')
        subprocess.run(['rustc','--edition=2021','--crate-type=rlib','--crate-name','exact_markdown',
                        source/'markdown/src/lib.rs','-o','libexact_markdown.rlib'],cwd=work,check=True)
        shutil.copyfile(fixtures/'markdown.rs',work/'probe.rs')
        subprocess.run(['rustc','--edition=2021','probe.rs','--extern','exact_markdown=libexact_markdown.rlib',
                        '-o','probe'],cwd=work,check=True)
        rows=[subprocess.check_output(['./probe',*map(str,case)],cwd=work).decode()
              for case in json.loads((fixtures/'input.json').read_text())]
        if mode=='refresh':path.write_text(json.dumps(rows,indent=2,ensure_ascii=False)+'\n')
        assert rows==json.loads(path.read_text())
    return json.loads(path.read_text())

def markdown_tests(rows):
    def lit(s):return 'b"'+''.join(f'\\x{x:02x}' for x in s.encode())+'"'
    tests=[]
    inputs=json.loads((fixtures/'input.json').read_text())
    if len(inputs)!=len(rows):
        raise ValueError(f'Markdown vectors: {len(inputs)} inputs, {len(rows)} answers')
    for i,((text,command,arg,a,b),want) in enumerate(zip(inputs,rows)):
        value=f'{len(command.encode())}:{command}{arg}' if command else ''
        tests.append(f"""@export_abi
pub fn test_apple_markdown_{i}() -> bool:
	facets fuel
	var w: FixedArray[u32,8192]=fixed_new()
	let kind=apple_session_markdown(valid: true, command: {len(command.encode())}, start: {a})
	var op: u32=9
	if kind==1: op=13
	if kind==2: op=14
	if kind==0: return false
	if md_request(op:, a: {a}, b: {b}, s: {lit(text)}, arg: {lit(value)}, kinds: b"", faces: b"", spoken: 0, edit w: w.as_mut_slice())!=0: return false
	let want={lit(want)}
	if w[0]<w[2] or w[0]-w[2]!=want.len: return false
	for j in 0..<want.len:
		if w[w[2]+j]!=as_u32(want[j]): return false
	return true
""")
    return '\n'.join(tests)

def check(work,mode='check'):
    work.mkdir(parents=True,exist_ok=True)
    result={}
    cases=vectors(work,mode)
    for name,policy,tests in [('observe','persist',(fixtures/'observe.lsrk').read_text()),
                              ('markdown','markdown',markdown_tests(cases))]:
        code,count=module(name,policy)
        src=work/(name+'.lsrk')
        src.write_text(code+tests)
        env=dict(os.environ)
        if sys.platform=='darwin':env['CCC_OVERRIDE_OPTIONS']='x-fuse-ld=lld'
        info=checked(subprocess.check_output([laser,'test',src,'--json','--native-timeout-ms','3600000'],cwd=work,env=env), [src])
        assert info['ok'] and info['passed']==tests.count('pub fn test_apple_'),info
        subprocess.run([laser,'build',src,'--target=wasm32','--release','--lean','-o',name+'.wasm'],cwd=work,check=True)
        wasm=int(subprocess.check_output(['node',root/'oracle/wasm.js',name+'.wasm'],cwd=work))
        assert wasm==info['passed']
        result[name]=dict(native=info['passed'],wasm=wasm,files=count,sha256=hashlib.sha256(src.read_bytes()).hexdigest())
    return result

if __name__=='__main__':
    print(check(Path(os.environ['CARGO_TARGET_DIR'])/'apple-session-clients', *sys.argv[1:]))

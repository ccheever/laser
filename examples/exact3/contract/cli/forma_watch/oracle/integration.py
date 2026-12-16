from pathlib import Path
import hashlib, json, os, re, shutil, subprocess, sys
base=Path(__file__).resolve().parent
rust=Path(os.environ['RUST_TREE']).resolve()
work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'forma-watch'
tree=work/'tree'
cli=tree/'contract/cli'
src=cli/'src'
adapter=base/'adapter'
def original(name):
    return (rust/'contract/cli/src'/('forma_'+name+'.rs')).read_text()
def splice(s,left,right,code):
    start=s.index(left)
    end=s.index(right,start+len(left))
    return s[:start]+code+'\n'+s[end:]
def install():
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=lambda p,n: ['target','.git'] if Path(p)==rust else [])
    (src/'fw.rs').write_text(binding_source())
    checksum=hashlib.sha256((work/'libwatch.a').read_bytes()).hexdigest()
    (src/'main.rs').write_text((rust/'contract/cli/src/main.rs').read_text()+'\nmod fw; // '+checksum+'\n')
    assert not (rust/'contract/cli/build.rs').exists()
    (cli/'build.rs').write_text('fn main(){println!("cargo:rerun-if-changed=build.rs");println!("cargo:rustc-link-search=native={}",env!("WATCH_LIB"));println!("cargo:rustc-link-lib=static=watch");}\n')
    s=splice(original('check'),'#[derive(Default)]\npub(super) struct Checker','/// What the background build reads',(adapter/'checker.rs').read_text())
    s=splice(s,'impl Checker {\n    /// A retention build made','#[cfg(test)]\nmod tests','')
    s=splice(s,'    match fingerprint(&job.dir','\n}', '''    let after = fingerprint(&job.dir,&job.inputs,&job.manifests)==job.print;
    match fw::cli_fw_build(true,after,built).unwrap() {
        1 => Outcome::Lost, 2 => Outcome::Built(true), 3 => Outcome::Built(false), _=>unreachable!()
    }''')
    s=splice(s,'pub(super) fn fingerprint_read(','/// Run `job`', (adapter/'fingerprint.rs').read_text())
    s=s.replace('use std::collections::HashMap;', '')
    s=splice(s,'#[derive(Clone, PartialEq)]\nenum Verdict', "/// The worker's ends",'')
    (src/'forma_check.rs').write_text(s)
    s=splice(original('walk'),'fn row_names(','#[cfg(test)]\nmod row_names_tests',(adapter/'names.rs').read_text())
    (src/'forma_walk.rs').write_text(retention_port(walk_port(s)))
    (src/'forma_scrub.rs').write_text(scrub_port(original('scrub')))
    import edit
    edit.attach(src)
    import controls
    controls.check_entries(src)

filters=['forma_'+x+'::' for x in ['limits','resolve_batch','scrub_fold','retention_reuse','walk_cache','serve::check','serve::walk','serve::scrub']]
focus=['-p','contract','--test','it','--bin','contract','--']+filters
full=['--no-fail-fast','-p','contract','-p','exact-agent-mcp','--']
def suite(name,args,where):
    log=work/(name+'.log')
    cmd=['cargo','test','--offline','--locked']+args+['--test-threads=2']
    e=dict(os.environ,WATCH_LIB=str(work),RUST_MIN_STACK='16777216')
    with log.open('w') as f:
        r=subprocess.run(cmd,cwd=where,env=e,stdout=f,stderr=subprocess.STDOUT)
    return parse_suite(name,log,cmd,r.returncode)

def parse_suite(name,log,cmd,exit_code):
    text=log.read_text(errors='replace')
    cases=re.findall(r'^test (\S+)(?: - should panic)? \.\.\. (ok|FAILED|ignored)',text,re.M)
    failed=sorted(n for n,status in cases if status=='FAILED')
    msgs=re.findall(r"^thread .*?panicked at .*\n(?:.*\n){0,3}",text,re.M)
    info=dict(command=' '.join(cmd),exit=exit_code,passed=sum(s=='ok' for _,s in cases),ignored=sum(s=='ignored' for _,s in cases),failed=failed,
              output=[m[:500].replace(str(tree),'$TREE').replace(str(rust),'$RUST_TREE').replace(os.environ['CARGO_TARGET_DIR'],'$TARGET') for m in msgs])
    print(name,info['exit'],info['passed'],len(failed),flush=True)
    if not cases or (exit_code and not failed): raise RuntimeError(text[-2400:])
    return info
def reset():
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=lambda p,n: ['target','.git'] if Path(p)==rust else [])
    for name in ['main','forma_walk','forma_check','forma_scrub']:
        path=src/(name+'.rs')
        shutil.copy(rust/'contract/cli/src'/path.name,path)
    for path in (src/'fw.rs',cli/'build.rs',cli/'tests/fw_watch_capture.rs'):
        assert not (rust/'contract/cli'/path.relative_to(cli)).exists()
        path.unlink(missing_ok=True)
    if not (tree/'.git').exists():
        subprocess.run(['git','init','-q'],cwd=tree,check=True)
        subprocess.run(['git','add','-f','.'],cwd=tree,check=True)

def run_side(side):
    os.environ['CARGO_PROFILE_TEST_OPT_LEVEL']='1'
    if side=='stock': reset()
    else: install()
    result={}
    for label,args in [('focus',focus),('full',full)]:
        result[label]=suite(side+'-'+label,args,tree)
        (work/(side+'.json')).write_text(json.dumps(result,indent=2)+'\n')
    return result

def walk_port(s):
    s=s.replace('digest(&b)','digest_of_bytes(&b)')
    s=splice(s,'    /// Whether what it read reads the same','\n}\n\nimpl Server','')
    s=splice(s,'        let fresh = match self.graph','        if fresh != Fresh::Same', '''        let fresh = match self.graph.borrow_mut().as_mut() {
            Some(w) => {
                let action=fw::cli_walk(asked,w.checked,true,w.once).unwrap();
                w.checked=asked;
                match action {0=>Fresh::Same,2=>Fresh::Stale,3=>w.fresh(&self.dir),_=>unreachable!()}
            }
            None => {assert_eq!(fw::cli_walk(asked,0,false,false).unwrap(),2); Fresh::Stale}
        };''')
    s=s.replace('(s, n) >= (began.as_secs() as i64, i64::from(began.subsec_nanos()))','fw::cli_fw_moved(s,n,began.as_secs() as i64, i64::from(began.subsec_nanos())).unwrap()')
    s=s.replace('f.design && (Some(&f.path) != app.as_ref() || package(&f.path))','fw::cli_params_design(f.design,Some(&f.path)==app.as_ref(),self.graph.sources.iter().filter(|s|s.path==f.path).count().try_into().unwrap()).unwrap()')
    s=splice(s,'        let package = |p: &PathBuf|','        for f in self','')
    s=splice(s,'            out.push_str(&f.path.to_string_lossy());','\n        }','            out.push_str(&fact_line(0,&f.path,&f.digest));')
    s=splice(s,'                into.push_str(&f.path.to_string_lossy());','\n            }','                into.push_str(&fact_line(0,&f.path,&f.digest));')
    s=splice(s,'                key.push_str(&path.to_string_lossy());','\n            }','                key.push_str(&fact_line(0,path,d.as_deref().unwrap_or("")));')
    s=splice(s,'        out.push_str(&format!("manifest','\n    }','        out.push_str(&fact_line(2,p,d));')
    s=splice(s,'        out.push_str(&format!("module','\n    }','        out.push_str(&fact_line(3,p,&format!("{t:?}")));')
    s=splice(s,'        format!(\n            "{}bindable','\n    }','''        let walk=self.walk();
        let mut dst=vec![0;walk.key.len()+15];
        let n=fw::cli_sources_key(walk.key.as_bytes(),contract::code_beside(&root),&mut dst).unwrap();
        dst.truncate(n.try_into().unwrap());
        String::from_utf8(dst).unwrap()''')
    s=s.replace('if params.0 != key {','if !fw::cli_app_params(params.0.as_bytes(),key.as_bytes()).unwrap() {')
    s=s.replace('if !matches!(&*slots, Some((of, _)) if std::rc::Rc::ptr_eq(of, &app)) {','if !fw::cli_slot_chains(slots.is_some(),u32::from(matches!(&*slots,Some((of,_)) if std::rc::Rc::ptr_eq(of,&app))),1).unwrap() {')
    s=s.replace('        out.sort();\n        out', '''        let order=watch_order(out.iter().map(|(p,t)|(p.as_path(),t.as_deref())),false);
        let mut rows:Vec<_>=out.into_iter().map(Some).collect();
        order.into_iter().map(|i|rows[i as usize].take().unwrap()).collect()''')
    s=s.replace('            paths.sort();\n            paths.dedup();','''            let order=watch_order(paths.iter().map(|p|(p.as_path(),None)),true);
            let paths:Vec<_>=order.into_iter().map(|i|paths[i as usize]).collect();''')
    s=splice(s,'        let key = format!(\n            "{}{}"', '        let mut params =', '''        let key=params_key(&self.sources_key(),&self.walk().params_design(&self.dir));''')
    assert 'paths.sort()' not in s and 'out.sort()' not in s
    return s+'\n'+(adapter/'walk.rs').read_text()+'\n'+(base/'order_adapter.rs').read_text()

def scrub_port(s):
    s=s.replace('request["open"] == json!(true) || self.scrub.as_ref().is_none_or(|b| b.files != seen)',
                'fw::cli_scrub_fold(request["open"]==json!(true),self.scrub.is_some(),self.scrub.as_ref().is_some_and(|b| b.files==seen)).unwrap()')
    s=splice(s,'            let stale: Vec<&String>','            if !stale.is_empty()', '            let stale=stale_files(&snap,&seen);')
    s=splice(s,'        if let Some((file, _)) = ops.iter()', '            return Err(','''        let mut ids=Ids::default();
        let targets:Vec<_>=ops.iter().map(|(f,_)|ids.id(f)).collect();
        let files:Vec<_>=base.files.keys().map(|f|ids.id(f)).collect();
        if let Some((file,_))=ops.get(fw::cli_fw_unopened(&targets,&files).unwrap() as usize) {''')
    s=splice(s,'        let class = match known','        let files = files_json', '''        let verify=request["verify"]==json!(true);
        let flags=fw::cli_fw_frame(known,verify,!verify || std::rc::Rc::ptr_eq(&base.params,&self.app_params())).unwrap();
        let class=if flags&1!=0 {exact_forma::Class::Rebuild.name()} else {planned.class.name()};''')
    s=s.replace('if !std::rc::Rc::ptr_eq(&base.params, &self.app_params()) {','if flags==4 {')
    s=s.replace('if verify {','if flags&6!=0 {')
    s=splice(s,'        if *key != self.sources_key()', '        let Some((_, after, _))','''        if !fw::cli_fw_rows(*key==self.sources_key(),rows.is_empty(),contract,self.checker.seen_failed(retention)).unwrap() {
            return Ok(());
        }''')
    s=splice(s,'        let mut touched: Vec<String>', '        if touched.is_empty()', '''        let was=old.and_then(|t|exact_forma::parse(t).ok());
        let (touched,_)=touched_names(&self.design,planned,Some(was.as_ref().map(names)),Some(Some(names(&parsed))),false);''')
    s=splice(s,'        let known = view.first.is_none()', '        let row = known','''        let passed=self.checker.seen_passed(retention);
        let reaches=view.first.is_none() && view.reused && passed && left.reaches(&touched,folded);
        let known=fw::cli_fw_diagnostic(view.first.is_some(),view.reused,passed,reaches).unwrap()==2;''')
    s=s.replace('t.role.is_some() && t.values.windows(2).any(|w| w[0].css() != w[1].css())','''{
                        let mut ids=Ids::default();
                        let css:Vec<_>=t.values.iter().map(|v|ids.id(&v.css())).collect();
                        fw::cli_fw_varies(t.role.is_some(),&css).unwrap()
                    }''')
    s=splice(s,'        let mut touched: Vec<&str>', '        let names = |text: &str|','')
    s=splice(s,'        let mut every = false;', '            let mut all =','''        let (tokens,every)=touched_names(&self.design,planned,was,now,true);
        let touched:Vec<_>=tokens.iter().map(String::as_str).collect();
        let actions=fw::cli_write_checks(false,!app.packages.is_empty(),chains.is_some(),self.rows.is_some(),
            folded.is_some(),!touched.is_empty(),every,!app.tokens.is_empty()).unwrap();
        if actions&4!=0 {
            let chains=chains.as_ref().unwrap();
            let (path,folding)=folded.as_ref().unwrap();''')
    s=s.replace('if !axis.is_empty() {','if fw::cli_write_checks(!axis.is_empty(),false,false,false,false,false,false,false).unwrap()==1 {')
    s=s.replace('if !app.packages.is_empty() || chains.is_some() || self.rows.is_some() {','if fw::cli_write_checks(false,!app.packages.is_empty(),chains.is_some(),self.rows.is_some(),false,false,false,false).unwrap()&2!=0 {')
    s=s.replace('if let Some((_, after)) = &folded {','if actions&8!=0 { let (_,after)=folded.as_ref().unwrap();')
    s=s.replace('if !app.tokens.is_empty() {','if actions&16!=0 {')
    return s+'\n'+(adapter/'scrub.rs').read_text()

def retention_port(s):
    s=splice(s,'    let fold = |name: &str|','\n}',(adapter/'fields.rs').read_text())
    return s+'\n'+(adapter/'retention.rs').read_text()

def binding_source():
    # Only count a completed ABI crossing. Normal suite runs leave this off.
    code=(work/'abi/watch.rs').read_text()
    def inject(m):
        return m[0]+'''
    if let Some(path)=std::env::var_os("FW_SUCCESS_LOG") {
        static SEEN:std::sync::Once=std::sync::Once::new();
        SEEN.call_once(||{
        use std::io::Write;
        let mut file=std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
        file.write_all(b"'''+m[1]+'''\\n").unwrap();
        });
    }
'''
    code=re.sub(r'pub fn (cli_\w+)\([^\n]+\n[\s\S]*?LaserError::from_status\(st\)\?;',inject,code)
    assert code.count('FW_SUCCESS_LOG')==code.count('pub fn cli_')
    return code+'\n'+(adapter/'pool.rs').read_text()

def trace():
    log=(work/'adapted-focus.log').read_text()
    path=re.search(r'Running tests/it/main.rs \(([^\n]+)\)',log)[1]
    binary=re.search(r'Running unittests src/main.rs \(([^\n]+)\)',log)[1]
    calls={}
    private={}
    for name in re.findall(r'^test (forma_\S+) \.\.\. ok$',log,re.M):
        unit=name.startswith('forma_serve::')
        success=work/'success.log'
        success.unlink(missing_ok=True)
        e=dict(os.environ,EXACT_ROOT=str(tree),FW_SUCCESS_LOG=str(success),RUST_MIN_STACK='16777216')
        r=subprocess.run([binary if unit else path,'--exact',name],cwd=cli,env=e,capture_output=True,text=True)
        if r.returncode or '1 passed' not in r.stdout: raise RuntimeError(r.stdout[-900:]+r.stderr[-400:])
        hits=success.read_text().splitlines() if success.exists() else []
        (private if unit else calls)[name]=sorted(set(hits))
        print(name,len(hits),flush=True)
    assert calls and len(private)==9
    (work/'private.json').write_text(json.dumps(private,indent=1)+'\n')
    (work/'trace.json').write_text(json.dumps(calls,indent=1)+'\n')
    return calls

if __name__=='__main__':
    for step in sys.argv[1:]:
        if step=='capture':
            import capture
            os.environ['CARGO_PROFILE_TEST_OPT_LEVEL']='1'
            capture.run()
        elif step=='trace':trace()
        else:run_side(step)

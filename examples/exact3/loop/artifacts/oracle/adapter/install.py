from pathlib import Path
import shutil, re

src = Path('oracle/adapter')

def splice(file, first, next_item, body):
    s=file.read_text()
    start=s.index(first)
    stop=s.index(next_item,start) if next_item else len(s)
    file.write_text(s[:start]+body+'\n'+s[stop:])

def install(root,work):
    hourly=root/'loop/src/hourly'
    abi=hourly/'art_abi.rs'
    bindings=(work/'abi/artifacts.rs').read_text()
    def reached(m):
        return m[0]+'\n    #[cfg(test)] super::artifact_reached("'+m[1]+'");'
    abi.write_text(re.sub(r'pub fn (lo_artifacts_\w+)\([^\n]*\{',reached,bindings)+(src/'reach.rs').read_text())
    path=hourly/'artifacts.rs'
    path.write_text(path.read_text()+'\n#[path="art_abi.rs"] mod art_abi;\n')
    shutil.copyfile(src/'evidence.rs',hourly/'artifacts/evidence.rs')
    ws=hourly/'artifacts/workspaces.rs'
    splice(ws,'pub(crate) fn relative_manifest','fn tracked_path','''
pub(crate) fn relative_manifest(text: &str) -> Option<PathBuf> {
    let mut path = vec![0; text.len()];
    let len = super::art_abi::lo_artifacts_relative(text.as_bytes(), &mut path).unwrap();
    if len == u32::MAX {return None}
    path.truncate(len as usize);
    Some(String::from_utf8(path).unwrap().into())
}''')
    splice(ws,'pub(crate) fn directory',None,'''
pub(crate) fn directory(workspace: &Path) -> String {
    let mut dst = [0; 64];
    assert_eq!(super::art_abi::lo_artifacts_directory(workspace.to_str().unwrap().as_bytes(), &mut dst).unwrap(), 64);
    std::str::from_utf8(&dst).unwrap().to_owned()
}''')
    build=root/'loop/build.rs'
    build.write_text(build.read_text().replace('fn main() {','fn main() {\n    println!("cargo:rustc-link-search=native='+str(work)+'");\n    println!("cargo:rustc-link-lib=static=art");'))
    splice(path,'impl Cargo {','const CARGO_VALUE_FLAGS', 'impl Cargo { fn workspace_test(&self) -> bool { self.workspace_test } }')
    path.write_text(path.read_text().replace('struct Cargo {','struct Cargo {\n    workspace_test: bool,'))
    splice(path,'fn parse(text:', 'fn has_target_selector(', (src/'cargo.rs').read_text())
    splice(path,'    pub fn key(', '    pub fn cacheable(', (src/'key.rs').read_text())
    splice(path,'        self.native_cache = unit.', '    /// Whether ',"""
        let mut flags = 0;
        for r in unit.into_iter().flat_map(|u| &u.exclusive) {
            flags |= art_abi::lo_artifacts_cache(r.as_bytes(),true).unwrap();
        }
        for r in resources {
            flags |= art_abi::lo_artifacts_cache(r.as_bytes(),false).unwrap();
        }
        self.native_cache=flags&1!=0;
        self.device_recipe=flags&2!=0;
        self.carrier_cache=flags&4!=0;
    }""")
    splice(ws,'fn tracked_path','pub(crate) fn identify',(src/'discovery.rs').read_text())
    splice(ws,'    let tracked = listing.','    let mut projects', '    let tracked = listing;')
    splice(ws,'        unit.workspaces.mismatched = if','    Ok(())',"""
        let flags=super::art_abi::lo_artifacts_identify(
            check_root.map_or(&b""[..], |p| p.as_os_str().as_encoded_bytes()),
            prepare_root.map_or(&b""[..], |p| p.as_os_str().as_encoded_bytes()),
            check_root.is_some(),prepare_root.is_some(),has_prepare,
            prepare.as_ref().is_some_and(|c| c.manifest.is_some()),
            unit.prepare.is_some() && unit.builds.is_none() && unit.exclusive.is_empty(),
            prepare.as_ref().is_some_and(|c| c.words[1]=="build")).unwrap();
        unit.workspaces.mismatched=flags&1!=0;
        if flags&1==0 {
            unit.workspaces.check=(flags&2!=0).then(|| check_root.unwrap().into());
            if flags&4!=0 {
                unit.workspaces.shell_prepare=(flags&8!=0).then(||prepare_root.unwrap().into());
            }
        }
    }""")
    splice(path,'            let script = format!(', '            command\n', '''
            let script = artifact_guard_script(0, "", "", "", false);''')
    splice(path,'const PRIVATE_CARGO:', '/// A row cannot silently', '''
fn artifact_guard_script(kind: u32, root: &str, directory: &str, real: &str, declared: bool) -> String {
    let mut n=16384;
    loop {
        let mut dst=vec![0; n];
        let used=art_abi::lo_artifacts_script(kind,root.as_bytes(),directory.as_bytes(),real.as_bytes(),
            declared,cfg!(debug_assertions),&mut dst).unwrap();
        if used==u32::MAX {n=evidence::grow(n);continue}
        dst.truncate(used as usize);
        return String::from_utf8(dst).unwrap();
    }
}
''')
    splice(path,'        let quote = |s:', '        let cargo = directory', '''
        #[cfg(debug_assertions)]
        let audit=directory.path().join("audit");
        let script=artifact_guard_script(1, &physical.to_string_lossy(),
            &directory.path().to_string_lossy(),real.trim(),declared);''')
    splice(path,'            let path = quote(', '            std::fs::write(&xcrun', '''
            let script=artifact_guard_script(2,"","",inherited_path.to_str().ok_or("PATH is not UTF-8")?,false);''')
    loop='        for (path, cwd, env, header) in &self.runs {'
    path.write_text(path.read_text().replace(loop,'        let mut artifact_rows=artifact_output(&total,0).to_vec();\n'+loop))
    splice(path,'            total.elapsed_ms += output.elapsed_ms;', '            total.log.push_str(header);',
           '            let stopped=folded(&mut artifact_rows,&mut total,&output,false);')
    splice(path,'            if total.timed_out {', '        Ok(total)', '''
            if stopped {return Ok(total)}
        }
        if let Some(docs)=&self.documentation {
            folded(&mut artifact_rows,&mut total,docs,true);
            let mut dst=vec![0;docs.log.len()+1];
            let used=art_abi::lo_artifacts_documentation(docs.log.as_bytes(),docs.success,&mut dst).unwrap();
            total.log.push_str(std::str::from_utf8(&dst[..used as usize]).unwrap());
        }''')
    splice(path,'        let text = std::fs::read_to_string(&self.audit)', '    pub(super) fn shell_command(','''
        let mut counts=[0;2];
        let log=std::fs::read(&self.audit).unwrap_or_default();
        assert!(art_abi::lo_artifacts_counts(&log,&mut counts).unwrap());
        (counts[0],counts[1])
    }
    pub fn shell(&self, text:&str, deadline:Instant)->Result<Output,String>{
        artifact_effect(self,Some((text,deadline)))
    }
    pub(super) fn finish(mut self)->Result<(),String>{
        self.reaped=true;
        artifact_effect(&self,None).map(drop)
    }''')
    path.write_text(path.read_text().replace('let _ = crate::process::reap_child_groups(&self.directory.path().join("groups"));','let _=artifact_effect(self,None);')+'\n'+(src/'lifetime.rs').read_text())
    splice(path,'        if cargo.manifest.is_some() != workspace.is_some()', '        let output = PhaseError::output(program(command, deadline)?', '''
        let (flags,argv)=artifact_plan(text,workspace.is_some(),target.is_some(),false);
        if flags&2!=0 {
            return Err("artifact-workspace: use a tracked manifest in another workspace".into());
        }
        let mut command=Self::cargo(root,target);
        command.args(argv).envs(&cargo.env);
''')
    path.write_text(path.read_text().replace('!cargo.words.iter().any(|w| w == "--doc")','flags&4==0').replace('if cargo.words.iter().any(|w| w == "--doc") {','if flags&4!=0 {'))
    splice(path,'        let metadata: serde_json::Value', '        if !cargo.run && !cargo.build_only', (src/'metadata.rs').read_text())
    splice(path,'        let mut binaries = Env::new();','        Ok(result)',(src/'products.rs').read_text())
    path.write_text(path.read_text().replace('type Env = BTreeMap<String, String>;', 'type Env = Vec<(String,String)>;')
        .replace('binaries: Env,','binaries: String,')
        .replace('.envs(&cargo.env)', '.envs(cargo.env.iter().map(|(k,v)|(k,v)))')
        .replace('.envs(env).args(&self.args)', '.envs(env.iter().map(|(k,v)|(k,v))).args(&self.args)')
        .replace('serde_json::to_string(&plan.binaries).map_err(|e| e.to_string())?', 'plan.binaries')
        .replace('.get("RUSTUP_TOOLCHAIN")','.iter().rev().find(|p|p.0=="RUSTUP_TOOLCHAIN").map(|p|&p.1)')
        .replace('env.get("RUST_TEST_THREADS")','env.iter().rev().find(|p|p.0=="RUST_TEST_THREADS").map(|p|&p.1)')
        +'\n'+(src/'diagnostic.rs').read_text())
    splice(path,'        if !cargo.run && !cargo.build_only && !has_target_selector(', '            let docs = PhaseError::output', '''
        if flags&8!=0 && has_doctests {
            let mut docs=Self::cargo(root,target);
            docs.envs(cargo.env.iter().map(|(k,v)|(k,v))).args(artifact_plan(text,workspace.is_some(),target.is_some(),true).1);''')
    splice(path,'        parse(text).is_some_and(|c| c.words[1] == "build"', '    pub fn prepare(', '''
        artifact_plan(text,false,true,false).0&32!=0
    }''')
    path.write_text(path.read_text()+'\n'+(src/'plan.rs').read_text())
    splice(path,'    let mut targets = BTreeMap::<String, std::collections::BTreeSet<String>>::new();','fn capture_before(', (src/'targets.rs').read_text())

import shutil
from pathlib import Path
from workspace import reset,tool

def sub(s,start,end,value):
    a=s.index(start)
    b=s.index(end,a)
    return s[:a]+value+s[b:]

def body(s,name,value):
    a=s.index('fn '+name+'(')
    indent=s[s.rfind('\n',0,a)+1:a]
    indent=indent[:len(indent)-len(indent.lstrip())]
    a=s.index('{',a)
    b=s.index('\n'+indent+'}',a)
    return s[:a+1]+'\n'+value+'\n'+s[b:]

def install():
    reset()
    (tool/'build.rs').write_text('''fn main(){
        println!("cargo:rerun-if-env-changed=PREBUILT_NATIVE");
        let dir=std::env::var("PREBUILT_NATIVE").unwrap();
        println!("cargo:rerun-if-changed={dir}/libprebuilt.a");
        println!("cargo:rustc-link-search=native={dir}");
        println!("cargo:rustc-link-lib=static=prebuilt");
    }''')
    here=Path('oracle/adapter')
    # Connect the private lock only in the disposable crate. Both the
    # preclaimed and the deferred paths use the same affine owner.
    p=tool/'src/build/publication.rs'
    s=p.read_text().replace('_output: fs::File,','_output: super::prebuilt::OutputLoan,')
    s=s.replace('    lock: fs::File,','    pub(super) lock: super::prebuilt::OutputLoan,')
    s=body(s,'claim','        Ok(Self{path,lock:super::prebuilt::OutputLoan::acquire(path)?})')
    p.write_text(s)
    p=tool/'src/build/prebuilt.rs'
    s=p.read_text().replace('use sha2::{Digest, Sha256};',(here/'bridge.rs').read_text())
    s=s.replace('Output::<Sha256>', 'Output::<sha2::Sha256>')
    s+=(here/'metadata.rs').read_text()+(here/'output.rs').read_text()
    from adapter.stamp import before_claim
    s=before_claim(s)
    s=s.replace('    Ok(Publication::new(', '    output.lock.publish()?;\n    Ok(Publication::new(')
    s=s.replace('let metadata: serde_json::Value = serde_json::from_str(&run(', 'let raw = run(')
    s=sub(s,'    )?)\n    .map_err(|e| e.to_string())?;\n    let packages = metadata', '    let mut args = strings(&[\n        "-C",',"""
    )?;
    let (roots,member_bytes)=k_graph(&raw,workspace,names)?;
""")
    s=s.replace('args.extend(roots.iter().map(|p| p.display().to_string()));','args.extend(roots);')
    s=sub(s,'    hash.update((membership.len()', '    let files = run("git"', '    hash.update(member_bytes);\n')
    s=body(s,'links','''
        let bytes=k_bytes(|buf|k::at_prebuilt_links(lists,buf));
        let n=u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize;
        let (h,swift)=bytes[4..].split_at(n);
        (String::from_utf8(h.to_vec()).unwrap(),String::from_utf8(swift.to_vec()).unwrap())''')
    s=body(s,'authored_inert','''
        let mut rows=Vec::with_capacity(3*plan.bindings.iter().count());
        for b in plan.bindings.iter() {
            rows.push(b.kind as u8);
            rows.extend(b.id.to_le_bytes());
        }
        k::at_prebuilt_inert(&rows).unwrap()''')
    for name in ('draws','calls'):
        s=body(s,name,f'k::at_prebuilt_{name}(self as u32).unwrap()')
    s=body(s,'for_plan','''
        let count=crate::selection::app_sources(bytes)?.len();
        Ok([Self::Core,Self::Calls,Self::Canvas,Self::CanvasCalls][k::at_prebuilt_kind(draws,count as u64).unwrap() as usize])''')
    s=body(s,'rust_flags','k_text(|dst|k::at_prebuilt_rust_flags(self.kind as u32,measure,dst))')
    for name,m in [('swift_defines',0),('ordinary_swift_flags',1)]:
        s=body(s,name,f'''k_text(|dst|k::at_prebuilt_ordinary(self.kind as u32,{m},dst))
            .split(' ').map(str::to_owned).collect::<Vec<_>>().into_iter()''')
    s=body(s,'swift_flag_selection','''
        let mut raw=vec![];
        let mut ends=vec![];
        for s in args {raw.extend_from_slice(s.as_bytes()); ends.push(raw.len().try_into().unwrap());}
        k_text(|dst|k::at_prebuilt_swift(&raw,&ends,dst))''')
    s=sub(s,'fn cargo_home(', 'fn hash_framed(', (here/'environment.rs').read_text())
    s=sub(s,'    let env: BTreeMap<std::ffi::OsString','    let sdk = sdk_tool',"""
    let env:EnvRows=std::env::vars_os().collect();
    let rows=k_env(&env);
    let cargo_home=k_home(workspace,&env,&rows);
    k_build_inputs(&mut hash,workspace,&env,&rows,cargo_home.as_deref(),&read)?;
""")
    s=sub(s,'fn hash_build_inputs(\n','    cargo_home: Option<&Path>,',"""
fn k_build_inputs(hash:&mut Sha256, workspace:&Path, env:&EnvRows, rows:&[u32],
""")
    s=sub(s,'    for (name, value) in env {','    hash_framed(hash, b"prebuilt-cargo',"""
    for &index in &rows[2..] {
        let (name,value)=&env[index as usize];
        hash.frame(name.as_encoded_bytes());
        hash.frame(value.as_encoded_bytes());
    }
""")
    s=body(s,'digest','''
        let mut dst=[0;64];
        assert!(k::at_prebuilt_digest(bytes,&mut dst).unwrap());
        String::from_utf8(dst.to_vec()).unwrap()''')
    s=body(s,'hash_framed','hash.frame(bytes);')
    s=body(s,'hash_files','''
        let mut rows=vec![0;files.as_bytes().iter().filter(|&&b|b==0).count()+1];
        let n=k::at_prebuilt_files(files.as_bytes(),&mut rows).unwrap();
        if n<0 {return Err("resident file list capacity".into());}
        for &row in &rows[..n as usize] {
            let file=&files[row as u32 as usize..][..(row>>32) as usize];
            hash.frame(file.as_bytes());
            let bytes=read(&workspace.join(file)).map_err(|e|format!("host input {file}: {e}; restore the input before rebuilding"))?;
            hash.frame(&bytes);
        }
        Ok(())''')
    s=sub(s,'        let version = match self.kind','        input_key(',
          '        let version=k_text(|dst|k::at_prebuilt_version(self.kind as u32,dst));\n')
    p.write_text(s)
    p=tool/'src/build/prebuilt_local.rs'
    s=body(p.read_text(),'ordinary_swift_selection','k_text(|dst|k::at_prebuilt_ordinary(self.kind as u32,2,dst))')
    s=s.replace('let env: BTreeMap<_, _>', 'let env: EnvRows').replace('cargo_home(&workspace_root, &env)', 'k_home(&workspace_root, &env, &k_env(&env))')
    s=sub(s,'        if output.status.code()', '\n    }\n\n    fn work_path','''
        match k::at_prebuilt_running(output.status.code().unwrap_or(-1),&output.stdout,self.process.as_bytes()).unwrap(){
            0=>Ok(false),1=>Ok(true),_=>Err("cannot inspect the host builder; check ps".into())
        }''')
    s=s.replace('struct HostBuild {','struct HostBuild {\n    job:[u64;6],')
    s=sub(s,'        let _ = fs::remove_dir_all(&self.pending);','\n    }\n}', '''
        if self.job[0]==14 {assert_eq!(k::at_prebuilt_lease(&mut self.job,14,2,0).unwrap(),17);}
        assert_eq!(self.job[0],17);
        let _=fs::remove_dir_all(&self.pending);
        assert_eq!(k::at_prebuilt_lease(&mut self.job,17,0,0).unwrap(),18);''')
    s=sub(s,'    fn publish(self, host:', '\n}\n\nfn claim_host_build', (here/'publish.rs').read_text())
    s=s.replace('#[derive(serde::Serialize, serde::Deserialize)]','#[cfg_attr(test, derive(serde::Deserialize))]')
    s+=(here/'holder.rs').read_text()
    s=body(s,'commit_inputs',(here/'commit_inputs.rs').read_text())
    s=body(s,'claim_host_build_with',(here/'claim.rs').read_text())
    s=body(s,'workspace','''
        let parent=work.parent();
        let mut action=k::at_prebuilt_workspace(0,parent.is_some()).unwrap();
        loop {
            let result=match action {
                0=>return Ok(()),
                1=>fs::create_dir_all(parent.unwrap()),
                2=>fs::create_dir(work),
                3=>return Err("host workspace needs a parent directory".into()),
                _=>unreachable!()
            };
            action=k::at_prebuilt_workspace(action,result.is_ok()).unwrap();
            if action==4 {return Err(format!("cannot create host workspace {}: {}; repair its parent directory or remove an abandoned workspace",work.display(),result.unwrap_err()).into())}
        }''')
    s=sub(s,'    let actual = digest(', '        return Err(','''
    let raw=fs::read(host.join("Hello.app/Hello")).map_err(|e|e.to_string())?;
    if !k::at_prebuilt_validate(expected.as_bytes(),&raw).unwrap() {
''')
    p.write_text(s)
    p=tool/'src/build/dev_host.rs'
    shutil.copyfile(here/'dev_host.rs',p)
    p=tool/'src/build/prebuilt.rs'
    p.write_text(p.read_text().replace('mod k {','pub(super) mod k {'))
    import controls
    controls.guard()

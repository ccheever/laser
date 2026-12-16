fn declared_sources(package:&str)->Vec<&'static str>{
    let encoded=ci::write(|dst|ci::at_catalogue_sources(package.as_bytes(),dst));
    if encoded.is_empty(){return vec![]}
    encoded.split('\0').map(|path|match path{
        // INTERN_K_LITERALS
        _=>panic!("unknown K source path"),
    }).collect()
}

fn build_environment(name:&OsStr)->bool{
    ci::at_catalogue_build_environment(name.as_encoded_bytes()).unwrap()
}

pub(super) fn recipe_bypass(args:&[String])->Option<&'static str>{
    let (data,ends)=ci::encode(args);
    ci::reason(ci::at_catalogue_recipe_bypass(&data,&ends).unwrap())
}

pub(super) fn environment_bypass(name:&OsStr,value:&OsStr,tool_roots:[&Path;2])->Option<&'static str>{
    let call=|outside|ci::at_catalogue_environment(name.as_encoded_bytes(),value.as_encoded_bytes(),outside).unwrap();
    let code=call(true);
    ci::reason(if matches!(code,2|3) && !outside_toolchain(value,tool_roots){call(false)}else{code})
}

pub(super) fn archive_key(common:&Hash,sources:&Hash,args:&[String])->String{
    let (data,ends)=ci::encode(args);
    let key=ci::write(|dst|ci::at_catalogue_archive_key(common,sources,&data,&ends,dst));
    assert_eq!(key.len(),64);
    key
}

    pub(super) fn key(&self,package:&str,target:&str,args:&[String])->String{
        let (data,ends)=ci::encode(args);
        let bypass=ci::at_catalogue_bypassed(&self.job).unwrap();
        let (p,t)=if bypass{(&[0;32],&[0;32])}else{(&self.packages[package].hash,&self.targets[target].0)};
        let key=ci::write(|dst|ci::at_catalogue_key(bypass,&self.digests[self.job[0].common as usize],p,t,&data,&ends,dst));
        assert_eq!(key.len(),64);
        key
    }

fn loader_paths(workspace:&Path,target:Option<&Path>,value:&OsStr,dispatcher:Option<Dispatcher>)->Vec<PathBuf>{
    let rows:Vec<_>=std::env::split_paths(value).collect();
    let mut raw=Vec::new();
    let mut abs=Vec::new();
    let mut ends=Vec::new();
    for path in &rows{
        raw.extend_from_slice(path.as_os_str().as_encoded_bytes());
        abs.extend_from_slice(workspace.join(path).as_os_str().as_encoded_bytes());
        ends.extend([u32::try_from(raw.len()).unwrap(),u32::try_from(abs.len()).unwrap()]);
    }
    let home=std::env::var_os("HOME").map(|s|PathBuf::from(s).join("lib"));
    let root=dispatcher.as_ref().map(|d|d.target.as_path());
    let parent=dispatcher.as_ref().and_then(|d|d.executable.as_deref()).and_then(Path::parent);
    let options=u32::from(root.is_some())|(u32::from(parent.is_some())<<1)|(u32::from(target.is_some())<<2)|(u32::from(home.is_some())<<3);
    fn bytes(p:Option<&Path>)->&[u8]{p.map_or(&[],|p|p.as_os_str().as_encoded_bytes())}
    let mut keep=vec![0;rows.len()];
    let n=ci::at_catalogue_loader(&raw,&abs,&ends,bytes(Some(&workspace.join("target"))),bytes(target),bytes(root),
        bytes(root.map(|p|p.join("hourly/prebuilt-artifacts")).as_deref()),bytes(parent),bytes(home.as_deref()),options,&mut keep).unwrap();
    assert_eq!(n as usize,rows.len());
    rows.into_iter().zip(keep).filter(|(_,k)|*k!=0).map(|(p,_)|p).collect()
}

fn only_rustflags(config:&str)->bool{
    ci::config(config.as_bytes(),2)==1
}

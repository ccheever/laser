type EnvRows=Vec<(std::ffi::OsString,std::ffi::OsString)>;
fn k_env(env:&EnvRows)->Vec<u32>{
    let mut flat=Vec::new();
    let mut ends=Vec::new();
    for (k,_) in env {
        flat.extend_from_slice(k.as_encoded_bytes());
        ends.push(flat.len().try_into().unwrap());
    }
    let mut rows=vec![0;env.len()+2];
    let n=k::at_prebuilt_environment(&flat,&ends,&mut rows).unwrap();
    rows.truncate(n.try_into().unwrap());
    rows
}
fn k_home(workspace:&Path,env:&EnvRows,rows:&[u32])->Option<PathBuf>{
    env.get(rows[0] as usize).map(|r|PathBuf::from(&r.1))
        .or_else(||env.get(rows[1] as usize).map(|r|PathBuf::from(&r.1).join(".cargo")))
        .map(|p|workspace.join(p))
}
#[cfg(test)]
fn hash_build_inputs(hash:&mut Sha256,workspace:&Path,env:&BTreeMap<std::ffi::OsString,std::ffi::OsString>,
    cargo_home:Option<&Path>,read:impl Fn(&Path)->std::io::Result<Vec<u8>>)->Result<()> {
    let raw=env.clone().into_iter().collect();
    k_build_inputs(hash,workspace,&raw,&k_env(&raw),cargo_home,read)
}
#[cfg(test)]
fn cargo_home(workspace:&Path, env:&BTreeMap<std::ffi::OsString,std::ffi::OsString>)->Option<PathBuf> {
    let raw=env.clone().into_iter().collect();
    k_home(workspace,&raw,&k_env(&raw))
}

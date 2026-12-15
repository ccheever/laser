pub(super) struct CompilerInputs(Vec<PathBuf>);

impl CompilerInputs {
    pub(super) fn read(app:&Path)->Result<Self,String>{
        let root=app.canonicalize().map_err(|e|e.to_string())?;
        let graph=contract::source_graph(&root.join("app.contract"));
        if let Some(error)=graph.errors.first(){return Err(error.to_string())}
        let mut bytes=vec![];
        let mut rows=vec![];
        let mut paths=vec![];
        let mut collect=|path:&Path,keep:bool|->Result<(),String>{
            if let Ok(local)=path.strip_prefix(&root) {
                let start=bytes.len();
                for component in local.components(){
                    bytes.extend_from_slice(component.as_os_str().as_encoded_bytes());
                    bytes.push(0);
                }
                rows.extend([u32::try_from(start).map_err(|_|"oversize path store")?,
                    u32::try_from(bytes.len()-start).map_err(|_|"oversize path")?,u32::from(keep)]);
                paths.push(local.to_owned());
            }
            Ok(())
        };
        for source in graph.sources {collect(&source.path,true)?}
        for path in graph.consulted {collect(&path,path.is_file())?}
        let mut order=vec![0;paths.len()];
        let n=k::ios_inputs(&bytes,&rows,&mut order).unwrap();
        order.truncate(n.try_into().map_err(|_|"invalid compiler input set")?);
        Ok(Self(order.into_iter().map(|i|std::mem::take(&mut paths[i as usize])).collect()))
    }

    pub(super) fn check(&self,root:&Path)->Result<(),String>{
        let count=u32::try_from(self.0.len()).map_err(|_|"too many compiler inputs")?;
        let mut regular=false;
        let mut error=None;
        let (mut step,mut i)=(0,0);
        loop {
            step=k::ios_check_input(step,error.is_none(),regular,i,count).unwrap();
            match step {
                0=>return Ok(()),
                1=>match root.join(&self.0[i as usize]).metadata(){
                    Ok(m)=>regular=m.is_file(),
                    Err(e)=>error=Some(e)
                },
                2=>error=fs::File::open(root.join(&self.0[i as usize])).err(),
                3=>{i+=1;step=0;}
                4|5=>{
                    let e=error.unwrap_or_else(||std::io::Error::other("expected a file"));
                    return Err(format!("captured compiler input {}: {e}; restore it or close and reopen the iOS host",self.0[i as usize].display()))
                }
                _=>unreachable!()
            }
        }
    }
}

struct Paths {
    values:Vec<PathBuf>,
    ids:Vec<u32>,
}
impl Paths {
    fn new()->Self {Self{values:vec![],ids:vec![0;8]}}
    fn push(&mut self,path:PathBuf,unique:bool)->bool {
        let id=self.values.iter().position(|p|p==&path).unwrap_or_else(||{
            self.values.push(path);
            self.values.len()-1
        });
        loop {
            match fw::cli_fingerprint(&mut self.ids,id.try_into().unwrap(),unique).unwrap() {
                -1=>self.ids.resize(self.ids.len().saturating_mul(2).min(u32::MAX as usize),0),
                0=>return false,
                1=>return true,
                _=>unreachable!()
            }
        }
    }
    fn pop(&mut self)->Option<&Path>{
        match fw::cli_fingerprint(&mut self.ids,u32::MAX,false).unwrap() {
            -4=>None,
            id=>Some(&self.values[usize::try_from(id).unwrap()])
        }
    }
}
pub(super) fn fingerprint_read(dir:&Path,inputs:&[PathBuf],digests:&[String],facts:&str)->String {
    let mut result=String::new();
    for (p,d) in inputs.iter().zip(digests) {
        result.push_str(&super::walk::fact_line(1,p,d));
    }
    result.push_str(facts);
    let mut stack=Paths::new();
    let mut seen=Paths::new();
    stack.push(dir.to_owned(),true);
    for p in inputs {
        if fw::cli_fw_external(p.starts_with(dir),p.starts_with(dir.join("node_modules"))).unwrap() {
            if let Some(root)=p.ancestors().skip(1).find(|d|d.join("package.json").is_file()) {
                stack.push(root.to_owned(),true);
            }
        }
    }
    let mut lines=vec![];
    let mut ends=vec![0];
    while let Some(d)=stack.pop(){
        if !seen.push(d.canonicalize().unwrap_or_else(|_|d.to_owned()),true){continue}
        let Ok(entries)=std::fs::read_dir(d) else {continue};
        for e in entries.flatten(){
            if !fw::cli_fw_visit(e.file_name().as_encoded_bytes()).unwrap(){continue}
            let path=e.path();
            let Ok(m)=path.symlink_metadata() else {continue};
            let (kind,to,target)=if m.is_symlink(){
                let to=path.read_link().unwrap_or_default();
                let t=path.metadata().ok();
                (match &t {None=>4,Some(f) if f.is_dir()=>3,_=>2},to,t)
            } else {(u32::from(m.is_dir()),PathBuf::new(),Some(m))};
            if kind==1 || kind==3 {stack.push(path.clone(),false);}
            let len=target.as_ref().map_or(0,|f|f.len());
            let t=target.and_then(|f|f.modified().ok()).and_then(|t|t.duration_since(std::time::UNIX_EPOCH).ok()).unwrap_or_default();
            let (p,dest)=(path.to_string_lossy(),to.to_string_lossy());
            let start=lines.len();
            lines.resize(start+p.len()+dest.len()+57,0);
            let n=fw::cli_fw_entry(kind,p.as_bytes(),dest.as_bytes(),len,t.as_secs(),t.subsec_nanos(),&mut lines[start..]).unwrap();
            lines.truncate(start+usize::try_from(n).unwrap());
            ends.push(lines.len().try_into().unwrap());
        }
    }
    let mut order=vec![0;ends.len()-1];
    let mut text=vec![0;lines.len()+order.len()];
    let n=fw::cli_fingerprint_read(&lines,&ends,&mut order,&mut text).unwrap();
    assert_eq!(n,text.len() as i64);
    result.push_str(std::str::from_utf8(&text).unwrap());
    result
}

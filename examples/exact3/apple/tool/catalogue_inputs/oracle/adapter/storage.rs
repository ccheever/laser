// ABI-owned backing buffers. No Rust map or sort for paths, lock
// identities, digest slots or manifest membership.
fn initialized(n:u32)->usize { n.checked_sub(1).expect("invalid input loan") as usize }

fn pack_paths<'a>(paths:impl IntoIterator<Item=&'a Path>)->(Vec<u8>,Vec<ci::AtSpan>){
    let mut data=vec![];
    let keys=paths.into_iter().map(|p|span(&mut data,p.as_os_str().as_encoded_bytes())).collect();
    (data,keys)
}

fn shared_paths(paths:&[PathBuf],fixture:bool)->Vec<PathBuf>{
    let (data,keys)=pack_paths(paths.iter().map(PathBuf::as_path));
    let mut ids=vec![0;keys.len()];
    let n=ci::at_catalogue_shared_watch(&data,&keys,fixture,&mut ids).unwrap();
    ids[..initialized(n)].iter().map(|&i|paths[i as usize].clone()).collect()
}

fn loader_list(paths:&[PathBuf],keep:&[u8],slot:u32)->Vec<PathBuf>{
    let ids:Vec<_>=(0..ix(paths.len())).collect();
    let mut dst=vec![0;paths.len()];
    let n=ci::at_catalogue_loader_list(&ids,keep,slot,&mut dst).unwrap();
    dst[..initialized(n)].iter().map(|&i|paths[i as usize].clone()).collect()
}

#[derive(Default)]
struct SourceMap {
    paths:Vec<PathBuf>, flags:Vec<u8>, raw:Vec<u8>, ends:Vec<u32>,
}
impl SourceMap {
    fn new(roots:&[PathBuf],owners:&[PathBuf])->Self{
        let paths:Vec<_>=roots.iter().chain(owners).map(PathBuf::as_path).collect();
        let (raw,keys)=pack_paths(paths.iter().copied());
        let mut rows=vec![Default::default();keys.len()];
        let n=ci::at_catalogue_source_map(&raw,&keys,ix(roots.len()),&mut rows).unwrap();
        let mut loans=Self::default();
        for row in &rows[..initialized(n)] {
            let path=paths[row.path as usize];
            loans.paths.push(path.to_owned());
            loans.flags.push(row.flags as u8);
            loans.raw.extend_from_slice(path.as_os_str().as_encoded_bytes());
            loans.ends.push(ix(loans.raw.len()));
        }
        loans
    }
    fn roots(&self)->impl Iterator<Item=&PathBuf>{
        self.paths.iter().zip(&self.flags).filter_map(|(p,f)|(f&1!=0).then_some(p))
    }
}
fn nearest<'a>(owners:&[&'a Path],parent:&'a Path)->&'a Path {
    let paths:Vec<_>=owners.iter().copied().chain(parent.ancestors()).collect();
    let (raw,keys)=pack_paths(paths.iter().copied());
    paths[initialized(ci::at_catalogue_nearest(&raw,&keys,ix(owners.len())).unwrap())]
}

fn exempt_hit(roots:&[PathBuf],path:&Path)->bool{
    let canonical=path.canonicalize().ok();
    let (raw,keys)=pack_paths(roots.iter().map(PathBuf::as_path)
        .chain([path,canonical.as_deref().unwrap_or(Path::new(""))]));
    initialized(ci::at_catalogue_exempt(&raw,&keys,canonical.is_some()).unwrap())==1
}

impl WatchLoans {
    fn path_id(&self,path:&Path)->u32{
        let i=self.lookup(path);
        if i>0 { self.rows[i as usize-1].slot } else { ix(self.files.len()) }
    }
    fn common(&self,manifest:&Path,fixture:bool)->Vec<ci::AtInputPath>{
        let mut saved=vec![Default::default();self.files.len()];
        let n=ci::at_catalogue_common_files(&self.files,self.path_id(manifest),fixture,&mut saved).unwrap();
        saved.truncate(initialized(n));
        saved
    }
    fn common_hit(&self,saved:&[ci::AtInputPath],path:&Path)->bool{
        initialized(ci::at_catalogue_common_hit(saved,self.path_id(path)).unwrap())==1
    }
}

fn manifest_paths(workspace:&Path,listing:&str)->Vec<PathBuf>{
    let mut raw=vec![0;listing.len()];
    let mut keys=vec![Default::default();listing.len()/10];
    let n=ci::at_catalogue_manifests(listing.as_bytes(),&mut raw,&mut keys).unwrap();
    keys[..initialized(n)].iter().map(|s|{
        workspace.join(std::str::from_utf8(&raw[s.start as usize..][..s.length as usize]).unwrap())
    }).collect()
}

fn check_listing(manifests:&str,before:&str,after:&str,argc:u32,rows:&[ci::AtSourceListing])->Result<()>{
    match ci::at_catalogue_verify_listing(manifests.as_bytes(),before.as_bytes(),after.as_bytes(),argc,rows).unwrap(){
        1=>Ok(()),
        2=>Err("the archive manifest list changed; rerun its publisher".into()),
        3=>Err("the archive source list changed; rerun its publisher".into()),
        _=>Err("invalid archive listing loan".into()),
    }
}

fn digest_slots<'a>(records:&'a [(String,Hash)],queries:impl IntoIterator<Item=&'a str>)->Vec<Option<Hash>>{
    let mut raw=vec![];
    let keys:Vec<_>=records.iter().map(|(id,_)|id.as_str()).chain(queries)
        .map(|id|span(&mut raw,id.as_bytes())).collect();
    let mut slots=vec![0;keys.len()-records.len()];
    assert!(ci::at_catalogue_digests(&raw,&keys,ix(records.len()),&mut slots).unwrap());
    slots.into_iter().map(|i|records.get(i as usize).map(|p|p.1)).collect()
}

fn lock_slots(keys:&[ci::AtLockIdentity],count:usize)->Result<Vec<u32>>{
    let mut slots=vec![0;keys.len()-count];
    match ci::at_catalogue_identities(keys,ix(count),0,&mut slots).unwrap(){
        1=>Ok(slots),
        n if n<0=>Err("archive Cargo.lock repeats a package identity".into()),
        _=>Err("invalid archive lock identity".into()),
    }
}

fn finish_metadata(mut call:[ci::AtMetadataCall;1],generation:u64,recipe:u32,loader:u32,
                   result:Result<Metadata>)->Result<Metadata>{
    let failed=result.is_err();
    let mut values=[Some(result)];
    if !ci::at_catalogue_resolved(generation,recipe,loader,0,1,failed,&mut call).unwrap(){
        return Err("invalid archive metadata completion".into())
    }
    let selected=values[call[0].value as usize].take().unwrap();
    match (call[0].phase,selected) {
        (2,Ok(value))=>Ok(value),
        (3,Err(error))=>Err(error),
        _=>Err("wrong metadata completion phase".into()),
    }
}

pub(super) struct ByteLoan<const INITIAL:usize=0> {
    generation:u64, job:[ci::AtDiscoveryBytes;1], rows:Vec<ci::AtSpan>, bytes:Vec<u8>,
}
// The Rust fixture API exposes default Inputs before discovery. Empty
// wrappers and zero digests each need an initialized slot at index 0.
impl<const INITIAL:usize> Default for ByteLoan<INITIAL>{
    fn default()->Self{Self::new(&[0;INITIAL])}
}
impl<const INITIAL:usize> ByteLoan<INITIAL> {
    fn new(value:&[u8])->Self{
        static NEXT:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(1);
        let generation=NEXT.fetch_add(1,std::sync::atomic::Ordering::Relaxed);
        let mut loan=Self{generation,job:[Default::default()],rows:vec![],bytes:vec![]};
        loan.append(value);
        loan
    }
    fn append(&mut self,value:&[u8]){
        let first=self.rows.is_empty();
        self.rows.push(Default::default());
        self.bytes.resize(self.bytes.len()+value.len(),0);
        let n=ci::at_catalogue_bytes_add(self.generation,first,value,&mut self.job,&mut self.rows,&mut self.bytes).unwrap();
        assert_eq!(n,ix(self.rows.len()));
    }
    fn get(&self,slot:u32)->&[u8]{
        let n=ci::at_catalogue_bytes_get(self.generation,slot,&self.job,&self.rows,&self.bytes).unwrap();
        let s=self.rows[initialized(n)];
        &self.bytes[s.start as usize..][..s.length as usize]
    }
}
impl<const INITIAL:usize> Drop for ByteLoan<INITIAL>{
    fn drop(&mut self){
        if self.job[0].live==1 {
            let released=ci::at_catalogue_bytes_release(self.generation,&mut self.job).unwrap();
            if !std::thread::panicking(){assert!(released)}
        }
    }
}
impl<const INITIAL:usize> std::ops::Deref for ByteLoan<INITIAL> {
    type Target=[u8];
    fn deref(&self)->&[u8]{self.get(0)}
}

fn begin_metadata(generation:u64,loader:u32,recorded:bool,bypass:bool)->Result<(u32,[ci::AtMetadataCall;1])>{
    let mut call=[ci::AtMetadataCall::default()];
    let route=ci::at_catalogue_resolve(generation,0,loader,recorded,bypass,&mut call).unwrap();
    match route {
        1..=3=>Ok((route,call)),
        _=>Err("invalid archive metadata request".into()),
    }
}

// Retain the original argument loan and K's mask for both consumers.
#[derive(Default)]
struct LoaderLoan {
    rows:Vec<PathBuf>,
    keep:Vec<u8>,
}
impl LoaderLoan {
    fn get(&self,slot:u32)->Vec<PathBuf>{loader_list(&self.rows,&self.keep,slot)}
}

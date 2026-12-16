// serde owns decoding only. Intern the strings once and lend the
// ordered ranges to the K job. MAX represents None, distinct from "".
fn ix(n:usize)->u32 { n.try_into().expect("input job exceeds u32") }
fn span(bytes:&mut Vec<u8>,s:&[u8])->ci::AtSpan {
    let start=ix(bytes.len());
    bytes.extend_from_slice(s);
    ci::AtSpan{start,length:ix(s.len())}
}
fn range(first:usize,end:usize)->ci::AtCargoRange {
    ci::AtCargoRange{first:ix(first),count:ix(end-first)}
}

fn project(metadata:&mut Metadata,roots:&[&str])->Result<(Vec<u32>,Vec<u32>)> {
    let mut strings=std::collections::HashMap::new();
    let mut intern=|s:&str| {
        let next=ix(strings.len());
        *strings.entry(s.to_owned()).or_insert(next)
    };
    let dev=intern("dev");
    let members:Vec<_>=metadata.workspace_members.iter().map(|s|intern(s)).collect();
    let requested:Vec<_>=roots.iter().map(|s|intern(s)).collect();
    let (mut labels,mut text)=(vec![],vec![]);
    let (mut packages,mut targets)=(vec![],vec![]);
    for p in &metadata.packages {
        let first=targets.len();
        for t in &p.targets {
            let start=labels.len();
            labels.extend(t.kind.iter().map(|s|span(&mut text,s.as_bytes())));
            targets.push(ci::AtCargoTarget{kind:range(start,labels.len()),src_path:ix(targets.len())});
        }
        packages.push(ci::AtCargoPackage{id:intern(&p.id),name:intern(&p.name),version:intern(&p.version),
            source:p.source.as_deref().map_or(u32::MAX,&mut intern),manifest_path:ix(packages.len()),
            targets:range(first,targets.len())});
    }
    let (mut nodes,mut deps,mut kinds)=(vec![],vec![],vec![]);
    for n in &metadata.resolve.nodes {
        let first=deps.len();
        for d in &n.deps {
            let start=kinds.len();
            for k in &d.dep_kinds {
                kinds.push(ci::AtCargoKind{kind:k.kind.as_deref().map_or(u32::MAX,&mut intern),
                    target:k.target.as_deref().map_or(u32::MAX,&mut intern)});
            }
            deps.push(ci::AtCargoDependency{name:intern(&d.name),pkg:intern(&d.pkg),dep_kinds:range(start,kinds.len())});
        }
        let start=labels.len();
        labels.extend(n.features.iter().map(|s|span(&mut text,s.as_bytes())));
        nodes.push(ci::AtCargoNode{id:intern(&n.id),deps:range(first,deps.len()),features:range(start,labels.len())});
    }
    let mut flags=vec![0;packages.len()];
    let mut selected=vec![0;targets.len()];
    let mut schedule=vec![0;deps.len()];
    let mut frame=vec![0;kinds.len()];
    let mut slots=vec![u32::MAX;requested.len()];
    let mut last=vec![u32::MAX;nodes.len()];
    let mut features=vec![u32::MAX;labels.len()];
    let mut identities=vec![u32::MAX;packages.len()+nodes.len()+deps.len()];
    if !ci::at_catalogue_metadata(dev,&packages,&targets,&members,&nodes,&deps,&kinds,&requested,&text,&labels,
        &mut flags,&mut selected,&mut schedule,&mut frame,&mut slots,&mut last,&mut features,&mut identities).unwrap(){
        return Err("invalid Cargo metadata range".into())
    }
    let (packages,node_deps)=identities.split_at(packages.len());
    let (node_slots,dep_slots)=node_deps.split_at(nodes.len());
    let mut edges=dep_slots.iter();
    let mut keep=selected.into_iter();
    for ((p,flag),&slot) in metadata.packages.iter_mut().zip(flags).zip(packages) {
        p.identity=slot;
        p.class=flag;
        p.targets.retain(|_|keep.next().unwrap()!=0);
    }
    let mut keep=schedule.into_iter();
    let mut used=frame.into_iter();
    for ((n,row),&slot) in metadata.resolve.nodes.iter_mut().zip(nodes).zip(node_slots) {
        n.identity=slot;
        let start=row.features.first as usize;
        n.features=features[start..start+n.features.len()].iter().take_while(|&&i|i!=u32::MAX)
            .map(|&i|n.features[i as usize-start].clone()).collect();
        n.deps.retain_mut(|d|{
            d.identity=*edges.next().unwrap();
            d.dep_kinds.retain(|_|used.next().unwrap()!=0);
            keep.next().unwrap()!=0
        });
    }
    Ok((slots,last))
}
fn normalized_path(path:&Path,normalized:&Path)->bool {
    let other=u32::from(path!=normalized);
    if !ci::at_catalogue_normalize(true,0,other,0,0).unwrap(){return false}
    let left=path.canonicalize().ok();
    let right=normalized.canonicalize().ok();
    ci::at_catalogue_normalize(false,0,other,left.as_ref().map_or(u32::MAX,|_|0),
        right.as_ref().map_or(u32::MAX,|r|u32::from(Some(r)!=left.as_ref()))).unwrap()
}

#[derive(Default)]
struct Reasons(Vec<&'static str>);
impl Reasons {
    fn push(&mut self,r:Option<&'static str>){self.0.extend(r)}
    fn row(&self,publish:bool)->ci::AtSettings {
        let mut row=[Default::default()];
        let reasons:Vec<_>=(0..ix(self.0.len())).collect();
        assert!(ci::at_catalogue_settings(&reasons,publish,&mut row).unwrap());
        row[0]
    }
    fn first(&self)->Option<&'static str>{self.0.get(self.row(false).bypass as usize).copied()}
}
impl Discovery {
    fn published(row:ci::AtSettings,reason:Option<&'static str>)->Self {
        let mut rows=[Default::default()];
        assert!(ci::at_catalogue_discover(&[row],&mut rows).unwrap());
        Self{rows,reasons:reason.into_iter().collect()}
    }
}

#[derive(Default)]
struct Archives {
    bytes:Vec<u8>, keys:Vec<ci::AtSpan>, rows:Vec<ci::AtArchiveInputs>,
    paths:Vec<u32>, roots:Vec<PathBuf>, watch:Vec<PathBuf>, hashes:Vec<Hash>,
    listings:Vec<Option<(Vec<String>,BTreeSet<String>)>>,
}
impl Archives {
    fn insert(&mut self,name:String,item:ArchiveInputs) {
        let (r,w)=(self.roots.len(),self.watch.len());
        self.roots.extend(item.roots);
        self.watch.extend(item.watch);
        let index=ix(self.rows.len());
        self.keys.push(span(&mut self.bytes,name.as_bytes()));
        self.rows.push(ci::AtArchiveInputs{hash:index,roots:range(r,self.roots.len()),watch:range(w,self.watch.len()),
            listing:item.listing.as_ref().map_or(u32::MAX,|_|index)});
        self.paths.push(item.path_count);
        self.listings.push(item.listing);
        self.hashes.push(item.hash);
    }
    fn slot(&self,key:&str)->ci::AtArchiveInputs {
        let mut bytes=self.bytes.clone();
        bytes.extend_from_slice(key.as_bytes());
        let mut row=[Default::default()];
        assert!(ci::at_catalogue_archive_slot(&bytes,&self.keys,&self.rows,&self.paths,ix(self.roots.len()),
            ix(self.watch.len()),ix(self.bytes.len()),&mut row).unwrap(),"unknown package");
        row[0]
    }
    fn roots(&self,row:ci::AtArchiveInputs)->&[PathBuf]{
        &self.roots[row.roots.first as usize..][..row.roots.count as usize]
    }
    fn watch(&self,row:ci::AtArchiveInputs)->&[PathBuf]{
        &self.watch[row.watch.first as usize..][..row.watch.count as usize]
    }
}
impl FromIterator<(String,ArchiveInputs)> for Archives {
    fn from_iter<I:IntoIterator<Item=(String,ArchiveInputs)>>(items:I)->Self {
        let mut a=Self::default();
        for (name,item) in items {a.insert(name,item)}
        a
    }
}

#[derive(Default)]
struct TargetLoans {
    bytes:Vec<u8>, keys:Vec<ci::AtSpan>, ids:Vec<u32>, hashes:Vec<Hash>, dirs:Vec<Option<PathBuf>>,
}
impl TargetLoans {
    fn new(common:Hash)->Self{Self{hashes:vec![common],..Default::default()}}
    fn insert(&mut self,key:&str,host:&str,hash:Hash,dir:Option<PathBuf>){
        self.keys.push(span(&mut self.bytes,key.as_bytes()));
        self.ids.push(if key==host {0}else{ix(self.keys.len())});
        self.hashes.push(hash);
        self.dirs.push(dir);
    }
    fn slot(&self,key:&str)->ci::AtTargetInputs{
        let mut bytes=self.bytes.clone();
        bytes.extend_from_slice(key.as_bytes());
        let mut row=[Default::default()];
        assert!(ci::at_catalogue_target_slot(&bytes,&self.keys,&self.ids,0,ix(self.bytes.len()),&mut row).unwrap(),"unknown target");
        row[0]
    }
    fn directory(&self,key:&str)->Option<&PathBuf>{
        self.dirs.get(self.slot(key).directory as usize).and_then(Option::as_ref)
    }
}

// PathBuf is the host interner for component equality. The K edge table
// determines uniqueness, missing-path membership and root intersection.
#[derive(Default)]
struct Covered {
    paths:std::collections::HashMap<PathBuf,u32>, values:Vec<PathBuf>,
    buckets:Vec<Vec<ci::AtCoveredInput>>,
}
impl Covered {
    fn id(&mut self,path:&Path)->u32{
        if let Some(i)=self.paths.get(path){return *i}
        let id=ix(self.values.len());
        self.values.push(path.into());
        self.paths.insert(path.into(),id);
        self.buckets.push(vec![]);
        id
    }
    fn add(&mut self,path:&Path,root:&Path){
        let id=self.id(path);
        let group=self.id(root);
        let bucket=&mut self.buckets[id as usize];
        let groups:Vec<_>=bucket.iter().map(|e|e.root).chain([group]).collect();
        bucket.push(Default::default());
        let n=ci::at_catalogue_edges(id,&groups,&[],false,bucket).unwrap();
        assert!(n>0);
        bucket.truncate(n as usize);
    }
    fn query(&self,path:&Path,roots:&[PathBuf],present:bool)->i64{
        let Some(&id)=self.paths.get(path) else{return 0};
        let groups:Vec<_>=self.buckets[id as usize].iter().map(|e|e.root).collect();
        let scope:Vec<_>=roots.iter().filter_map(|p|self.paths.get(p).copied()).collect();
        let result=ci::at_catalogue_edges(id,&groups,&scope,present,&mut vec![Default::default();groups.len()]).unwrap();
        assert!(result>=0);
        result
    }
    fn edges(&self)->impl Iterator<Item=(&PathBuf,&PathBuf)>{
        self.buckets.iter().flatten().map(|e|(&self.values[e.path as usize],&self.values[e.root as usize]))
    }
}

#[derive(Default)]
struct Libraries(Vec<(PathBuf,Vec<PathBuf>)>);
impl Libraries {
    fn index(&self,path:&Path)->usize{
        self.0.binary_search_by(|r|r.0.as_path().cmp(path)).unwrap()
    }
    fn insert(&mut self,path:PathBuf,files:Vec<PathBuf>){
        match self.0.binary_search_by(|r|r.0.cmp(&path)){
            Ok(i)=>self.0[i].1=files,
            Err(i)=>self.0.insert(i,(path,files)),
        }
    }
    fn keys(&self)->impl Iterator<Item=&PathBuf>{self.0.iter().map(|r|&r.0)}
    fn get(&self,path:&Path)->&[PathBuf]{&self.0[self.index(path)].1}
    fn order(path:u32,files:Vec<PathBuf>,old:Option<&[PathBuf]>)->io::Result<Option<Vec<PathBuf>>>{
        let prior=old.unwrap_or_default();
        let before:Vec<_>=(0..ix(prior.len())).collect();
        let mut bytes=vec![];
        let mut keys=vec![];
        let mut ids=vec![];
        let mut paths=prior.to_vec();
        for file in files {
            keys.push(span(&mut bytes,file.file_name().unwrap().as_encoded_bytes()));
            let id=prior.binary_search(&file).unwrap_or_else(|_|{paths.push(file);paths.len()-1});
            ids.push(ix(id));
        }
        let mut order=vec![0;keys.len()];
        let n=ci::at_catalogue_directory(path,&bytes,&keys,&ids,&before,old.is_some(),&mut order).unwrap();
        match n {
            -2=>Ok(None),
            -1=>Err(io::Error::other("invalid library observation")),
            _=>Ok(Some(order[..n as usize].iter().map(|&i|paths[i as usize].clone()).collect())),
        }
    }
}

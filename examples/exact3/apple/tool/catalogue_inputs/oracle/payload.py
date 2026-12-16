"""Use the published discovery rows in the private resolver."""
from pathlib import Path
from discovery import replace

def section(s,start,end,new):
    i=s.index(start)
    return s[:i]+new+s[s.index(end,i):]

def inputs(s):
    s=replace(s,'struct Package {','struct Package {\n    #[serde(skip)] class:u8,')
    for name in ('Package','Node','Dependency'):
        key='struct '+name+' {'
        s=replace(s,key,key+'\n    #[serde(skip)] identity:u32,')
    s=replace(s,'let mut identities = BTreeMap::new();','let mut identities=vec![None;metadata.packages.len()];')
    s=replace(s,'identities.insert(package.id.as_str(), Hash::from(hash.finalize()));',
              'identities[package.identity as usize]=Some(Hash::from(hash.finalize()));')
    s=replace(s,'let identity = |id| {','let identity = |slot:u32| {')
    s=replace(s,'                    .get(id)\n                    .ok_or("resolved archive dependency lacks an identity")',
              '                    .get(slot as usize).and_then(Option::as_ref)\n                    .ok_or("resolved archive dependency lacks an identity")')
    s=replace(s,'identity(node.id.as_str())','identity(node.identity)')
    s=replace(s,'identity(dep.pkg.as_str())','identity(dep.identity)')
    s=replace(s,'path != &normalized && path.canonicalize().ok() == normalized.canonicalize().ok()', 'normalized_path(path,&normalized)')
    s=replace(s,'metadata.workspace_members.contains(&package.id)','package.class & 2 != 0')
    s=s.replace('package.source.is_none()','package.class & 1 != 0').replace('package.source.is_some()','package.class & 1 == 0')
    s=replace(s,'let features: BTreeSet<_> = node.features.iter().collect();','let features=&node.features;')
    s=replace(s,'if kind.kind.as_deref() != Some("dev") {','{')
    s=section(s,'                if !target.kind.iter()', '                let Some(path) = local_path','')
    s=replace(s,'''        let metadata = resolve(&representative, &loader)?;
        let graph = CatalogueGraph::new(&metadata.resolve.nodes);''','''        let mut metadata=resolve(&representative,&loader)?;
        let (package_slots,last)=project(&mut metadata,packages)?;
        let graph=CatalogueGraph::indexed(&metadata.resolve.nodes,&last);''')
    s=replace(s,"    fn new(source: &'a [Node]) -> Self {","""    #[cfg(test)]
    fn new(source: &'a [Node]) -> Self {
        Self::indexed(source,&(0..ix(source.len())).collect::<Vec<_>>())
    }
    fn indexed(source:&'a [Node],last:&[u32])->Self {""")
    s=replace(s,'        for node in source {','        for &slot in last {\n            let node=&source[slot as usize];')
    s=replace(s,'    source: &\'a [Node],','    source: &\'a [Node],\n    slots: Vec<u32>,')
    s=replace(s,'Self { source, text, nodes, deps, kinds, ends }','Self { source, slots:last.to_vec(), text, nodes, deps, kinds, ends }')
    s=replace(s,'self.source.iter().flat_map(|node| &node.deps)','self.slots.iter().flat_map(|i| &self.source[*i as usize].deps)')
    s=section(s,'        for package in packages {\n            let id = metadata','                .ok_or_else(|| format!("missing archive package', '''        for (package,slot) in packages.iter().zip(package_slots) {
            let id=metadata.packages.get(slot as usize)
''')
    s=replace(s,'    packages: BTreeMap<String, ArchiveInputs>,','    packages: Archives,')
    s=replace(s,'    targets: BTreeMap<String, (Hash, Option<PathBuf>)>,','    targets: TargetLoans,')
    s=replace(s,'struct ArchiveInputs {','struct ArchiveInputs {\n    path_count:u32,')
    s=replace(s,'                    ArchiveInputs {\n','                    ArchiveInputs {\n                        path_count:ix(paths.len()),\n')
    for name in ('packages','targets','covered'):
        s=replace(s,name+': BTreeMap::new(),',name+': Default::default(),')
    s=replace(s,'inputs.targets.insert(target.into(), ([0; 32], None));','inputs.targets=TargetLoans::new([0;32]); inputs.targets.insert(target,target,[0;32],None);')
    s=section(s,'        let targets = targets\n            .iter()', '        let mut hash = ci::Stream::new();','''        let mut target_rows=TargetLoans::new(host_libraries);
        for &target in targets {
            let (hash,dir)=if target==host {([0;32],None)} else {
                let (digest,directory)=libraries(target,&mut snapshot)?;
                (digest,Some(directory))
            };
            target_rows.insert(target,&host,hash,dir);
        }
        let targets=target_rows;
''')
    s=replace(s,'&self.packages[package].hash,&self.targets[target].0','&self.packages.hashes[self.packages.slot(package).hash as usize],&self.targets.hashes[self.targets.slot(target).hash as usize]')
    s=replace(s,'let package = &self.packages[package];','let package=self.packages.slot(package);')
    s=replace(s,'if let Some((args, before)) = &package.listing {','if let Some((args,before))=self.packages.listings.get(package.listing as usize).and_then(Option::as_ref) {')
    s=replace(s,'                &package.roots,','                &self.packages.roots(package).iter().cloned().collect(),')
    s=replace(s,'.chain(&package.watch)', '.chain(self.packages.watch(package))')
    s=replace(s,'self.targets[target].1.iter()','self.targets.directory(target).into_iter()')
    s=replace(s,'    covered: BTreeMap<PathBuf, BTreeSet<PathBuf>>,','    covered: Covered,')
    s=replace(s,'covered: &RefCell<BTreeMap<PathBuf, BTreeSet<PathBuf>>>','covered: &RefCell<Covered>')
    s=replace(s,'let covered = RefCell::new(BTreeMap::<PathBuf, BTreeSet<PathBuf>>::new());','let covered=RefCell::new(Covered::default());')
    s=section(s,'                        covered\n                            .borrow_mut()', '                        Ok(data)','                        covered.borrow_mut().add(path,directory);\n')
    s=section(s,'        for (path, groups) in &covered {','        if closures.values()', '''        for (path,group) in covered.edges(){
            watched_by_root.entry(group.clone()).or_default().push(path.clone());
        }
''')
    s=replace(s,'!covered.contains_key(*file)','covered.query(file,&[],false)==0')
    s=section(s,'            || self.covered.get(path)', '            || self.exempt.iter()', '''            || self.covered.query(path,self.packages.roots(self.packages.slot(package)),self.snapshot.files.get(path).is_some())>>32==1
''')
    s=replace(s,'        let watched = covered.entry(file.clone()).or_default();','')
    s=replace(s,'watched.insert(group.to_owned());','covered.add(&file,group);')
    s=replace(s,'watched.extend(groups.map(Path::to_owned));','for group in groups {covered.add(&file,group)}')
    s=replace(s,'library_directories: BTreeMap<PathBuf, BTreeSet<PathBuf>>,','library_directories: Libraries,')
    s=replace(s,'if after != self.library_directories[directory] {','if Libraries::order(ix(self.library_directories.index(directory)),after,Some(self.library_directories.get(directory))).map_err(|e|e.to_string())?.is_none() {')
    s=replace(s,'&self.snapshot.library_directories[directory]','self.snapshot.library_directories.get(directory)')
    s=replace(s,'fn library_paths(directory: &Path) -> io::Result<BTreeSet<PathBuf>>','fn library_paths(directory: &Path) -> io::Result<Vec<PathBuf>>')
    s=replace(s,'let files = library_paths(directory)?;','let files=Libraries::order(0,library_paths(directory)?,None)?.unwrap();')
    s=section(s,'#[derive(PartialEq, Eq)]\nstruct FileState','#[cfg(target_os = "linux")]\nfn recent_digest','')
    s=section(s,'    if !meta.is_file() {','    if !compare {','''    let now=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    let compare=ci::at_catalogue_recent(meta.is_file(),before.is_some(),before.unwrap_or(false),meta.ctime(),now.as_secs() as i64).unwrap();
''')
    s=replace(s,'fn file_state(path: &Path, _before: Option<bool>) -> io::Result<Option<FileState>>','fn file_state(path: &Path, _before: Option<bool>,slot:u32) -> io::Result<Vec<u64>>')
    s=replace(s,'Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),','Err(error) if error.kind() == io::ErrorKind::NotFound => return capture(slot,&[],&[]),')
    s=section(s,'    Ok(Some(FileState {','\nimpl Snapshot {','''    let stat=[meta.dev(),meta.ino(),meta.ctime() as u64,meta.ctime_nsec() as u64,
        meta.mtime() as u64,meta.mtime_nsec() as u64,meta.len(),entry.dev(),entry.ino(),
        entry.ctime() as u64,entry.ctime_nsec() as u64];
    #[allow(unused_mut)]
    let mut digest=Vec::new();
    #[cfg(target_os="linux")]
    if let Some(hash)=recent_digest(path,meta,_before)? {
        digest.extend(hash.chunks_exact(8).map(|w|u64::from_le_bytes(w.try_into().unwrap())));
    }
    capture(slot,&stat,&digest)
}
fn capture(slot:u32,stat:&[u64],digest:&[u64])->io::Result<Vec<u64>> {
    let mut tape=vec![0;16];
    let n=ci::at_catalogue_stat(slot,stat,digest,&mut tape).unwrap();
    if n<0 || (n==0 && !stat.is_empty()){return Err(io::Error::other("invalid catalogue file observation"))}
    tape.truncate(n as usize);
    Ok(tape)
}
''')
    s=section(s,'fn at_ci_observation(', '// K owns the index','')
    s=replace(s,'let state = at_ci_observation(&file_state(path, None)?);','let state=file_state(path,None,ix(self.rows.len()))?;')
    s=replace(s,'let after = file_state(file, before.map(|s| s.len() == 16))','let slot=self.files.rows[self.files.lookup(file) as usize-1].slot;\n            let after=file_state(file,before.map(|s|s.len()==16),slot)')
    s=replace(s,'let slot=self.files.rows[self.files.lookup(file) as usize-1].slot;\n            let changed=', 'let changed=')
    s=replace(s,'&at_ci_observation(&after)','&after')
    s=replace(s,'pub(super) struct Settings {','pub(super) struct Settings {\n    row:ci::AtSettings,')
    s=replace(s,'let Settings {\n','let Settings {\n            row,\n')
    s=replace(s,'let mut discovery=Discovery::open(bypass);','''let mut discovery=Discovery::published(row,bypass);
        let sysroot=&std::slice::from_ref(&sysroot)[row.sysroot as usize];
        let host=std::slice::from_ref(&host)[row.host as usize].as_str();''')
    s=replace(s,'let mut bypass = config_bypass(&release, tool_roots, true);','let mut reasons=Reasons::default(); reasons.push(config_bypass(&release,tool_roots,true));')
    for expr in ['environment_bypass(&name, &value, tool_roots)','config_bypass(&bytes, tool_roots, false)']:
        s=replace(s,'bypass = bypass.or_else(|| '+expr+');','if reasons.first().is_none(){reasons.push('+expr+');}')
    s=replace(s,'bypass = bypass.or(Some("external dynamic loader directory"));','reasons.push(Some("external dynamic loader directory"));')
    s=replace(s,'if bypass.is_none() && selected','if reasons.first().is_none() && selected')
    s=replace(s,'if let Some(reason) = bypass {','let bypass=reasons.first();\n    if let Some(reason) = bypass {')
    s=replace(s,'    Ok(Settings {\n        hash: hash.finalize().into(),','    let hash=hash.finalize();\n    Ok(Settings {\n        row:reasons.row(true),hash,')
    s=section(s,'    let options=u32::from(root.is_some())','    fn bytes(p:', '''    let handle=|present:bool|if present {0}else{u32::MAX};
    let options=ci::at_catalogue_options(handle(root.is_some()),
        handle(dispatcher.as_ref().is_some_and(|d|d.executable.is_some())),handle(parent.is_some()),
        handle(target.is_some()),handle(home.is_some())).unwrap();
    assert_ne!(options,u32::MAX);
''')
    return s+'\n'+Path('oracle/adapter/payload.rs').read_text()

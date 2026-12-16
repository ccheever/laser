"""Bind the lead's discovery tables in the disposable build only."""
from pathlib import Path
from discovery import replace
from payload import section

def inputs(s):
    s=replace(s,'self.files.watch(path)','self.generation+=1;\n        self.files.watch(path,self.generation)')
    s=replace(s,'listings: Vec<(Vec<String>, String)>,','listings: Vec<(Vec<String>,String,[ci::AtSourceListing;1])>,')
    s=replace(s,'manifests: BTreeSet<String>,','manifests: String,')
    s=replace(s,'if let Some((args, before)) = self.listings','if let Some((args,before,saved)) = self.listings')
    s=section(s,'            let after = run("git", args)?;', '        self.verify_library_directories(','''            let r=saved[0].args;
            let after=run("git",&args[r.first as usize..][..r.count as usize])?;
            check_listing(&self.manifests,before,&after,ix(args.len()),saved)?;
        }
''')
    s=section(s,'        if listed_manifests(listing)',"    fn verify_files<",'''        check_listing(&self.manifests,"",listing,0,&[])
    }

''')
    s=section(s,'fn listed_manifests(', 'fn source_groups<','')
    s=section(s,'        let manifests: BTreeSet<_>', '        for path in &resolver_files', '''        let mut resolver_files=manifest_paths(workspace,&manifests);
        resolver_files.push(workspace.join("Cargo.lock"));
''')
    s=replace(s,'    common_files: BTreeSet<PathBuf>,','    common_files: Vec<ci::AtInputPath>,')
    s=section(s,'            inputs.common_files.insert(', '        inputs\n            .packages', '''        }
        inputs.common_files=inputs.snapshot.files.common(Path::new(""),true);
        inputs.shared_watch=shared_paths(&files.iter().map(|p|p.to_path_buf()).collect::<Vec<_>>(),true);
''')
    s=section(s,'        let common_files = snapshot', '        let exempt =', '''        let common_files=snapshot.borrow().files.common(&root_manifest,false);
''')
    s=replace(s,'self.common_files.contains(path)','self.snapshot.files.common_hit(&self.common_files,path)')
    s=section(s,'            || self.exempt.iter()', '    pub(super) fn verify_archive(','''            || exempt_hit(&self.exempt,path)
    }

''')
    s=replace(s,'        batch: &Batch,','        batch: &Batch,\n        recorded:bool,')
    s=replace(s,'        if discovery.bypassed() {\n            let (job,bypass)=', '''        let generation=digests.generation;
        let loader_id=discovery.rows[0].loader;
        let (route,call)=begin_metadata(generation,loader_id,recorded,discovery.bypassed())?;
        if route==1 {
            let shared_watch=shared_paths(&shared_watch,false);
            let (job,bypass)=''')
    s=section(s,'        shared_watch.sort();','        let (package_slots,last)', '''        let shared_watch=shared_paths(&shared_watch,false);
        snapshot.borrow_mut().manifests=manifests;
        let recipe=&std::slice::from_ref(&representative)[call[0].recipe as usize];
        let selected_loader=loader_loan.get(call[0].loader);
        let answer=match (route,recorded) {
            (2,false)|(3,true)=>resolve(recipe,&selected_loader),
            _=>return Err("invalid archive metadata provider".into()),
        };
        let mut metadata=finish_metadata(call,generation,0,loader_id,answer)?;
''')
    s=replace(s,'let loader = compiler_loader();','let loader_loan=compiler_loan(); let loader=loader_loan.get(0);')
    s=replace(s,'pub(super) fn compiler_loader() -> Vec<PathBuf> {','''pub(super) fn compiler_loader()->Vec<PathBuf>{compiler_loan().get(0)}
fn compiler_loan()->LoaderLoan {''')
    s=replace(s,'let Some(value) = std::env::var_os(LOADER) else {\n        return Vec::new();','let Some(value) = std::env::var_os(LOADER) else {\n        return LoaderLoan::default();')
    s=replace(s,'loader_paths(&workspace, target.as_deref(), &value, dispatcher)','loader_loan(&workspace,target.as_deref(),&value,dispatcher)')
    sig='fn loader_paths(workspace:&Path,target:Option<&Path>,value:&OsStr,dispatcher:Option<Dispatcher>)->Vec<PathBuf>{'
    s=replace(s,sig,sig+'''
    loader_loan(workspace,target,value,dispatcher).get(0)
}
fn loader_loan(workspace:&Path,target:Option<&Path>,value:&OsStr,dispatcher:Option<Dispatcher>)->LoaderLoan{''')
    s=replace(s,'rows.into_iter().zip(keep).filter(|(_,k)|*k!=0).map(|(p,_)|p).collect()', 'LoaderLoan{rows,keep}')
    s=replace(s,'    source_roots: BTreeSet<PathBuf>,\n    source_owners: BTreeSet<PathBuf>,','    sources: SourceMap,')
    s=replace(s,'                source_roots: BTreeSet::new(),\n                source_owners: BTreeSet::new(),','                sources: Default::default(),')
    s=replace(s,'            source_roots: roots,\n            source_owners: owners,','            sources,')
    s=replace(s,'let mut roots = BTreeSet::new();','let mut roots = Vec::new();\n        let mut owners=Vec::new();')
    s=replace(s,'local.insert(directory, package);','owners.push(directory);\n                    local.insert(directory, package);')
    s=replace(s,'        let owners: BTreeSet<_> = local.keys().map(|path| path.to_path_buf()).collect();\n','')
    s=section(s,'                    inputs.insert(\n                        parent', '                }\n            }\n            paths.insert', '''                    inputs.insert(nearest(&owners,parent));
''')
    s=replace(s,'let listing = source_list(workspace, &roots)?;', '''let sources=SourceMap::new(&roots,&owners.iter().map(|p|p.to_path_buf()).collect::<Vec<_>>());
        let listing=source_list(workspace,&sources)?;''')
    s=replace(s,'fn source_list(workspace: &Path, roots: &BTreeSet<PathBuf>)','fn source_list(workspace: &Path, sources:&SourceMap)')
    s=replace(s,'        roots\n            .iter()\n            .map(PathBuf::as_path)','        sources.roots()\n            .map(PathBuf::as_path)')
    s=s.replace('    roots: &BTreeSet<PathBuf>,\n    owners: &BTreeSet<PathBuf>,','    sources:&SourceMap,')
    s=s.replace('source_groups(name, roots, owners)','source_groups(name,sources)').replace('&roots, &owners,','&sources,')
    s=replace(s,'                &self.source_roots,\n                &self.source_owners,','                &self.sources,')
    s=replace(s,'let mut hashes: BTreeMap<_, _> = roots\n        .iter()', 'let mut hashes: BTreeMap<_, _> = sources.roots()')
    s=replace(s,'    digests: [Hash;2],','    digests:ByteLoan<32>,')
    s=replace(s,'    wrapper: Vec<u8>,','    wrapper:ByteLoan,\n    digests:ByteLoan<32>,')
    s=replace(s,'    pub(super) wrapper: Vec<u8>,','    pub(super) wrapper:ByteLoan,')
    s=replace(s,'    host: String,','    host:ByteLoan,')
    s=replace(s,'            hash: common,','            hash: _,mut digests,')
    s=replace(s,'let host=std::slice::from_ref(&host)[row.host as usize].as_str();','''let host=std::str::from_utf8(host.get(row.host)).unwrap();
        let common=digests.get(row.hash);''')
    s=replace(s,'        wrapper,\n        sysroot: sysroot.into(),\n        host,','''        wrapper:ByteLoan::new(&wrapper),
        sysroot:sysroot.into(),
        host:ByteLoan::new(host.as_bytes()),
        digests:ByteLoan::new(&hash),''')
    s=replace(s,'job, digests:[common,[0;32]],','job,digests,')
    s=replace(s,'        let (job,bypass)=discovery.seal(true)?;', '''        digests.append(&hash.finalize());
        let (job,bypass)=discovery.seal(true)?;''')
    s=replace(s,'job, digests:[common,hash.finalize()],','job,digests,')
    s=replace(s,'&self.digests[self.job[0].common as usize]','self.digests.get(self.job[0].common)')
    return lock(s)+'\n'+Path('oracle/adapter/storage.rs').read_text()+'\n'+Path('oracle/adapter/projection.rs').read_text()

def lock(s):
    s=replace(s,'-> Result<(Hash, BTreeMap<String, Hash>)>', '-> Result<(Hash,Vec<(String,Hash)>)>')
    s=section(s,'    let mut lock: toml::Table', '        let mut hash = ci::Stream::new();', '''    let projection=LockProjection::parse(bytes)?;
    let mut strings=std::collections::HashMap::new();
    let mut intern=|s:&str| {
        let next=ix(strings.len());
        *strings.entry(s.to_owned()).or_insert(next)
    };
    let empty=intern("");
    assert_eq!(empty,0);
    let mut keys=vec![];
    let mut locked=vec![];
    for (name,version,source,data) in projection.records() {
        keys.push(ci::AtLockIdentity{name:intern(name),version:intern(version),source:intern(source),record:ix(locked.len())});
        locked.push(data);
    }
    if projection.status!=0 {
        // A duplicate in the valid prefix precedes a malformed child.
        lock_slots(&keys,keys.len())?;
        return Err(projection.error().into())
    }
    let common=ci::Stream::digest(projection.common());
    let packages=metadata.packages.iter().filter(|p|used.contains(p.id.as_str()));
    for p in packages.clone(){
        keys.push(ci::AtLockIdentity{name:intern(&p.name),version:intern(&p.version),
            source:p.source.as_deref().map_or(u32::MAX,&mut intern),record:u32::MAX});
    }
    let slots=lock_slots(&keys,locked.len())?;
    let mut hashes=vec![];
    for (package,slot) in packages.zip(slots){
        let record=locked.get(slot as usize).ok_or_else(||format!(
            "resolved archive package {} differs from Cargo.lock",package.name))?;
''')
    s=replace(s,'ci::frame(&mut hash, record.as_bytes());','ci::frame(&mut hash,record);')
    s=replace(s,'identities[package.identity as usize]=Some(Hash::from(hash.finalize()));','hashes.push((package.id.clone(),hash.finalize()));')
    s=replace(s,'    let records = metadata\n        .resolve','''    let identities=digest_slots(&hashes,metadata.packages.iter().map(|p|p.id.as_str()));
    let records = metadata
        .resolve''')
    s=replace(s,'        let packages = closures\n            .into_iter()', '''        let mut node_hashes=digest_slots(&locked,closures.values().flat_map(|(selected,_)|selected.iter().copied())).into_iter();
        let packages = closures
            .into_iter()''')
    s=replace(s,'resolved.insert(locked[id]);','resolved.insert(node_hashes.next().flatten().expect("missing resolved node"));')
    return s

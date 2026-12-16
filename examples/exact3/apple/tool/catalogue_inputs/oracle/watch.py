"""Replace the snapshot index in a disposable Exact3 workspace."""
from pathlib import Path

def load(text):
    substitutions=[
        ('files: BTreeMap<PathBuf, Option<FileState>>,','files: WatchLoans,'),
        ('before: Option<&FileState>', 'before: Option<bool>'),
        ('|state| state.digest.is_some(),','|digest| digest,'),
        ('''        if !self.files.contains_key(path) {
            self.files.insert(path.to_owned(), file_state(path, None)?);
        }
        Ok(())''','''        self.files.watch(path)'''),
        ("files: impl IntoIterator<Item = &'a PathBuf>", "files: impl IntoIterator<Item = &'a Path>"),
        ("Result<Option<&'a PathBuf>>","Result<Option<&'a Path>>"),
        ("let after = file_state(file, self.files[file].as_ref())", """let before = self.files.get(file);
            let after = file_state(file, before.map(|s| s.len() == 16))"""),
        ("if after != self.files[file] {","""let slot=self.files.rows[self.files.lookup(file) as usize-1].slot;
            let changed=ci::at_catalogue_changed(slot,&self.files.files,before.unwrap_or_default(),&at_ci_observation(&after)).unwrap();
            if changed==0 {return Err("invalid snapshot state".into());}
            if changed==2 {"""),
        ("#[derive(Default)]\npub(super) struct Snapshot {","pub(super) struct Snapshot {\n    row: [ci::AtSnapshot;1],\n    generation: u64,"),
        ("listing: Option<(Vec<String>, String)>,","listings: Vec<(Vec<String>, String)>,"),
        ("if let Some((args, before)) = &self.listing {","if let Some((args, before)) = self.listings.get(self.row[0].listing as usize) {"),
        ("snapshot.listing = Some(listing);","snapshot.set_listing(listing);"),
        ('self.files.keys()', 'self.files.keys(false)'),
        ('self.changed(self.files.keys(false))?.cloned()', 'self.changed(self.files.keys(false))?.map(Path::to_owned)'),
        ('(self.files.iter()).filter_map(|(path, state)| state.as_ref().map(|_| path.as_path()))','self.files.keys(true)'),
        ('self.files.len()', 'self.files.rows.len()'),
        ('''.files
            .iter()
            .filter(|(path, state)| *path != &root_manifest && state.is_some())
            .map(|(path, _)| path.clone())''', '''.present()
            .filter(|path| *path != root_manifest)
            .map(Path::to_owned)'''),
        ('snapshot.borrow().files.keys().cloned()', 'snapshot.borrow().files.keys(false).map(Path::to_owned)'),
        ('snapshot.verify_files(&resolver_files)?', 'snapshot.verify_files(resolver_files.iter().map(PathBuf::as_path))?'),
        ('snapshot.files.get(*file).is_some_and(Option::is_some)','snapshot.files.get(*file).is_some()'),
        ('snapshot.files.get(path).is_some_and(Option::is_some)','snapshot.files.get(path).is_some()'),
        ('.chain(&package.watch),','.chain(&package.watch).map(PathBuf::as_path),'),
        ('snapshot.files[file]\n            .as_ref()', 'snapshot.files.get(file)'),
        ('state.size.to_le_bytes()', 'state[7].to_le_bytes()'),
        ('state.modified.0.to_le_bytes()', 'state[5].to_le_bytes()'),
        ('state.modified.1.to_le_bytes()', 'state[6].to_le_bytes()'),
    ]
    for before, after in substitutions:
        assert before in text, before
        text=text.replace(before,after)
    return text+'\n'+Path('oracle/adapter/observe.rs').read_text()

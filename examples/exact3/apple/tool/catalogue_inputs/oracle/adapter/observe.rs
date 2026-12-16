fn at_ci_observation(value:&Option<FileState>)->Vec<u64>{
    let Some(s)=value else{return vec![]};
    #[allow(unused_mut)]
    let mut words=vec![1,s.identity.0,s.identity.1,s.changed.0 as u64,s.changed.1 as u64,
        s.modified.0 as u64,s.modified.1 as u64,s.size,s.link.0,s.link.1,s.link.2 as u64,s.link.3 as u64];
    #[cfg(target_os="linux")]
    if let Some(digest)=s.digest {
        words.extend(digest.chunks_exact(8).map(|bytes|u64::from_le_bytes(bytes.try_into().unwrap())));
    }
    words
}

// K owns the index, append offsets, first-write rule and enumeration.
// The vectors provide storage loans. No borrowed reference spans a growth.
#[derive(Default)]
struct WatchLoans {
    rows: Vec<ci::AtCiWatchRow>,
    files: Vec<ci::AtWatchedInput>,
    names: Vec<u8>,
    words: Vec<u64>,
}

impl WatchLoans {
    fn lookup(&self, path: &Path) -> i64 {
        ci::at_catalogue_lookup(path.as_os_str().as_encoded_bytes(), &self.names, &self.rows, &self.files).unwrap()
    }

    fn contains_key(&self, path: &Path) -> bool {
        self.lookup(path) > 0
    }

    fn get(&self, path: &Path) -> Option<&[u64]> {
        let at = self.lookup(path);
        if at <= 0 { return None; }
        let row = self.rows[at as usize - 1];
        let state=self.files[row.slot as usize].state;
        if state==u32::MAX { return None; }
        Some(&self.words[state as usize..][..row.width as usize])
    }

    fn watch(&mut self, path:&Path, generation:u64)->io::Result<()> {
        let ticket=self.lookup(path);
        let slot=ix(self.rows.len());
        let mut call=[ci::AtWatchCall::default()];
        match ci::at_catalogue_watch_request(generation,ticket,slot,&mut call).unwrap(){
            1=>return Ok(()),
            4=>{},
            _=>return Err(io::Error::other("invalid metadata request")),
        }
        let request=call[0].request;
        let state=file_state(path,None,request.handle);
        let error=match &state{
            Ok(v) if v.is_empty()=>2,
            Ok(_)=>0,
            Err(e)=>e.raw_os_error().unwrap_or(-1),
        };
        let mut words=[0;16];
        let n=ci::at_catalogue_observed(generation,request.sequence,slot,error,
            state.as_deref().unwrap_or_default(),&mut call,&mut words).unwrap();
        match n {
            -1=>Err(state.unwrap_err()),
            1..=17=>self.commit(path,ticket,&words[..n as usize-1]),
            _=>Err(io::Error::other("invalid metadata completion")),
        }
    }

    fn record(&mut self, path: &Path, request:i64) -> io::Result<()> {
        let state = at_ci_observation(&file_state(path, None)?);
        self.commit(path,request,&state)
    }

    fn commit(&mut self,path:&Path,request:i64,state:&[u64])->io::Result<()> {
        let key = path.as_os_str().as_encoded_bytes();
        let old = (self.rows.len(), self.names.len(), self.words.len());
        self.rows.push(Default::default());
        self.files.push(Default::default());
        self.names.resize(old.1 + key.len(), 0);
        self.words.resize(old.2 + state.len(), 0);
        match ci::at_catalogue_watch(request, key, &state, &mut self.names, &mut self.words, &mut self.rows, &mut self.files) {
            Ok(1) => Ok(()),
            _ => {
                self.rows.truncate(old.0);
                self.files.truncate(old.0);
                self.names.truncate(old.1);
                self.words.truncate(old.2);
                Err(io::Error::other("invalid catalogue watch request"))
            }
        }
    }

    fn keys(&self, present: bool) -> impl Iterator<Item = &Path> {
        use std::os::unix::ffi::OsStrExt;
        let mut cursor = 0;
        std::iter::from_fn(move || {
            let next = ci::at_catalogue_watch_next(&self.rows, &self.files, cursor, present).unwrap();
            if next == 0 { return None; }
            assert!(next>cursor && next<=ix(self.rows.len()),"invalid watch cursor");
            cursor = next;
            let row = self.rows[next as usize - 1];
            Some(Path::new(OsStr::from_bytes(&self.names[row.start as usize..row.stop as usize])))
        })
    }
}

impl Default for Snapshot {
    fn default()->Self {
        let mut row=[ci::AtSnapshot::default()];
        assert!(ci::at_catalogue_snapshot_new(&mut row).unwrap());
        Self{row,generation:0,files:Default::default(),library_directories:Default::default(),
             listings:Vec::new(),manifests:Default::default()}
    }
}

impl Snapshot {
    fn set_listing(&mut self,listing:(Vec<String>,String)) {
        assert!(ci::at_catalogue_listing(&mut self.row).unwrap());
        let mut saved=[Default::default()];
        assert!(ci::at_catalogue_save_listing(ix(listing.0.len()),ix(listing.1.len()),&mut saved).unwrap());
        self.listings.push((listing.0,listing.1,saved));
    }
}

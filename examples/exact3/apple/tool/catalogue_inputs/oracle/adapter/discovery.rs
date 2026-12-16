// ABI storage for the K command index. All spans address bytes in this
// job. No borrowed string survives the lifetime of the returned batch.
pub(super) struct Batch {
    rows: Vec<ci::AtRecipeRange>,
    words: Vec<ci::AtSpan>,
    fields: Vec<ci::AtSpan>,
    bytes: Vec<u8>,
    sizes: [u32;2],
}

impl Batch {
    pub(super) fn encode(recipes: &[Vec<String>], collect: bool) -> Result<Self> {
        let mut raw=Vec::new();
        let mut counts=Vec::new();
        let mut cuts=Vec::new();
        for recipe in recipes {
            counts.push(recipe.len().try_into().unwrap());
            cuts.push(0);
            let start=raw.len();
            for arg in recipe {
                raw.extend_from_slice(arg.as_bytes());
                cuts.push((raw.len()-start).try_into().unwrap());
            }
        }
        let n=recipes.len();
        let mut batch=Self {
            rows: vec![Default::default();n],
            words: vec![Default::default();cuts.len()-n],
            fields: vec![Default::default();5*n],
            bytes: vec![0;raw.len()],
            // Zero is success, so leave invalid counts until K commits.
            sizes: [u32::MAX;2],
        };
        match ci::at_catalogue_batch(&raw,&cuts,&counts,collect,&mut batch.rows,&mut batch.words,
            &mut batch.fields,&mut batch.bytes,&mut batch.sizes).unwrap() {
            0 if batch.sizes.iter().all(|&v|v as usize<=n)=>Ok(batch),
            1=>Err("archive recipe lacks its package".into()),
            2=>Err("archive recipe lacks its target".into()),
            _=>Err("invalid catalogue recipe batch".into()),
        }
    }
    fn word(&self,span:ci::AtSpan)->&str {
        std::str::from_utf8(&self.bytes[span.start as usize..][..span.length as usize]).unwrap()
    }
    pub(super) fn len(&self)->usize { self.rows.len() }
    pub(super) fn command(&self,i:usize)->Vec<String> {
        let row=self.rows[i];
        self.words[row.start as usize..][..row.count as usize].iter()
            .map(|&span|self.word(span).to_owned()).collect()
    }
    pub(super) fn field(&self,i:usize,k:usize)->Option<&str>{
        let span=self.fields[3*i+k];
        (span.start!=u32::MAX).then(||self.word(span))
    }
    fn members(&self)->(Vec<&str>,Vec<&str>) {
        let base=self.len()*3;
        let split=base+self.sizes[0] as usize;
        let end=split+self.sizes[1] as usize;
        let loan=|fields:&[ci::AtSpan]|fields.iter().map(|&s|self.word(s)).collect();
        (loan(&self.fields[base..split]),loan(&self.fields[split..end]))
    }
}

// Each job has one descriptor. The static strings remain borrowed from
// the Rust caller. K chooses the reason, digest and directory handles.
struct Discovery {
    rows: [ci::AtInputs;1],
    reasons: Vec<&'static str>,
}

impl Discovery {
    fn open(reason:Option<&'static str>)->Self {
        let mut rows=[Default::default()];
        assert!(ci::at_catalogue_open(reason.map_or(u32::MAX, |_|0),&mut rows).unwrap());
        Self{rows,reasons:reason.into_iter().collect()}
    }
    fn refuse(&mut self,reason:&'static str) {
        if ci::at_catalogue_refuse(self.reasons.len().try_into().unwrap(),&mut self.rows).unwrap() {
            self.reasons.push(reason);
        }
    }
    fn bypassed(&self)->bool { ci::at_catalogue_bypassed(&self.rows).unwrap() }
    fn seal(mut self,resolved:bool)->Result<([ci::AtInputs;1],Option<&'static str>)> {
        if !ci::at_catalogue_seal(resolved,&mut self.rows).unwrap() {
            return Err("unpublished catalogue inputs".into());
        }
        Ok((self.rows,self.reasons.get(self.rows[0].bypass as usize).copied()))
    }
}

impl Inputs {
    // The ABI returns at_inputs_get's row by value. Each job owns one
    // snapshot, loader and wrapper. Keep the Rust test fields directly
    // addressable and borrow the payload selected by the published row.
    pub(super) fn published_snapshot(&self)->&Snapshot {
        &std::slice::from_ref(&self.snapshot)[self.job[0].snapshot as usize]
    }
    pub(super) fn published_loader(&self)->&Vec<PathBuf> {
        &std::slice::from_ref(&self.loader)[self.job[0].loader as usize]
    }
    pub(super) fn published_wrapper(&self)->&Vec<u8> {
        &std::slice::from_ref(&self.wrapper)[self.job[0].wrapper as usize]
    }

    pub(super) fn load(sdk:&str, batch:&Batch, read:impl Fn(&Path)->io::Result<Vec<u8>>)->Result<Self> {
        let (packages,targets)=batch.members();
        Self::load_batch(&root(),sdk,&packages,&targets,batch,read,cargo_metadata)
    }

    // Tests call the resolver directly with explicit package and target
    // sets. Their representative command can omit both -p and --target.
    #[cfg(test)]
    fn load_from(workspace:&Path,sdk:&str,packages:&BTreeSet<&str>,targets:&BTreeSet<&str>,
        recipes:&[Vec<String>],read:impl Fn(&Path)->io::Result<Vec<u8>>,
        resolve:impl FnOnce(&[String],&[PathBuf])->Result<Metadata>)->Result<Self> {
        let batch=Batch::encode(recipes,false)?;
        Self::load_batch(workspace,sdk,&packages.iter().copied().collect::<Vec<_>>(),
            &targets.iter().copied().collect::<Vec<_>>(),&batch,read,resolve)
    }
}

fn read_input(snapshot:&RefCell<Snapshot>,path:&Path,optional:bool,
              read:&impl Fn(&Path)->io::Result<Vec<u8>>)->io::Result<Option<Vec<u8>>> {
    let (generation,ticket,handle)={
        let mut s=snapshot.borrow_mut();
        let ticket=s.files.lookup(path);
        let handle=if ticket>0 {s.files.rows[ticket as usize-1].slot} else {s.files.rows.len().try_into().unwrap()};
        s.generation+=1;
        (s.generation,ticket,handle)
    };
    let mut rows=[ci::AtRecipeRead::default()];
    assert!(ci::at_catalogue_read_begin(generation,handle,ticket>0,optional,&mut rows).unwrap());
    loop {
        let q=rows[0].request;
        let answer=match q.op {
            4=>snapshot.borrow_mut().files.record(path,ticket).map(|_|Vec::new()),
            8=>read(path),
            _=>return Err(io::Error::other("invalid read operation")),
        };
        let (error,count)=match &answer {
            Ok(bytes)=>(0,bytes.len() as u64),
            Err(e) if e.kind()==io::ErrorKind::NotFound=>(2,0),
            Err(e)=>(e.raw_os_error().unwrap_or(-1),0),
        };
        if !ci::at_catalogue_read_complete(q.generation,q.sequence,q.op,q.handle,error,count,&mut rows).unwrap() {
            return Err(io::Error::other("unmatched read completion"));
        }
        match rows[0].outcome {
            0=>continue,
            1=>return answer.map(Some),
            2=>return Ok(None),
            3=>return Err(answer.unwrap_err()),
            _=>return Err(io::Error::other("invalid read result")),
        }
    }
}

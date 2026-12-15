# Only replace production paths in the scratch workspace. Tests include
# private helpers, so keep their signatures and the connection fields.
native=(root/'rust/store/sqlite/src/native.rs').read_text()
def replace(start, end, text):
    global native
    i=native.index(start)
    j=native.index(end,i+len(start))
    native=native[:i]+text+native[j:]

def body(signature, text):
    global native
    begin=native.index('{',native.index(signature))
    end=native.index('\n}',begin)
    native=native[:begin+1]+'\n'+text+native[end:]

replace('    let frame = FRAME_HEADER','    let local_payload =','''
    let wal_limit=sq_k::sq_wal_limit(page_size,false).unwrap();
    let edit_limit=if mode==OpenMode::Reserved {sq_k::sq_wal_limit(page_size,true).unwrap()} else {0};
''')
body('fn next_epoch(','''    match sq_k::sq_epoch(recorded).unwrap() {
        0=>Err(damaged("the epoch cannot advance")), n=>Ok(n)
    }''')
body('fn local_payload(','''    match sq_k::sq_payload(page_size,reserved).unwrap() {
        0=>Err(damaged("store page has invalid reserved bytes")),
        -1=>Err(damaged("store page has no local payload")),
        n=>Ok(n as usize)
    }''')
body('fn advancing(','''    match sq_k::sq_advance(requested,recorded).unwrap() {
        4=>Err(Refusal::Superseded{requested,recorded}), n=>Ok(n==1)
    }''')
replace('fn identified(', 'fn store_version(', '')
body('fn store_version(','''    let Some(bytes)=header(path)? else {return Ok(None)};
    let mut version=[0];
    match sq_k::sq_header(&bytes,&mut version).unwrap(){
        0=>Ok(Some(version[0])),
        9=>Err(Refusal::NotAByteStore),
        _=>Err(damaged("invalid SQLite store header"))
    }''')
body('fn validate_staging(','''    for name in STAGED {
        if let Some(b)=header(&dir.join(name))? {
            if !sq_k::sq_staged(&b,name==STAGED_JOURNAL).unwrap(){
                return Err(Refusal::NotAByteStore)
            }
        }
    }
    Ok(())''')
body('fn check_format(','''    match sq_k::sq_format(application,version).unwrap(){
        0=>Ok(()),10=>Err(Refusal::UnsupportedFormat{version}),_=>Err(Refusal::NotAByteStore)
    }''')
replace('    validate_key, Admission,', ' Batch, Bound,','    Admission,')
replace('struct SqliteRead', '<\'a>', '''fn validate_key(key:&[u8])->Result<(),Refusal> {
    match sq_k::sq_key(key).unwrap() {
        0=>Ok(()),1=>Err(Refusal::KeyOutOfBounds{bytes:key.len()}),_=>Err(Refusal::ReservedKey)
    }
}
fn range_entries(r:Range<'_>)->Result<bool,Refusal> {
    fn end(b:Bound<&[u8]>)->(u32,&[u8]){
        match b {Bound::Included(k)=>(1,k),Bound::Excluded(k)=>(2,k),Bound::Unbounded=>(0,&[])}
    }
    let (a,lo)=end(r.lo);
    let (b,hi)=end(r.hi);
    match sq_k::sq_range(lo,hi,a,b,r.limit>0).unwrap(){
        0=>Ok(true),3=>Ok(false),_=>{
            if a!=0 {validate_key(lo)?;}
            validate_key(hi)?;
            unreachable!()
        }
    }
}
struct SqliteRead''')
native=native.replace('range.has_entries()?','range_entries(range)?')
replace('        if bytes <= WAL_HEADER','    }\n\n    fn space(','''        match sq_k::sq_checkpoint(bytes,self.wal_limit).unwrap(){
            0=>Ok(false),1=>checkpoint(&self.db,PASSIVE),_=>checkpoint(&self.db,TRUNCATE)
        }
''')
replace('        let disk = reclaimable','        Ok(Space', '''        let disk=sq_k::sq_space(reclaimable,file_bytes(&self.dir,FILE)?,
            file_bytes(&self.dir,SIDECARS[1])?,file_bytes(&self.dir,SIDECARS[2])?).unwrap();
''')
replace('    for (key, value) in batch.entries()', 'fn delete_key(','''    for (key,value) in batch.entries() {
        let n=value.map_or(u32::MAX,|v| v.len() as u32);
        let mut action=0;
        let mut id=None;
        let mut answer=false;
        loop {
            action=sq_k::sq_write(action,key.len() as u32,n,local_payload as u64,answer).unwrap();
            answer=match action {
                0=>break,
                1=>inline.execute(params![key,value]).refusal()?!=0,
                2=>{id=delete_key(&mut delete,key)?;id.is_some()}
                3|4=>{id=old_id(tx,key)?;id.is_some()}
                5=>execute(tx,PUT,params![key,value])?==1,
                6=>execute(tx,BODY_DELETE,[id.unwrap()])?==1,
                7=>execute(tx,BODY_UPDATE,params![id.unwrap(),value])?==1,
                8=>execute(tx,BODY_INSERT,[value])?==1,
                9=>execute(tx,PUT,params![key,tx.last_insert_rowid()])?==1,
                10=>return Err(damaged("expected a body reference")),
                11=>return Err(damaged("referenced body is missing")),
                _=>unreachable!()
            };
        }
    }
    Ok(())
}

''')
replace('fn retire_body(', 'fn execute(', '')
replace('fn record_bytes(', 'fn old_id(', '')
replace('fn body_changed(', 'fn admitted', '')
replace('    if bytes > limit && !edit', 'fn checkpoint(','''    let (mut cap,mut count,mut size)=(0,0,0);
    if let Some((reserve,batch))=edit {
        cap=reserve;
        if bytes>limit && bytes<=cap {
            for (key,value) in batch.entries().take(EDIT_ENTRIES+1) {
                count+=1;
                size+=key.len() as u64+value.map_or(0,|v|v.len() as u64);
            }
        }
    }
    if sq_k::sq_admit(bytes,limit,cap,count,size).unwrap(){Ok(tx)}else{Err(Refusal::Busy)}
}

''')
native=native.replace('Ok(busy || row.get::<_, i64>(1)? > row.get::<_, i64>(2)?)','if busy {return Ok(true)} Ok(sq_k::sq_owed(busy,row.get(1)?,row.get(2)?).unwrap())')
native=native.replace('range.limit.min(i64::MAX as usize) as i64','sq_k::sq_limit(range.limit as u64).unwrap()')
replace('    if let Some([bytes @', '    Err(damaged("writer epoch', '''    let mut epoch=[0];
    let stamp=sq_k::sq_read_epoch(value.as_deref().unwrap_or_default(),&mut epoch).unwrap();
    if stamp<2 {return Ok((epoch[0],stamp as u8))}
''')
replace('    value[..8].copy_from_slice', '    let mut put =', '''    assert!(sq_k::sq_write_epoch(epoch,stamp,&mut value).unwrap());
''')
body('fn sqlite_refusal(','''    let code=error.sqlite_error().map_or(0,|e|e.extended_code as u32);
    match sq_k::sq_sqlite(code).unwrap() {
        6=>Refusal::Full,5=>Refusal::Busy,7=>Refusal::HostFailure(error.to_string()),
        _=>Refusal::CannotRecover(error.to_string())
    }''')
native=native.replace('Refusal::Full => Refusal::HostFailure(', 'Refusal::Full if sq_k::sq_published(6).unwrap()==7 => Refusal::HostFailure(')
assert native.split('// The file host')[1]==(root/'rust/store/sqlite/src/native.rs').read_text().split('// The file host')[1]
(src/'native.rs').write_text(native)

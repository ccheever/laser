def install_collection(body,here,read,write):
    d=read("directory")
    d=d[:d.index("    pub fn clear(")]+(here/"directory.rs").read_text()+d[d.index("    pub fn remove_empty("):]
    d=body(d,"    pub fn ensure(",'''
        let mut op=0;
        let mut status=0;
        let mut child=None;
        let mut error=None;
        loop {
            op=delivery_k::collection::del_ensure(op,status).unwrap();
            status=match op{
                1=>match self.create(name){
                    Ok(())=>0,Err(e) if e.kind()==io::ErrorKind::AlreadyExists=>1,
                    Err(e)=>{error=Some(Error::Io(e));3}
                },
                2=>match self.child(name){
                    Ok(Some(entry))=>{child=Some(entry);0},
                    Ok(None)=>2,Err(e)=>{error=Some(e);3}
                },
                3=>return Ok(child.unwrap()),
                4=>return Err(Error::StaleRelease),
                _=>return Err(error.unwrap())
            };
        }''')
    d=body(d,"pub(crate) fn is_leaf(",'''
    #[cfg(unix)]
    let looped=error.raw_os_error()==Some(rustix::io::Errno::LOOP.raw_os_error());
    #[cfg(not(unix))]
    let looped=false;
    delivery_k::collection::del_leaf(error.kind()==io::ErrorKind::NotADirectory,
        error.kind()==io::ErrorKind::InvalidData,looped).unwrap()''')
    write("directory",d)
    c=read("collection")
    a=c.index("                let _lock = self.transaction()?;")
    b=c.index("            }\n        }\n\n        let Some(blobs)",a)
    c=c[:a]+(here/"retire.rs").read_text()+c[b:]
    c=c[:c.index("        let mut removed = 0;")]+(here/"collect.rs").read_text()+c[c.index("    fn retention_checkpoint("):]
    c=body(c,"fn digest_name(","delivery_k::collection::del_digest_name(name.as_bytes()).unwrap()")
    c=c.replace("signed_length.map_or(length > PINNED_MANIFEST_LIMIT, |signed| signed != length)",
                "!delivery_k::collection::del_retention_length(true,signed_length.is_some(),length,signed_length.unwrap_or_default()).unwrap()")
    write("collection",c)
    d=read("directory").replace('entry.file_name() != c"." && entry.file_name() != c".."',
        'delivery_k::collection::del_entry(entry.file_name().to_bytes()).unwrap()')
    a=d.index("            match at::openat(")
    b=d.index("        }\n        #[cfg(not(unix))]",a)
    write("directory",d[:a]+(here/"regular.rs").read_text()+d[b:])
    c=read("collection")
    c=c.replace("roots: BTreeMap<BlobDigest, u64>","roots: Vec<(BlobDigest, u64)>")
    c=c[:c.index("        let mut keep:")]+'''        let mut keep=Kept::default();
        for digest in blob_index(self.embedded_assets.entries())?.into_keys(){keep.add(digest);}
        for &(digest,length) in &checkpoint.roots {
'''+c[c.index("            let directory = releases"):]
    c=c.replace("checkpoint.roots.contains_key(&digest)","checkpoint.contains(digest)")
    c=c.replace("!keep.contains(name.to_str().unwrap())","!keep.contains(crate::decode_hex(name.to_str().unwrap()).unwrap())")
    c=c.replace("keep: &mut BTreeSet<String>","keep: &mut Kept")
    c=c.replace("keep.extend(manifest.assets.into_values().map(|blob| hex(blob.sha256)));",
                "for blob in manifest.assets.into_values(){keep.add(blob.sha256);}")
    c=c.replace("let mut roots = BTreeMap::new();",'''
        let mut order=[0;3];
        let mut sizes=Vec::new();
        let mut hashes=Vec::new();
        let mut count=0;''')
    c=c[:c.index("            if roots\n")]+'''            sizes.push(length);
            hashes.extend(digest);
            match delivery_k::manifest::del_insert(&hashes,&sizes,&mut order,count).unwrap(){
                0=>count+=1,1=>{},2=>return Err(Error::ManifestLength),_=>unreachable!()
            }
        }
        let roots=order[..count as usize].iter().map(|&i|{
            let i=i as usize;
            (hashes[i*32..i*32+32].try_into().unwrap(),sizes[i])
        }).collect();
'''+c[c.index("        Ok(RetentionCheckpoint {"):]
    write("collection",c+(here/"keep.rs").read_text())

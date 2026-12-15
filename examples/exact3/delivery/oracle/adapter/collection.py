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

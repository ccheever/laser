def install_assets(body,here,read,write):
    s=read("store")
    s=s[:s.index("    pub fn stage_blob(")]+(here/"blob.rs").read_text()+s[s.index("    pub fn import_embedded_blob("):]
    write("store",s)
    a=read("assets")
    a=a[:a.index("pub(crate) fn release(")]+(here/"lookup.rs").read_text()+a[a.index("pub(crate) struct Transfer"):]
    a=a[:a.index("pub(crate) fn read_receipt(")]+(here/"receipt.rs").read_text()+(here/"assets.rs").read_text()+a[a.index("impl Read for Asset"):]
    a=a[:a.index("    pub fn new(")]+(here/"reserve.rs").read_text()+a[a.index("    pub fn parent("):]
    a=body(a,"    fn read(",'''
        let mut copied=0;
        loop {
            let at=self.position[0];
            let n=protocol::del_asset_window(at,self.data.len() as u64,(buf.len()-copied) as u64).unwrap() as usize;
            if n==0{return Ok(copied);}
            let start=at as usize;
            copied+=protocol::del_asset_chunk(&mut self.position,&self.data[start..start+n],&mut buf[copied..copied+n]).unwrap() as usize;
        }''')
    a=body(a,"    fn seek(",'''
        let (mode,mag,neg)=match position {
            SeekFrom::Start(n)=>(0,n,false),
            SeekFrom::Current(n)=>(1,n.unsigned_abs(),n<0),
            SeekFrom::End(n)=>(2,n.unsigned_abs(),n<0),
        };
        delivery_k::assets::del_seek(&mut self.position,self.data.len() as u64,mode,mag,neg)
            .unwrap().then_some(self.position[0]).ok_or_else(||io::Error::new(io::ErrorKind::InvalidInput,"invalid seek to a negative or overflowing position"))''')
    write("assets",a)
    write("lib",body(read("lib"),"fn check_asset_path(",'''
    const WINDOW:usize=16*1024*1024;
    let valid=if name.len()<=WINDOW {
        delivery_k::assets::del_path(name.as_bytes()).unwrap()
    } else {
        let mut state=[0];
        let mut chunks=name.as_bytes().chunks(WINDOW).peekable();
        while let Some(chunk)=chunks.next() {
            if !delivery_k::assets::del_path_window(&mut state,chunk,chunks.peek().is_none()).unwrap() {
                return Err(Error::AssetPath(name.into()));
            }
        }
        true
    };
    valid.then_some(()).ok_or_else(||Error::AssetPath(name.into()))'''))

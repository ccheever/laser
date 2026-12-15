def install_assets(body,here,read,write):
    s=read("store")
    s=s[:s.index("    pub fn stage_blob(")]+(here/"blob.rs").read_text()+s[s.index("    pub fn import_embedded_blob("):]
    write("store",s)
    a=read("assets")
    a=a[:a.index("fn snapshot(")]+(here/"assets.rs").read_text()+a[a.index("pub(crate) fn pin("):]
    a=a[:a.index("    pub fn new(")]+(here/"reserve.rs").read_text()+a[a.index("    pub fn parent("):]
    a=a.replace("reader: Cursor<Vec<u8>>,","data:Vec<u8>, position:[u64;1],").replace("reader: Cursor::new(snapshot(file, blob)?),","data:snapshot(file,blob)?,position:[0],")
    a=body(a,"    fn read(","Ok(delivery_k::assets::del_read_asset(&mut self.position,&self.data,buf).unwrap() as usize)")
    a=body(a,"    fn seek(",'''
        let (mode,mag,neg)=match position {
            SeekFrom::Start(n)=>(0,n,false),
            SeekFrom::Current(n)=>(1,n.unsigned_abs(),n<0),
            SeekFrom::End(n)=>(2,n.unsigned_abs(),n<0),
        };
        delivery_k::assets::del_seek(&mut self.position,self.data.len() as u64,mode,mag,neg)
            .unwrap().then_some(self.position[0]).ok_or_else(||io::ErrorKind::InvalidInput.into())''')
    write("assets",a)
    write("lib",body(read("lib"),"fn check_asset_path(",'''
    delivery_k::assets::del_path(name.as_bytes()).unwrap().then_some(()).ok_or_else(||Error::AssetPath(name.into()))'''))

#[cfg(test)]
impl Packages {
    pub(super) fn oracle_attach(mode:u8,bindings:&str)->String {
        let mut packages=Packages::default();
        packages.bindings=bindings.into();
        packages.calls=mode==5;
        if mode&2!=0 {packages.legacy.push("Legacy.swift".into());}
        packages.oracle_registry(mode)
    }
    fn oracle_registry(&self,mode:u8)->String {
        let mut sources=Vec::<PathBuf>::new();
        let mut registry=String::new();
        let separate=mode&1!=0;
        if mode<4 {
            VIEW_BODY
        } else {
            HOST_BODY
        }
        registry
    }
}

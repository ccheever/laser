    fn check_attachment(&self) -> io::Result<()> {
        self.recheck(None)
    }

    fn confirm_attachment(&self, sync: &mut impl FnMut(&File) -> io::Result<()>) -> io::Result<()> {
        self.check_scope()?;
        self.recheck(Some(sync))
    }

    fn recheck(&self, mut sync: Option<&mut dyn FnMut(&File) -> io::Result<()>>) -> io::Result<()> {
        let mut same=false;
        let mut step=0;
        loop {
            step=crate::k::sec_recheck(step,sync.is_some(),same).unwrap();
            match step {
                1|5 => self.directory.check_attachment(&self.root.join(OAUTH_DIR),self.identity,self.attachment)?,
                2|6 => same=self.root.canonicalize()?==self.canonical_root,
                3|7 => self.directory.check_marker(LEASE_FILE,&self.marker,&self.held.marker()?)?,
                4 => confirm_ancestry(self.root,&self.parent,&mut sync.as_mut().unwrap())?,
                8 => return Ok(()),
                _ => return Err(moved())
            }
        }
    }

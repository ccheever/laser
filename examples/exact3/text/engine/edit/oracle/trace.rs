    pub fn apply_in_environment(
        &mut self,
        edit: EditReceipt,
        shaper: &mut dyn Shaper,
        exclusions: Option<&Exclusions<'_>>,
        revision: Option<EnvRevision>,
    ) -> Result<ReflowMetrics, EditError> {
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new().create(true).append(true)
            .open(std::env::var("TE_TRACE").unwrap()).unwrap();
        let name=std::thread::current();
        write!(f,"{}\t{}\t{}\t{:?}\t",name.name().unwrap(),self.epoch().0,self.text().len(),edit).unwrap();
        let r=self.te_checked_edit(edit, shaper, exclusions, revision);
        writeln!(f,"{:?}\t{}\t{}\t{}",r,self.epoch().0,self.text().len(),self.lines().len()).unwrap();
        r
    }

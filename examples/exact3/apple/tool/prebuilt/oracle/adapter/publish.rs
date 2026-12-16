    fn publish(mut self, host: &Path) -> Result<()> {
        let mut action=k::at_prebuilt_lease(&mut self.job,14,0,0).unwrap();
        while action!=17 {
            let result=match action {
                15=>fs::remove_file(self.pending.join(BUILDER_HOLDER)),
                16=>fs::rename(&self.pending,host),
                _=>unreachable!(),
            };
            action=k::at_prebuilt_lease(&mut self.job,action,if result.is_ok(){0}else{2},0).unwrap();
            result.map_err(|e|format!("publish prebuilt host {}: {e}; check the host cache and retry",host.display()))?;
        }
        Ok(())
    }

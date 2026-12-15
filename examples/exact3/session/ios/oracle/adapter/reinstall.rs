fn stop(&mut self)->Result<(),String>{
    let mut step=0;
    let mut result=Ok(());
    loop {
        step=k::ios_stop(step,self.pid,result.is_ok()).unwrap();
        match step {
            1=>result=self.device.as_mut().ok_or("device closed")?.stop(self.pid),
            2=>if let Some(carrier)=self.carrier.as_mut(){carrier.retire()},
            3=>{self.pid=0;self.stream=None;self.at=Revisions::default();}
            0|4=>return result,
            _=>unreachable!()
        }
    }
}

fn reinstall(&mut self, edited: Option<Publication>)->Result<Answered,String>{
    let mut step=0;
    let mut result=Ok(());
    let mut old=None;
    let mut old_open=None;
    let mut edited=edited;
    let mut absent=false;
    let witness=self.lease.with_file_name("witness");
    loop {
        step=k::ios_reinstall(step,result.is_ok(),absent,self.witness==witness).unwrap();
        result=match step {
            1=>{self.finish_retirement()?;self.device.as_ref().ok_or("device closed")?;Ok(())}
            2=>{
                let removed=fs::remove_file(&self.socket);
                absent=removed.as_ref().is_err_and(|e|e.kind()==ErrorKind::NotFound);
                checked(removed)
            }
            3=>self.device.as_mut().unwrap().ensure_uninstalled(
                    &self.active.as_ref().unwrap_or(&self.product).identifier,0),
            4=>checked(self.device.as_mut().unwrap().install(edited.as_ref().unwrap_or(&self.product))),
            5=>{old=std::mem::replace(&mut self.active,edited.take());Ok(())}
            6=>{remove_witness(&std::mem::replace(&mut self.witness,witness.clone()));Ok(())}
            7=>{old_open=self.open_reused.take();self.start()}
            8=>{self.open_reused=old_open;self.active=old;return Err(result.unwrap_err())}
            9=>{self.reinstalled=true;return Ok(Answered::Relaunched)}
            10=>return Err(result.unwrap_err()),
            _=>unreachable!()
        };
    }
}

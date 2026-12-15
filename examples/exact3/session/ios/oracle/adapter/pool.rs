// Each operation returns only after the requested OS action completes.
// The stage layer distinguishes abort from a retryable simulator error.
fn boot(
    &self,
    row: &Row,
    booted: bool,
    stage: &mut impl FnMut(&str) -> Result<(), String>,
) -> Result<Result<(), String>, String> {
    let mut prev = 0;
    loop {
        prev = crate::k::ios_boot(prev, booted, row.app.is_some(), row.idle).unwrap();
        match prev {
            0 => return Ok(Ok(())),
            1 => stage("simulator boot")?,
            2 => { self.sim.run(&["erase", &row.id])?; }
            3 => if let Err(e) = self.sim.run(&["boot", &row.id]) { return Ok(Err(e)) },
            4 => stage("simulator bootstatus")?,
            5 => if let Err(e) = self.sim.run(&["bootstatus", &row.id, "-b"]) { return Ok(Err(e)) },
            _ => unreachable!(),
        }
    }
}

fn release(&self, row: &mut Row, claim: &mut Claim, now: u64) -> Result<(), String> {
    let mut prev = 0;
    loop {
        prev = crate::k::ios_release(prev, claim.is_released(), row.disposable).unwrap();
        match prev {
            0 => return Ok(()),
            1 => {
                let list = self.devices()?;
                self.delete(row, self.device(row, &list)?)?;
            }
            2 => self.clean(row)?,
            3 => { row.idle = now; self.save(row)?; }
            4 => claim.release()?,
            5 => self.reap_idle(now)?,
            _ => unreachable!(),
        }
    }
}

fn clean(&self, row: &mut Row) -> Result<(), String> {
    let mut prev = 0;
    let mut path = None;
    let mut exists = false;
    let (app, alt) = (row.app.clone(), row.alternate.clone());
    loop {
        prev = crate::k::ios_clean(prev, app.is_some(), alt.is_some(), path.is_some(),
                                    row.container.is_some(), exists).unwrap();
        let bundle = if prev < 10 { &app } else { &alt };
        match prev {
            0 => return Ok(()),
            1 | 11 => {
                path = match self.sim.run(&["get_app_container",&row.id,bundle.as_ref().unwrap(),"data"]) {
                    Ok(s) => Some(PathBuf::from(s)),
                    Err(e) if e.contains("No such file or directory") => None,
                    Err(e) => return Err(e)
                };
            }
            2 | 12 => {
                self.container(row,path.as_ref().unwrap())?;
                row.container=path.take();
                self.save(row)?;
            }
            3 | 13 => { self.sim.run(&["uninstall",&row.id,bundle.as_ref().unwrap()])?; }
            4 | 14 => {
                let saved=row.container.as_ref().unwrap();
                self.container(row,saved)?;
                exists=saved.exists();
            }
            5 | 15 => fs::remove_dir_all(row.container.as_ref().unwrap()).map_err(|e|e.to_string())?,
            6 | 16 => {}
            21 => { self.sim.run(&["keychain",&row.id,"reset"])?; }
            22 => { self.sim.run(&["pbcopy",&row.id])?; }
            23 => {
                row.app=None;
                row.alternate=None;
                row.container=None;
                self.save(row)?;
            }
            _ => unreachable!()
        }
    }
}

fn container(&self, row: &Row, path: &Path) -> Result<(), String> {
    if crate::k::ios_container(row.id.as_bytes(),path.to_string_lossy().as_bytes()).unwrap() {
        return Ok(())
    }
    Err("app container is outside the leased simulator; inspect its ownership".into())
}

fn expired(row: &Row, now: u64) -> bool {
    crate::k::ios_expired(row.idle, now).unwrap()
}

fn wait_for_slot<T>(
    wait: Duration,
    mut take: impl FnMut() -> Result<T, TakeError>,
) -> Result<T, TakeError> {
    let started=Instant::now();
    loop {
        let result=take();
        let remaining=wait.saturating_sub(started.elapsed());
        let foreign=matches!(result,Err(TakeError::Occupied{foreign:true,..}));
        let nanos=crate::k::ios_wait(foreign,remaining.as_secs(),remaining.subsec_nanos()).unwrap();
        if nanos==0 { return result }
        std::thread::sleep(Duration::from_nanos(nanos.into()));
    }
}

fn resource(&self) -> String {
    let mut dst=vec![0;self.name.len().max(self.id.len())+32];
    let n=crate::k::ios_resource(self.id.as_bytes(),self.name.as_bytes(),&mut dst).unwrap();
    dst.truncate(n.try_into().unwrap());
    String::from_utf8(dst).unwrap()
}

fn write_row(&self, row: &Row) -> Result<(), String> {
    let next=self.path(row).with_extension("next");
    let mut dst=vec![0;256];
    let path=match &row.container {
        Some(p)=>p.to_str().ok_or("path contains invalid UTF-8 characters")?,
        None=>""
    };
    loop {
        let n=crate::k::ios_row(row.name.as_bytes(),row.id.as_bytes(),
            row.app.as_deref().unwrap_or("").as_bytes(),row.alternate.as_deref().unwrap_or("").as_bytes(),
            path.as_bytes(),row.app.is_some(),row.alternate.is_some(),row.container.is_some(),row.idle,
            row.disposable,&mut dst).unwrap();
        if n<0 { dst.resize(dst.len()*2,0);continue }
        fs::write(&next,&dst[..n as usize]).map_err(|e|e.to_string())?;
        return fs::rename(next,self.path(row)).map_err(|e|e.to_string())
    }
}

fn delete(&self, row: &Row, device: Option<(&str,&Value)>) -> Result<(), String> {
    let id=device.map(|(_,d)|d["udid"].as_str().ok_or("simulator id is missing")).transpose()?;
    let booted=device.is_some_and(|(_,d)|d["state"]!="Shutdown");
    let (mut shutdown,mut delete)=(None,None);
    let mut step=0;
    loop {
        step=crate::k::ios_delete(step,id.is_some(),booted,shutdown.is_some(),delete.is_some()).unwrap();
        match step {
            1=>shutdown=self.sim.run(&["shutdown",id.unwrap()]).err(),
            2=>delete=self.sim.run(&["delete",id.unwrap()]).err(),
            3=>return self.forget(row),
            4=>return Err(delete.unwrap()),
            5=>return Err(format!("{}; {}",shutdown.unwrap(),delete.unwrap())),
            _=>unreachable!()
        }
    }
}

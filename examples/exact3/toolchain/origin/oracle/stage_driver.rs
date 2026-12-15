fn xtc_stage(this: &mut PreparedOriginTrust, origin_fd: &File) -> Result<()> {
    let flags = u32::from(this.trust_fd.is_some())
        | (u32::from(this.root_exists) << 1)
        | (u32::from(this.timestamp_bytes.is_some()) << 2);
    let mut job = [0; 5];
    let mut pending = None;
    let mut action = 0;
    let mut error = None;
    loop {
        let ticket = job[1];
        let op =
            crate::xtc::xtc_origin_stage(action, flags, &mut job, ticket, error.is_none()).unwrap();
        if op == 0 {
            if job[2] == 0 {
                return Ok(());
            }
            return Err(error.take().unwrap());
        }
        action = 1;
        let effects = (|| -> Result<()> {
            match op {
                1 => pending = Some(open_trust_subdir(origin_fd)?),
                2 => {
                    let fd = pending.take().unwrap();
                    fd.lock().map_err(io)?;
                    this.trust_fd = Some(fd);
                }
                3 => {
                    this.root_stage = Some(create_stage_file(
                        this.trust_fd.as_ref().unwrap(),
                        &this.root_bytes,
                    )?)
                }
                4 => {
                    this.targets_stage = Some(create_stage_file(
                        this.trust_fd.as_ref().unwrap(),
                        &this.targets_bytes,
                    )?)
                }
                5 => {
                    this.timestamp_stage = Some(create_stage_file(
                        this.trust_fd.as_ref().unwrap(),
                        this.timestamp_bytes.as_deref().unwrap(),
                    )?)
                }
                6 => this.trust_fd.as_ref().unwrap().sync_all().map_err(io)?,
                7 => origin_fd.sync_all().map_err(io)?,
                _ => panic!("invalid stage request {op}"),
            }
            Ok(())
        })();
        error = effects.err();
    }
}

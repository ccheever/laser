fn wall_time(date: SystemTime, elapsed: f64) -> Result<WallTime, String> {
    let epoch = date.duration_since(UNIX_EPOCH);
    let secs = epoch.as_ref().map_or(0, |d| d.as_secs());
    let action = ao_time(epoch.is_err(), cfg!(unix), secs, false, false).unwrap();
    if action == 2 {
        return Err(crate::diagnostic(
            action,
            0,
            &epoch.unwrap_err().to_string(),
            "",
        ));
    }
    let epoch = epoch.unwrap();
    Ok(WallTime {
        epoch_at_zero: ao_wall(epoch.as_secs_f64(), elapsed).unwrap(),
        utc_offset: local_completion(action, secs)?,
    })
}

#[cfg(test)]
fn utc_offset(epoch: u64) -> Result<f64, String> {
    local_completion(
        ao_time(false, cfg!(unix), epoch, false, false).unwrap(),
        epoch,
    )
}

fn local_completion(action: u32, epoch: u64) -> Result<f64, String> {
    if action != 1 {
        return Err(crate::diagnostic(action, 0, "", ""));
    }
    #[cfg(unix)]
    unsafe {
        let seconds = libc::time_t::try_from(epoch).unwrap();
        let mut local = std::mem::MaybeUninit::<libc::tm>::uninit();
        let valid = !libc::localtime_r(&seconds, local.as_mut_ptr()).is_null();
        let code = ao_time(false, true, epoch, true, valid).unwrap();
        if code != 0 {
            return Err(crate::diagnostic(code, 0, "", ""));
        }
        assert!(valid);
        Ok(ao_zone(local.assume_init().tm_gmtoff as i64).unwrap())
    }
    #[cfg(not(unix))]
    unreachable!()
}

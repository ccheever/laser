    let mut step = 0;
    let mut response = None;
    let mut result = 0;
    let mut expired = false;
    loop {
        step = k::sec_poll(step, result, expired).map_err(store_error)?;
        match step {
            1 => {
                response = Some(attempt());
                result = match response.as_ref().unwrap() {
                    Ok(None) => 0,
                    Ok(Some(_)) => 1,
                    Err(_) => 2,
                }
            }
            2 => expired = Instant::now() >= deadline,
            3 => {
                let ns = deadline.saturating_duration_since(Instant::now()).as_nanos();
                let sleep = k::sec_wait(expired, ns.try_into().unwrap_or(u64::MAX))
                    .map_err(store_error)?;
                std::thread::sleep(Duration::from_nanos(sleep));
            }
            4 | 5 => return Ok(response.unwrap()?.unwrap()),
            6 => return Err(SecretError::Busy),
            _ => unreachable!(),
        }
    }
}

fn attempt_guard<T>(lock: &Mutex<T>, waiting: bool) -> Result<Option<MutexGuard<'_, T>>, SecretError> {
    let guard = lock.try_lock();
    let poisoned = matches!(guard, Err(TryLockError::Poisoned(_)));
    match k::sec_guard(guard.is_ok(), poisoned, waiting).map_err(store_error)? {
        0 => Ok(guard.ok()),
        1 => Err(SecretError::Io(reason(1))),
        2 => Ok(None),
        _ => Err(SecretError::Busy)
    }
}

#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
fn lock_store<T>(lock: &Mutex<T>, deadline: Instant) -> Result<MutexGuard<'_, T>, SecretError> {
    wait_for_lease(deadline, || attempt_guard(lock, true))
}

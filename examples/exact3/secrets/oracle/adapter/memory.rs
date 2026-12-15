    fn operate(&self, records: &Records, name: &str, writing: bool, value: Option<&str>,
               mut permit: Option<&mut dyn FnMut() -> bool>) -> Result<(bool, Option<String>), SecretError> {
        let mut guard: Option<MutexGuard<'_, bool>> = None;
        let mut allowed = false;
        let mut step = 0;
        loop {
            let locked = guard.as_deref().copied().unwrap_or(false);
            step = k::sec_memory(step, writing, permit.is_some(), locked, allowed).map_err(store_error)?;
            match step {
                1 | 3 => guard = Some(self.locked.lock().unwrap_or_else(|e| e.into_inner())),
                2 => {
                    drop(guard.take());
                    allowed = permit.as_mut().unwrap()();
                }
                4 => return Ok((true, records.lock().unwrap_or_else(|e| e.into_inner()).read(name)?)),
                5 => {
                    records.lock().unwrap_or_else(|e| e.into_inner()).write(name, value, false)?;
                    return Ok((true, None));
                }
                6 => return Ok((false, None)),
                7 => return Err(SecretError::UnavailableBeforeFirstUnlock(reason(0))),
                _ => unreachable!()
            }
        }
    }

    fn read_record(&self, records: &Records, name: &str) -> Result<Option<String>, SecretError> {
        self.operate(records, name, false, None, None).map(|r| r.1)
    }

    fn write_record(&self, records: &Records, name: &str, value: Option<&str>) -> Result<(), SecretError> {
        self.operate(records, name, true, value, None).map(|_| ())
    }

#[allow(unused_imports, dead_code)]
mod records {
    include!(env!("RECORDS_RS"));
}

type Records = Mutex<Table>;
struct Table {
    session: records::host::Session,
    // Only the private comparison fixture inserts instrumented RecordNames.
    #[cfg(test)]
    probes: Vec<(RecordName, String)>,
}

// SAFETY: the generated session owns its heap and retains no borrowed
// pointer. Moving it transfers exclusive access. All uses hold the mutex.
unsafe impl Send for Table {}
impl Default for Table {
    fn default() -> Self {
        let mut session = records::host::Session::new(1).unwrap();
        session.create(0).unwrap();
        Self {
            session,
            #[cfg(test)]
            probes: Vec::new(),
        }
    }
}

fn store_error(e: impl std::fmt::Debug) -> SecretError {
    SecretError::Io(format!("record storage failed: {e:?}"))
}

impl Table {
    fn write(
        &mut self,
        key: &str,
        value: Option<&str>,
        exclusive: bool,
    ) -> Result<(), SecretError> {
        match self
            .session
            .write(
                0,
                key.as_bytes(),
                value.unwrap_or("").as_bytes(),
                value.is_some(),
                exclusive,
            )
            .map_err(store_error)?
        {
            0 => Ok(()),
            2 => Err(SecretError::Busy),
            code => Err(store_error(code)),
        }
    }

    fn read(&mut self, key: &str) -> Result<Option<String>, SecretError> {
        let mut buf = Vec::new();
        loop {
            let mut trace = [u32::MAX; 32];
            let len = self
                .session
                .read(0, key.as_bytes(), &mut buf, &mut trace)
                .map_err(store_error)?;
            #[cfg(test)]
            if !self.probes.is_empty() {
                for i in trace.into_iter().take_while(|i| *i != u32::MAX) {
                    self.probes[i as usize].0.as_str();
                }
            }
            if len == u32::MAX {
                return Ok(None);
            }
            let n = len as usize;
            if n == buf.len() {
                return String::from_utf8(buf).map(Some).map_err(store_error);
            }
            buf.try_reserve_exact(n).map_err(store_error)?;
            buf.resize(n, 0);
        }
    }
    #[cfg(test)]
    fn insert(&mut self, key: RecordName, value: String) {
        self.write(key.as_str(), Some(&value), false).unwrap();
        self.probes.push((key, value));
    }
    #[cfg(test)]
    fn iter(&self) -> std::slice::Iter<'_, (RecordName, String)> {
        self.probes.iter()
    }
    #[cfg(test)]
    fn is_empty(&mut self) -> bool {
        self.session.count(0).unwrap() == 0
    }
}

impl Table {
    // Ancestor keys are native path bytes, independent of secret names.
    fn visit(&mut self, path: &std::path::Path) -> io::Result<bool> {
        let bytes = path.as_os_str().as_encoded_bytes();
        match self
            .session
            .write(0, bytes, &[], true, true)
            .map_err(|e| io::Error::other(store_error(e)))?
        {
            0 => Ok(true),
            2 => Ok(false),
            other => Err(io::Error::other(store_error(other))),
        }
    }
}

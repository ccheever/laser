use crate::interactive::device_ffi;

pub fn pin() -> SimulatorPin<'static> {
    // K literals are emitted into static storage to satisfy the borrowed API.
    let strings = [DEVICE_RUNTIME, DEVICE_TYPE];
    for (runtime, text) in [(true, strings[0]), (false, strings[1])] {
        let mut buf = [0; 128];
        let n = device_ffi::at_pin(runtime, &mut buf).unwrap();
        assert_eq!(&buf[..n as usize], text.as_bytes());
    }
    SimulatorPin {
        runtime: &strings[0],
        device_type: &strings[1],
    }
}

fn pin_result(code: u64, mut d: Vec<u8>) -> Result<String> {
    assert_ne!(code, u64::MAX);
    d.truncate(code as u32 as usize);
    let message = String::from_utf8(d).unwrap();
    match code >> 32 {
        0 => Ok(message),
        1 => Err(Failure::environment(message)),
        2 => Err(message.into()),
        _ => panic!("invalid pin response"),
    }
}

impl SimulatorPin<'_> {
    pub fn validate(self, inventory: &str) -> Result<String> {
        let mut d = vec![0; inventory.len() + self.runtime.len() + self.device_type.len() + 256];
        let code = device_ffi::at_simulator_pin_validate(
            inventory.as_bytes(),
            self.runtime.as_bytes(),
            self.device_type.as_bytes(),
            &mut d,
        )
        .unwrap();
        pin_result(code, d)
    }

    #[cfg(test)]
    fn validate_booted(self, inventory: &Value, id: &str) -> Result<()> {
        self.booted_bytes(&serde_json::to_vec(inventory).unwrap(), id)
    }

    fn booted_bytes(self, inventory: &[u8], id: &str) -> Result<()> {
        let mut d = vec![0; self.runtime.len() + self.device_type.len() + id.len() + 256];
        let code = device_ffi::at_simulator_pin_booted(
            inventory,
            self.runtime.as_bytes(),
            self.device_type.as_bytes(),
            id.as_bytes(),
            &mut d,
        )
        .unwrap();
        pin_result(code, d).map(drop)
    }
}

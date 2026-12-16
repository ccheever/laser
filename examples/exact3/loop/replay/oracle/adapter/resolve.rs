    fn resolve<T>(
        self, [old, new]: [Option<T>; 2], required: bool,
    ) -> Result<Option<(&'static str, T)>, String> {
        let [a, b] = self.0;
        let code = super::abi::lo_replay_resolve(old.is_some(), new.is_some(), required).unwrap();
        match code {
            0 => Ok(None),
            1 => Ok(Some((a, old.unwrap()))),
            2 => Ok(Some((b, new.unwrap()))),
            3 => Err(format!("keep exactly one of {a} and {b}; neither exists")),
            4 => Err(format!("keep exactly one of {a} and {b}; both exist")),
            _ => unreachable!(),
        }
    }

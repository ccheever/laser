struct Durable([u32; 3]);

impl Durable {
    // A receipt is moved into expose. Even the underlying K token cannot
    // be consumed twice. A failure keeps the original OS error.
    fn acquire(append: bool, mut perform: impl FnMut(u32, u32) -> Result<()>) -> Result<Self> {
        let mut token = [0; 3];
        let mut reply = 0;
        let mut error = None;
        loop {
            let op = crate::xtc::xtc_publish_durable(append, reply, &mut token).unwrap();
            match op {
                7 => return Ok(Self(token)),
                8 => return Err(error.unwrap()),
                1..=6 => {
                    error = perform(op, token[2]).err();
                    reply = if error.is_some() { 2 } else { 1 };
                }
                _ => unreachable!(),
            }
        }
    }

    fn consume(mut self) {
        assert_eq!(crate::xtc::xtc_publish_durable(false, 3, &mut self.0).unwrap(), 9);
    }

    fn settle(file: &Path, records: &Path, home: &Path) -> Result<Self> {
        Self::acquire(false, |op, _| sync(match op {
            1 => file,
            2 => records,
            3 => home,
            _ => unreachable!(),
        }))
    }

    fn append(parent: &Path, bytes: &[u8], path: &Path, home: &File) -> Result<Self> {
        use std::os::unix::fs::PermissionsExt;
        let mut stage = None;
        Self::acquire(true, |op, mode| match op {
            4 => staged_file(parent, bytes, std::fs::Permissions::from_mode(mode))
                .map(|f| stage = Some(f)),
            5 => stage.take().unwrap().persist(path).map(|_| ()).map_err(io),
            6 => sync_after_replace(home, "the signer ledger"),
            _ => unreachable!(),
        })
    }
}

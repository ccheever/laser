fn publish(staged: &Path, path: &Path) -> std::io::Result<Option<Metadata>> {
    let mut _held = None;
    let mut published = None;
    let mut error = None;
    let mut op = 5;
    loop {
        op = gm_archive::gm_archive_io(op, completion(&error), 0, 0, 0, 0).unwrap();
        match op {
            0 => return Ok(published),
            6 => error = hold(path).map(|lock| _held = Some(lock)).err(),
            7 => error = fs::rename(staged, path).err(),
            8 => match fs::metadata(path) {
                Ok(m) => published = Some(m),
                Err(e) => error = Some(e),
            },
            16 | 17 => return Err(error.unwrap()),
            _ => unreachable!(),
        }
    }
}

fn completion(error: &Option<std::io::Error>) -> u32 {
    match error {
        None => 0,
        Some(e) if e.kind() == std::io::ErrorKind::NotFound => 1,
        Some(_) => 2,
    }
}

impl Origin {
    fn discard(&self) -> Result<(), String> {
        self.discard_after(|| ())
    }
    fn discard_after(&self, checked: impl FnOnce()) -> Result<(), String> {
        let mut checked = Some(checked);
        let mut _held = None;
        let mut error = None;
        let (mut dev, mut ino) = (0, 0);
        let mut op = 0;
        loop {
            op = gm_archive::gm_archive_io(op, completion(&error), self.dev, self.ino, dev, ino)
                .unwrap();
            match op {
                0 => return Ok(()),
                1 => error = hold(&self.path).map(|lock| _held = Some(lock)).err(),
                2 => {
                    error = fs::metadata(&self.path)
                        .map(|m| (dev, ino) = (m.dev(), m.ino()))
                        .err()
                }
                3 => {
                    checked.take().unwrap()();
                    error = fs::remove_file(&self.path).err();
                }
                11..=13 => {
                    let verb = ["lock", "inspect", "remove"][(op - 11) as usize];
                    return Err(format!(
                        "{verb} unserializable Metal archive: {}; fix: delete {}",
                        error.unwrap(),
                        self.path.display()
                    ));
                }
                _ => unreachable!(),
            }
        }
    }
}

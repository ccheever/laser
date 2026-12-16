impl Pending<'_> {
    fn xtc_install(self, directory: &File, shown: &str) -> Result<()> {
        let Self(path, stage, size, seen) = self;
        let mut stage = Some(stage);
        let mut result = Ok(());
        let mut last = 0;
        loop {
            let request = crate::xtc::xtc_publish_staged(last, seen.is_some(), result.is_ok()).unwrap();
            match request {
                769 => observe("write", "immutable", size),
                770 => result = stage.take().unwrap().install(directory, &path),
                515 => {
                    let seen = seen.unwrap();
                    println!("Replaced {shown}{}: the origin held {seen}", path.display());
                }
                4 => return Ok(()),
                5 => return Err(result.unwrap_err()),
                _ => unreachable!(),
            }
            last = request & 255;
        }
    }
}

pub(super) fn staged_entries(
    mut entries: impl Iterator<Item = io::Result<fs::DirEntry>>,
    marked: bool,
) -> Result<(), Refusal> {
    let mut replies = [0u8; 2];
    let mut done = 0;
    let mut failure = None;
    loop {
        match CALL {
            0 => return Ok(()),
            request @ (1 | 2) => {
                assert_eq!(request as usize, done + 1);
                replies[done] = match entries.next() {
                    None => 0,
                    Some(Ok(_)) => 1,
                    Some(Err(err)) => { failure = Some(err); 2 }
                };
                done += 1;
            }
            3 => return Err(damage("the staged ancestor contains unexpected entries")),
            4 => return Err(host_error(failure.unwrap())),
            _ => unreachable!(),
        }
    }
}

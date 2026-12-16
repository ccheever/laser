fn checked_header(path: &Path, slots: u64, native: bool) -> Result<Option<u16>, Refusal> {
    let mut replies = Vec::new();
    let mut handle = None;
    let mut failure = None;
    loop {
        match crate::fh_calls::fh_checked_header(native, slots, &replies) {
            0 => return Ok(None),
            1 => return Err(host_error(failure.unwrap())),
            2 => {
                names::tally(path, names::Op::Open);
                match File::open(path) {
                    Ok(file) => {
                        handle = Some(file);
                        replies.push(0);
                    }
                    Err(error) if absent(&error) => replies.push(1),
                    Err(error) => {
                        failure = Some(error);
                        replies.push(2);
                    }
                }
            }
            found @ 3..=65538 => return Ok(Some((found - 3) as u16)),
            request => {
                let mut bytes = [0; 16];
                let word = match handle.as_ref().unwrap().read_at(&mut bytes, request - 65539) {
                    Ok(n) => {
                        names::tally(path, names::Op::Read(n));
                        header_version(&bytes[..n]).map(u32::from).unwrap_or(65536)
                    }
                    Err(error) => {
                        failure = Some(error);
                        65537
                    }
                };
                replies.extend_from_slice(&word.to_le_bytes());
            }
        }
    }
}

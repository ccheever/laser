        let mut events = Vec::new();
        let mut name = vec![0; text.len()];
        let mut hash = vec![0; text.len()];
        let mut result = [0; 3];
        let mut at = 0;
        loop {
            at = k::sec_next(text.as_bytes(), at, &mut name, &mut hash, &mut result).map_err(trap)?;
            match at {
                0 => return Ok(events),
                u32::MAX => {
                    return Err(SecretStoreError::Corrupted {
                        reason: "corrupt fallback journal line: invalid event".into(),
                    })
                }
                _ => events.push(FallbackJournalEvent {
                    seq: result[0],
                    event: String::from_utf8(name[..result[1] as usize].to_vec()).map_err(trap)?,
                    target_hash: String::from_utf8(hash[..result[2] as usize].to_vec())
                        .map_err(trap)?,
                }),
            }
        }

        let mut events = Vec::new();
        let mut name = Vec::new();
        let mut hash = Vec::new();
        let mut result = [0; 3];
        let mut remaining = text.as_bytes();
        while !remaining.is_empty() {
            let mut width = remaining.len().min(65536);
            let n = loop {
                let last = width == remaining.len();
                let n = k::sec_line(&remaining[..width], last).map_err(trap)? as usize;
                if n != 0 { break n; }
                if last || width == u32::MAX as usize {
                    return Err(trap("journal line exceeds ABI"));
                }
                width = width.saturating_mul(2).min(u32::MAX as usize).min(remaining.len());
            };
            let (row, rest) = remaining.split_at(n);
            remaining = rest;
            name.resize(n, 0);
            hash.resize(n, 0);
            match k::sec_next(row, 0, &mut name, &mut hash, &mut result).map_err(trap)? {
                0 => continue,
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
        Ok(events)

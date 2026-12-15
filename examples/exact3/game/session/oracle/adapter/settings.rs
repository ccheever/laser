    fn words(&self) -> Vec<u64> {
        self.volumes
            .iter()
            .flat_map(|v| [v.bus, v.level as u64])
            .collect()
    }
    fn materialize(rows: &[u64], count: u32) -> Vec<Volume> {
        rows.chunks_exact(2)
            .take(count as usize)
            .map(|p| Volume {
                bus: p[0],
                level: p[1] as u16,
            })
            .collect()
    }
    pub fn set_volume(&mut self, bus: u64, level: u16) -> Result<(), Refusal> {
        let mut rows = self.words();
        rows.extend([0, 0]);
        let n = crate::ffi::gs_set_volume(
            &mut rows,
            self.volumes.len().try_into().unwrap(),
            bus,
            level.into(),
        )
        .unwrap();
        if n == u32::MAX {
            return Err(refusal::volume_invalid(bus, level));
        }
        assert_ne!(n, u32::MAX - 1);
        self.volumes = Self::materialize(&rows, n);
        Ok(())
    }
    pub fn encode(&self) -> Vec<u8> {
        let text = self.bindings.as_ref().map(Bindings::to_text);
        let bytes = text.as_deref().unwrap_or("").as_bytes();
        let size =
            crate::ffi::gs_settings_capacity(bytes.len() as u64, self.volumes.len() as u64)
                .unwrap();
        if size != 0 {
            let mut dst = vec![0; size as usize];
            let end = crate::ffi::gs_encode_settings(
                &mut dst,
                text.is_some() as u32,
                bytes,
                &self.words(),
            )
            .unwrap();
            assert_eq!(end, size);
            return dst;
        }
        let mut dst = Vec::with_capacity(18 + bytes.len() + self.volumes.len() * 10);
        let mut head = [0u8; 14];
        assert_eq!(
            crate::ffi::gs_encode_prefix(&mut head, text.is_some() as u32, bytes.len() as u32)
                .unwrap(),
            14
        );
        dst.extend_from_slice(&head);
        dst.extend_from_slice(bytes);
        dst.extend_from_slice(&(self.volumes.len() as u32).to_le_bytes());
        let mut has_prev = false;
        let mut prev_bus = 0u64;
        for chunk in self.volumes.chunks(100_000_000) {
            let words: Vec<u64> = chunk.iter().flat_map(|v| [v.bus, v.level as u64]).collect();
            let mut buf = vec![0u8; chunk.len() * 10];
            assert!(
                crate::ffi::gs_encode_volumes_chunk(&mut buf, &words, has_prev, prev_bus).unwrap()
            );
            dst.extend_from_slice(&buf);
            if let Some(last) = chunk.last() {
                has_prev = true;
                prev_bus = last.bus;
            }
        }
        dst
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, Refusal> {
        let bad = |code: usize| {
            refusal::settings_invalid(
                [
                    "",
                    "the header or version differs",
                    "the bytes end early",
                    "the bindings flag is neither zero nor one",
                    "bindings are not UTF-8",
                    "absent bindings have bytes",
                    "the volume count exceeds the bytes left",
                    "bytes follow the last volume",
                ][code]
                    .into(),
            )
        };
        if u32::try_from(bytes.len()).is_ok() {
            let header = crate::ffi::gs_settings_header(bytes).unwrap();
            let parsed = if header.error == 0 && header.present != 0 {
                let s = std::str::from_utf8(&bytes[14..header.end as usize]).unwrap();
                Bindings::parse(s).map(Some)
            } else {
                Ok(None)
            };
            let bindings = match crate::ffi::gs_binding_result(&header, parsed.is_err()).unwrap() {
                0 => parsed.unwrap(),
                10 => return Err(refusal::settings_invalid(parsed.unwrap_err().to_string())),
                code => return Err(bad(code as usize)),
            };
            let mut rows = vec![0; bytes.len() / 10 * 2];
            let result = crate::ffi::gs_decode_volumes(bytes, &header, &mut rows).unwrap();
            return match result.error {
                0 => Ok(Self {
                    bindings,
                    volumes: Self::materialize(&rows, result.count),
                }),
                8 => Err(refusal::volume_invalid(result.bus, result.level as u16)),
                code => Err(bad(code as usize)),
            };
        }
        let prefix = crate::ffi::gs_settings_prefix(
            &bytes[..bytes.len().min(14)],
            bytes.len() as u64,
        )
        .unwrap();
        let text_end = 14usize + prefix.end as usize;
        let header = if prefix.error == 0 {
            crate::ffi::gs_settings_text(&bytes[14..text_end], &prefix).unwrap()
        } else {
            prefix
        };
        let parsed = if header.error == 0 && header.present != 0 {
            let s = std::str::from_utf8(&bytes[14..text_end]).unwrap();
            Bindings::parse(s).map(Some)
        } else {
            Ok(None)
        };
        let bindings = match crate::ffi::gs_binding_result(&header, parsed.is_err()).unwrap() {
            0 => parsed.unwrap(),
            10 => return Err(refusal::settings_invalid(parsed.unwrap_err().to_string())),
            code => return Err(bad(code as usize)),
        };
        let tail = &bytes[text_end..];
        let meta = crate::ffi::gs_volume_header(&tail[..tail.len().min(4)], tail.len() as u64)
            .unwrap();
        if meta.error != 0 {
            return Err(bad(meta.error as usize));
        }
        let mut settings = Self::new(bindings);
        let mut offset = 4usize;
        let mut left = meta.count;
        let mut scratch = vec![0u64; (left.min(100_000_000) as usize) * 2];
        while left > 0 {
            let batch = left.min(100_000_000);
            let slice = &tail[offset..offset + (batch as usize) * 10];
            let chunk = crate::ffi::gs_decode_volume_chunk(slice, 0, batch, &mut scratch).unwrap();
            match chunk.error {
                0 => {
                    for v in Self::materialize(&scratch, chunk.count) {
                        settings.set_volume(v.bus, v.level)?;
                    }
                    offset += chunk.end as usize;
                    left -= batch;
                }
                8 => return Err(refusal::volume_invalid(chunk.bus, chunk.level as u16)),
                code => return Err(bad(code as usize)),
            }
        }
        if offset != tail.len() {
            return Err(bad(7));
        }
        Ok(settings)
    }

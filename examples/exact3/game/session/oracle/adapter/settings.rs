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
        let size = crate::ffi::gs_settings_size(
            bytes.len().try_into().unwrap(),
            self.volumes.len().try_into().unwrap(),
        )
        .unwrap();
        let mut dst = vec![0; size.try_into().unwrap()];
        let end =
            crate::ffi::gs_encode_settings(&mut dst, text.is_some() as u32, bytes, &self.words())
                .unwrap();
        assert_eq!(u64::from(end), size);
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
        let header = crate::ffi::gs_settings_header(bytes).unwrap();
        if header.error != 0 {
            return Err(bad(header.error as usize));
        }
        let bindings = if header.present == 0 {
            None
        } else {
            let s = std::str::from_utf8(&bytes[14..header.end as usize]).unwrap();
            Some(Bindings::parse(s).map_err(|e| refusal::settings_invalid(e.to_string()))?)
        };
        let mut rows = vec![0; bytes.len() / 10 * 2];
        let result = crate::ffi::gs_decode_volumes(bytes, &header, &mut rows).unwrap();
        match result.error {
            0 => Ok(Self {
                bindings,
                volumes: Self::materialize(&rows, result.count),
            }),
            8 => Err(refusal::volume_invalid(result.bus, result.level as u16)),
            code => Err(bad(code as usize)),
        }
    }

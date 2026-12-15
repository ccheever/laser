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
        let size=crate::ffi::gs_settings_capacity(bytes.len() as u64, self.volumes.len() as u64).unwrap();
        assert_ne!(size,0,"settings exceed the supported wire length");
        let mut dst=vec![0;size as usize];
        let end =
            crate::ffi::gs_encode_settings(&mut dst, text.is_some() as u32, bytes, &self.words())
                .unwrap();
        assert_eq!(end, size);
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
        if u32::try_from(bytes.len()).is_err() {
            return Err(refusal::settings_invalid("a length overflows".into()));
        }
        let header = crate::ffi::gs_settings_header(bytes).unwrap();
        let parsed=if header.error==0 && header.present!=0 {
            let s = std::str::from_utf8(&bytes[14..header.end as usize]).unwrap();
            Bindings::parse(s).map(Some)
        } else { Ok(None) };
        let bindings=match crate::ffi::gs_binding_result(&header,parsed.is_err()).unwrap() {
            0=>parsed.unwrap(),
            10=>return Err(refusal::settings_invalid(parsed.unwrap_err().to_string())),
            code=>return Err(bad(code as usize)),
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

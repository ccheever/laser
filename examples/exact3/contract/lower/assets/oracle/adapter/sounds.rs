use super::*;
#[derive(Debug, PartialEq)]
pub(crate) struct Wav {
    pub(crate) frames: u32,
    pub(crate) rate: u32,
    pub(crate) channels: u8,
}
impl Lowerer<'_> {
    pub(super) fn declare_sounds(
        &mut self,
        file: &File,
        asset_root: Option<&Path>,
    ) -> Result<(), LowerError> {
        let mut root = asset_root.unwrap_or(Path::new("")).to_path_buf();
        let mut real = std::path::PathBuf::new();
        let (mut error, mut data) = (String::new(), Vec::new());
        let mut phase = 0;
        let mut state = [0; 15];
        let mut info = [0; 4];
        let mut links = vec![0; file.sounds.len()];
        let mut heads = vec![0; file.sounds.len().min((u32::MAX / 2) as usize) * 2 + 1];
        let mut ordinal = 0;
        loop {
            // Lend at most one declaration. The final empty page lets
            // K decide when traversal stops, including on an empty file.
            let mut doc = crate::asset_document::Document::default();
            let mut rows = Vec::new();
            if let Some(sound) = file.sounds.get(ordinal) {
                let source = doc.bytes(&sound.source);
                let site = doc.span(sound.span);
                rows.push(doc.row(22, 0, &[source, site]));
            }
            doc.file(4, &rows);
            let index = 0;
            let mut names = vec![0; doc.text.len()];
            let mut ends = vec![0; rows.len()];
            let mut sites = vec![0; 2 * rows.len()];
            let count = asset_ffi::cl_assets_declarations(
                &doc.rows,
                &doc.cells,
                &doc.ranges,
                &doc.kinds,
                &doc.edges,
                &doc.text,
                4,
                &mut names,
                &mut ends,
                &mut sites,
            )
            .unwrap();
            assert_ne!(count, u32::MAX);
            ends.truncate(count as usize);
            names.truncate(ends.last().copied().unwrap_or_default() as usize);
            let text = String::from_utf8(names).unwrap();
            let mut slots = vec![0; 2 * ends.len() + 1];
            let mut dst = Vec::new();
            loop {
                dst.resize(
                    text.len() + root.as_os_str().len() * 3 + error.len() + 512,
                    0,
                );
                let display = root.to_string_lossy();
                let root_bytes = if phase == 1 {
                    display.as_bytes()
                } else {
                    root.as_os_str().as_encoded_bytes()
                };
                let rc = asset_ffi::cl_assets_sound_step(
                    phase,
                    root_bytes,
                    real.as_os_str().as_encoded_bytes(),
                    text.as_bytes(),
                    &ends,
                    index,
                    asset_root.is_some(),
                    error.as_bytes(),
                    window(&data, state[0]),
                    data.len() as u64,
                    &mut state,
                    &mut info,
                    &mut dst,
                    &mut slots,
                )
                .unwrap();
                if rc == 9 {
                    return Ok(());
                }
                let i = index as usize;
                let start = ends[..i].last().copied().unwrap_or_default() as usize;
                let source = &text[start..ends[i] as usize];
                let span = doc.site(sites[2 * i], sites[2 * i + 1]);
                // Once the path is admitted, echo the requested prior
                // ordinal until K inserts the key or reports a duplicate.
                let mut rc = rc;
                if rc == 6 {
                    let mut candidate = 0u64;
                    loop {
                        let (previous, next) = match candidate.checked_sub(1) {
                            None => (&[][..], 0),
                            Some(id) => {
                                let i = usize::try_from(id).unwrap();
                                (file.sounds[i].source.as_bytes(), links[i])
                            }
                        };
                        candidate = asset_ffi::cl_assets_sound_key(
                            source.as_bytes(),
                            ordinal as u64 + 1,
                            candidate,
                            previous,
                            next,
                            &mut heads,
                            &mut links[ordinal..=ordinal],
                        )
                        .unwrap();
                        if candidate == 0 {
                            break;
                        }
                        if candidate == u64::MAX {
                            rc = 8;
                            break;
                        }
                        assert!(candidate <= ordinal as u64);
                    }
                }
                match rc {
                    10 => continue,
                    0 | 8 => {
                        state.fill(0);
                        if rc == 0 {
                            let mut pool = vec![0; source.len() + 64];
                            let mut row = [0; 7];
                            assert!(
                                asset_ffi::cl_assets_plan_sound(
                                    text.as_bytes(),
                                    &ends,
                                    index,
                                    &info,
                                    &dst,
                                    &mut pool,
                                    &mut row
                                )
                                .unwrap()
                            );
                            let get = |a: u32, b: u32| {
                                std::str::from_utf8(&pool[a as usize..b as usize]).unwrap()
                            };
                            self.b.sound(
                                get(row[0], row[1]),
                                row[4],
                                row[5],
                                u8::try_from(row[6]).unwrap(),
                                get(row[2], row[3]),
                            );
                        }
                        phase = 1;
                        data.clear();
                        ordinal += 1;
                        break;
                    }
                    1..=4 => {
                        let id = [
                            "",
                            "lower-sound-path",
                            "lower-sound-unreadable",
                            "lower-sound-format",
                            "lower-sound-long",
                        ][rc as usize];
                        dst.truncate(info[3] as usize);
                        return err(id, String::from_utf8(dst).unwrap(), span);
                    }
                    5..=7 => {
                        phase = rc - 4;
                        let result = match rc {
                            5 => root.canonicalize().map(|p| root = p),
                            6 => root.join(source).canonicalize().map(|p| real = p),
                            _ => crate::icons::ordinary(&real).map(|b| data = b),
                        };
                        if let Err(e) = result {
                            error = e.to_string();
                        }
                    }
                    _ => unreachable!(),
                }
            }
        }
    }
}
pub(crate) fn parse(bytes: &[u8]) -> Result<Wav, String> {
    let mut data = [0; 3];
    let mut dst = vec![0; 128];
    let mut state = [0; 6];
    let n = loop {
        let rc = asset_ffi::cl_sounds_parse(
            window(bytes, state[0]),
            bytes.len() as u64,
            &mut state,
            &mut data,
            &mut dst,
        )
        .unwrap();
        if rc != u32::MAX - 2 {
            break rc;
        }
    };
    if n == 0 {
        return Ok(Wav {
            frames: data[0],
            rate: data[1],
            channels: u8::try_from(data[2]).unwrap(),
        });
    }
    dst.truncate(n as usize);
    Err(String::from_utf8(dst).unwrap())
}

fn window(data: &[u8], offset: u64) -> &[u8] {
    let rest = &data[usize::try_from(offset).unwrap()..];
    &rest[..rest.len().min(65536)]
}

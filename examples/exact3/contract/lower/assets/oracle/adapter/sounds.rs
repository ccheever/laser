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
        let mut text = String::new();
        let ends: Vec<_> = file
            .sounds
            .iter()
            .map(|s| {
                text.push_str(&s.source);
                u32::try_from(text.len()).expect("asset offset exceeds u32")
            })
            .collect();
        let mut root = asset_root.unwrap_or(Path::new("")).to_path_buf();
        let mut real = std::path::PathBuf::new();
        let (mut error, mut data) = (String::new(), Vec::new());
        let (mut phase, mut index) = (0, 0u32);
        let mut info = [0; 4];
        let mut slots = vec![0; 2 * ends.len() + 1];
        let mut dst = Vec::new();
        loop {
            dst.resize(text.len() + root.as_os_str().len() * 3 + error.len() + 512, 0);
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
                &data,
                &mut info,
                &mut dst,
                &mut slots,
            )
            .unwrap();
            if rc == 9 {
                return Ok(());
            }
            let sound = &file.sounds[index as usize];
            match rc {
                0 | 8 => {
                    if rc == 0 {
                        let digest = std::str::from_utf8(&dst[..64]).unwrap();
                        self.b.sound(
                            &sound.source,
                            info[0],
                            info[1],
                            u8::try_from(info[2]).unwrap(),
                            digest,
                        );
                    }
                    index += 1;
                    phase = 1;
                    data.clear();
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
                    return err(id, String::from_utf8(dst).unwrap(), sound.span);
                }
                5..=7 => {
                    phase = rc - 4;
                    let result = match rc {
                        5 => root.canonicalize().map(|p| root = p),
                        6 => root.join(&sound.source).canonicalize().map(|p| real = p),
                        _ => std::fs::read(&real).map(|b| data = b),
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
pub(crate) fn parse(bytes: &[u8]) -> Result<Wav, String> {
    let mut data = [0; 3];
    let mut dst = vec![0; 128];
    let n = asset_ffi::cl_sounds_parse(bytes, &mut data, &mut dst).unwrap();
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

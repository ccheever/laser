use super::LoadError;
use crate::{data::DecodeError, gc};

pub fn compact_save(src: &[u8]) -> Result<Vec<u8>, LoadError> {
    encode(src, false)
}

pub(super) fn encode(src: &[u8], snapshot: bool) -> Result<Vec<u8>, LoadError> {
    let run = if snapshot {
        gc::gc_frozen_snapshot_to_save_bytes
    } else {
        gc::gc_compact_save
    };
    let mut dst = vec![0; src.len() + 32];
    let mut size = 256;
    let mut work = src.len().max(512);
    loop {
        let r = run(
            src,
            &mut vec![0; size],
            &mut vec![0; size],
            &mut vec![0; work],
            &mut dst,
        )
        .unwrap();
        let at = r.at as usize;
        let id = r.ty;
        return Err(match r.code {
            0 => {
                dst.truncate(r.written as usize);
                return Ok(dst);
            }
            1 => DecodeError::End { at }.into(),
            2 if r.why == 10 => LoadError::DuplicateCapability {
                name: std::str::from_utf8(&src[at..r.pos as usize])
                    .unwrap()
                    .into(),
            },
            2 => DecodeError::Invalid {
                at,
                what: match r.why {
                    2 => "a length within the bytes",
                    3 => "a count within the bytes",
                    4 => "UTF-8",
                    5 => "the end of the value",
                    6 => "a shape",
                    7 => "a shape nested at most 64 deep",
                    8 => "unique field tags; give each field its own tag",
                    9 => "a count whose entries fit in the remaining bytes",
                    11 => "resources in increasing id order; write each resource once in id order",
                    12 => "valid compact save section",
                    _ => unreachable!(),
                },
            }
            .into(),
            8 => {
                if r.reads == 0 {
                    size *= 2
                } else {
                    work *= 2;
                    dst.resize(dst.len() * 2, 0)
                }
                continue;
            }
            10 => LoadError::UnknownStorage {
                id,
                storage: u8::try_from(r.tag).unwrap(),
            },
            11 => LoadError::DuplicateResource { id },
            12 => LoadError::ContentSection { id },
            20 => LoadError::NotASave,
            21 => LoadError::Version {
                saved: u32::try_from(id).unwrap(),
            },
            22 => LoadError::Chance {
                saved: id,
                current: crate::chance::CHANCE_ID,
            },
            _ => unreachable!(),
        });
    }
}

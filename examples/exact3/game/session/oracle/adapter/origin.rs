use crate::ffi;
fn request(op: u32, completed: u32, supplied: bool, bare: bool) -> u32 {
    ffi::gs_origin_request(op, completed, supplied, bare).unwrap()
}
impl Origin {
    pub fn of<G: Game>(
        identity: Identity,
        args: Vec<u8>,
        seed: u64,
        producers: fn(&mut Renderer),
    ) -> Origin {
        Self::bind::<G, false>(identity, args, seed, producers)
    }
    pub fn supplied<G: Game>(
        identity: Identity,
        args: Vec<u8>,
        seed: u64,
        producers: fn(&mut Renderer),
    ) -> Origin {
        Self::bind::<G, true>(identity, args, seed, producers)
    }
    fn bind<G: Game, const CONTENT: bool>(
        identity: Identity,
        args: Vec<u8>,
        seed: u64,
        producers: fn(&mut Renderer),
    ) -> Origin {
        Origin {
            identity,
            args,
            seed,
            producers,
            accepts: None,
            new: |mut bytes, seed, id| {
                let mut effect = request(0, 0, CONTENT, false);
                let mut content = None;
                let mut args = None;
                loop {
                    match effect {
                        1 => {
                            let (source, starts, rest) = supplied(bytes)?;
                            content = Some((source, starts));
                            bytes = rest;
                        }
                        2 => {
                            args = Some(
                                data::decode::<G::Args>(bytes)
                                    .map_err(|e| refusal::bad_args(refusal::decode_error(e)))?,
                            )
                        }
                        3 => {
                            return Sim::new::<G>(args.unwrap(), seed, id)
                                .map_err(refusal::sim_error)
                        }
                        4 => {
                            let (source, starts) = content.unwrap();
                            return Sim::new_with::<G>(args.unwrap(), seed, id, &source, &starts)
                                .map_err(refusal::sim_error);
                        }
                        _ => unreachable!(),
                    }
                    effect = request(0, effect, CONTENT, false);
                }
            },
            load: |mut bytes| {
                let mut effect = request(1, 0, CONTENT, false);
                let mut content = None;
                let refused = |e| refusal::load_failed(refusal::load_error(e));
                loop {
                    match effect {
                        5 => {
                            let (save, source) = split_supplied_blob(bytes)?;
                            bytes = save;
                            content = Some(source);
                        }
                        6 => return Sim::load::<G>(bytes).map_err(refused),
                        7 => {
                            return Sim::load_with::<G>(bytes, content.as_ref().unwrap())
                                .map_err(refused)
                        }
                        _ => unreachable!(),
                    }
                    effect = request(1, effect, CONTENT, false);
                }
            },
            #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
            adopt: Sim::adopt_save::<G>,
            #[cfg(not(target_arch = "wasm32"))]
            whole: |s, save| match request(2, 0, CONTENT, false) {
                9 => s.with_content(&save),
                10 => save,
                _ => unreachable!(),
            },
            #[cfg(not(target_arch = "wasm32"))]
            typed: None,
            #[cfg(not(target_arch = "wasm32"))]
            typed_new: None,
            #[cfg(not(target_arch = "wasm32"))]
            native_producers: None,
        }
    }
}
type Supplied<'a> = (crate::core::Content, Vec<(u64, u64)>, &'a [u8]);
pub(crate) fn supplied(bytes: &[u8]) -> Result<Supplied<'_>, Refusal> {
    use data::DecodeError;
    let source = crate::core::Content::default();
    let mut keys = Vec::new();
    let mut row = ffi::gs_content_row(bytes, 0, 0, true).unwrap();
    loop {
        let at = row.at as usize;
        let error = match row.tag {
            0 => return Ok((source, keys, &bytes[row.end as usize..])),
            1 => DecodeError::End { at },
            2 => DecodeError::Invalid {
                at,
                what: "a count within the bytes",
            },
            3 => DecodeError::Invalid {
                at,
                what: "a length within the bytes",
            },
            4 => {
                keys.push((
                    row.key,
                    source.add(&bytes[row.first as usize..row.end as usize]),
                ));
                row = ffi::gs_content_row(bytes, row.end, row.left, false).unwrap();
                continue;
            }
            _ => unreachable!(),
        };
        return Err(refusal::bad_args(refusal::decode_error(error)));
    }
}
fn split_supplied_blob(bytes: &[u8]) -> Result<(&[u8], crate::core::Content), Refusal> {
    let at = bytes.len().saturating_sub(4);
    let save = if u32::try_from(bytes.len()).is_ok() {
        let s = ffi::gs_split_blob(bytes).unwrap();
        if s > u32::MAX as u64 { u64::MAX } else { s }
    } else {
        ffi::gs_split_blob_tail(&bytes[at..], bytes.len() as u64).unwrap()
    };
    if save == u64::MAX {
        return Err(refusal::load_failed(refusal::load_error(
            exact_game_core::LoadError::NotASave,
        )));
    }
    let save = usize::try_from(save).unwrap();
    let (source, _, _) = supplied(&bytes[save..at])?;
    Ok((&bytes[..save], source))
}
#[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
pub fn split_with_content(bytes: &[u8]) -> Result<(&[u8], Option<crate::core::Content>), Refusal> {
    let mut effect = request(3, 0, false, false);
    loop {
        match effect {
            8 => effect = request(3, effect, false, Sim::inspect(bytes).is_ok()),
            10 => return Ok((bytes, None)),
            5 => {
                let (save, content) = split_supplied_blob(bytes)?;
                return Ok((save, Some(content)));
            }
            _ => unreachable!(),
        }
    }
}

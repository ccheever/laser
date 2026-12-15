fn value(
    s: &Shape,
    names: &Names,
    r: &mut Reader<'_>,
    w: &mut Writer,
    words: &mut Words<'_>,
    from_text: bool,
) -> Result<(), Error> {
    use grbindings::ffi::*;
    let mut shape = Writer::new();
    s.encode(&mut shape);
    let mut nodes = vec![0; shape.as_bytes().len() * 8];
    let mut q = gr_walk_begin(shape.as_bytes(), &mut nodes).unwrap();
    loop {
        match q.code {
            0 => {}
            940 => return Err(refusal::event_tag()),
            956 => return Err(refusal::nothing_held(q.count as usize, r.position())),
            _ => return Err(refusal::shape_record()),
        }
        let mut answer = 0;
        match (q.kind, from_text) {
            (19, _) => return Ok(()),
            (0..=10, true) => {
                words.fits(w, 8)?;
                let mut bytes = [0; 8];
                let n = gr_atom_read(&mut bytes, q.kind, words.next()?.as_bytes()).unwrap();
                if n == u32::MAX {
                    return Err(refusal::event_number());
                }
                w.raw(&bytes[..n as usize]);
            }
            (0..=10, false) => {
                let at = r.position();
                let bytes = r
                    .take(gr_event_width(q.kind).unwrap() as usize)
                    .map_err(malformed)?;
                let mut word = [0; 512];
                let n = gr_atom_text(&mut word, q.kind, bytes).unwrap();
                if n == u32::MAX {
                    return Err(malformed(exact_game_data::DecodeError::Invalid {
                        at,
                        what: "a bool",
                    }));
                }
                words
                    .out
                    .push(std::str::from_utf8(&word[..n as usize]).unwrap().to_owned());
            }
            (11, true) => {
                let v = words.next()?;
                words.fits(w, gr_name_cost(v.as_bytes()).unwrap() as usize)?;
                w.str(&super::text::unname(v)?);
            }
            (11, false) => words
                .out
                .push(super::text::name(r.str().map_err(malformed)?)),
            (18, true) => {
                let hex = words
                    .next()?
                    .strip_prefix("0x")
                    .ok_or_else(refusal::payload_prefix)?;
                words.fits(w, 4 + hex.len() / 2)?;
                w.bytes(&super::text::unhex(hex)?);
            }
            (18, false) => words.out.push(format!(
                "0x{}",
                super::text::hex(r.bytes().map_err(malformed)?)
            )),
            (12, true) => {
                let value =
                    gr_sequence(words.next()?.as_bytes(), u32::try_from(words.left).map_err(|_|refusal::event_count())?, q.empty != 0).unwrap();
                answer = value.written;
                match value.code {
                    956 => return Err(refusal::nothing_held(answer as usize, r.position())),
                    936 => return Err(refusal::event_count()),
                    _ => {}
                }
                words.fits(w, 4)?;
                w.u32(answer);
            }
            (12, false) => {
                answer = u32::try_from(crate::codec::count(r, usize::from(q.empty == 0))?).map_err(|_|refusal::event_count())?;
                words.out.push(answer.to_string());
            }
            (14, true) => {
                answer = gr_event_option(words.next()?.as_bytes()).unwrap();
                if answer == u32::MAX {
                    return Err(refusal::option_word());
                }
                words.fits(w, 1)?;
                w.bool(answer != 0);
            }
            (14, false) => {
                let some = r.bool().map_err(malformed)?;
                words.out.push(if some { "some" } else { "none" }.into());
                answer = some as u32;
            }
            (16, true) => {
                let text = words.next()?;
                let mut child = q.node + 8;
                let mut found = None;
                for _ in 0..q.count {
                    let tag = gr_variant_at(&nodes, child).unwrap();
                    if named(names, (q.id, tag)).map(String::as_str) == Some(text) {
                        found = Some(tag);
                        break;
                    }
                    child = gr_variant_after(&nodes, child).unwrap();
                }
                answer = found.ok_or_else(|| refusal::event_name(text.to_owned()))?;
                words.fits(w, 4)?;
                w.u32(answer);
            }
            (16, false) => {
                answer = r.u32().map_err(malformed)?;
                words.out.push(
                    named(names, (q.id, answer))
                        .ok_or_else(refusal::missing_event_name)?
                        .clone(),
                );
            }
            (13 | 15 | 17, _) => {}
            _ => unreachable!(),
        }
        q = gr_walk_next(&mut nodes, &q, answer).unwrap();
    }
}

fn frame(w: &Writer, ordinal: u64, body: &str, shapes: &[u8]) -> Result<Vec<u8>, Error> {
    use grbindings::ffi::*;
    let count = gr_frame_count(body.as_bytes()).unwrap();
    let mut data = Writer::new();
    let mut at = 0;
    for _ in 0..count {
        let end = gr_event_end(body.as_bytes(), at).unwrap();
        let used = gr_event_offset(
            grbindings::width(w.as_bytes().len()),
            grbindings::width(data.as_bytes().len()),
        )
        .unwrap() as usize;
        let e = crate::events::read(&body[at as usize..end as usize], shapes, used)?;
        data.raw(&crate::codec::event_bytes(&e));
        room(
            w,
            gr_text_frame_size(grbindings::width(data.as_bytes().len())).unwrap() as usize,
        )?;
        at = gr_after_event(end).unwrap() as u32;
    }
    let mut dst =
        vec![0; gr_text_frame_size(grbindings::width(data.as_bytes().len())).unwrap() as usize];
    let n = gr_frame_bytes(&mut dst, ordinal, count, data.as_bytes()).unwrap();
    assert_eq!(n as usize, dst.len());
    Ok(dst)
}
impl Capsule {
    pub fn to_text(&self) -> Result<String, Error> {
        use grbindings::ffi::*;
        let mut out = vec![0; 32];
        let n = gr_text_header(&mut out, !data::shown("names").is_empty()).unwrap();
        if n == 938 {
            return Err(refusal::text_names());
        }
        out.truncate(n as usize);
        let input_shapes = &self.header.input_shapes;
        #[cfg(test)]
        let current = crate::events::metadata(&InputEvent::shape());
        #[cfg(test)]
        let input_shapes = if crate::fault!(self, IgnoreNames) {
            &current
        } else {
            input_shapes
        };
        let mut tick = 0;
        for p in parts(&self.encode())? {
            let mut rendered = Writer::new();
            if gr_text_frame(p.tag as u32).unwrap() {
                let FrameData(_, events) =
                    crate::codec::decoded_frame(&p.bytes).map_err(malformed)?;
                for event in events {
                    let text = crate::events::render(&event, input_shapes)?;
                    rendered.raw(&crate::codec::block(None, text.as_bytes()));
                }
            }
            let mut line = vec![0; 96 + p.bytes.len() * 2 + rendered.as_bytes().len()];
            let q = gr_write_line(
                &mut line,
                p.tag as u32,
                tick,
                &p.bytes,
                rendered.as_bytes(),
                crate::fault!(self, CrashMarkerOptional),
            )
            .unwrap();
            assert_eq!(q.code, 0);
            tick = q.tick;
            let n = gr_finish_line(&mut line, q.written).unwrap();
            out.extend_from_slice(&line[..n as usize]);
            if gr_text_gate(true, out.len() as u64, b"exact3-capsule-4").unwrap() == 959 {
                return Err(refusal::text_size(out.len(), MAX_CAPSULE_TEXT));
            }
        }
        Ok(String::from_utf8(out).unwrap())
    }
    pub fn from_text(text: &str) -> Result<Self, Error> {
        use grbindings::ffi::*;
        let names = !data::shown("names").is_empty();
        match gr_text_gate(names, text.len() as u64, b"exact3-capsule-4").unwrap() {
            938 => return Err(refusal::text_names()),
            959 => return Err(refusal::text_size(text.len(), MAX_CAPSULE_TEXT)),
            _ => {}
        }
        let header = gr_text_span(text.as_bytes(), 0).unwrap();
        if gr_text_gate(
            names,
            text.len() as u64,
            &text.as_bytes()[..header.written as usize],
        )
        .unwrap()
            != 0
        {
            return Err(refusal::text_version());
        }
        let mut w = Writer::new();
        w.raw(MAGIC);
        let mut cursor = GrTextCursor::default();
        let mut shapes = vec![];
        let mut at = header.at;
        while (at as usize) < text.len() {
            let span = gr_text_span(text.as_bytes(), at).unwrap();
            let line = &text[at as usize..(at + span.written) as usize];
            at = span.at;
            let plan = gr_line(line.as_bytes(), cursor.tick, cursor.active != 0).unwrap();
            match plan.code {
                0 => {}
                945 => return Err(refusal::text_field()),
                946 => return Err(refusal::text_number()),
                948 => return Err(refusal::text_tick_first()),
                950 => return Err(refusal::optional_payload()),
                951 => return Err(refusal::text_part()),
                _ => unreachable!(),
            }
            cursor = gr_text_update(&cursor, &plan).unwrap();
            let tag = plan.tag as u16;
            let required = plan.required != 0;
            let rest = &line[plan.body as usize..];
            let bytes = match plan.format {
                0 => vec![],
                1 => {
                    let pair = gr_identity(rest.as_bytes()).unwrap();
                    match pair.code {
                        945 => return Err(refusal::text_field()),
                        946 => return Err(refusal::text_number()),
                        949 => return Err(refusal::identity_field()),
                        _ => {}
                    }
                    crate::codec::scalar_bytes(tag, pair.logic, pair.content)
                }
                2 => payload(&w, rest)?,
                3 | 4 => crate::codec::scalar_bytes(tag, plan.value, 0),
                5 => frame(&w, plan.value, rest, &shapes)?,
                _ => unreachable!(),
            };
            room(&w, bytes.len())?;
            if cursor.shape != 0 {
                shapes = bytes.clone();
            }
            Part {
                tag,
                required,
                bytes,
            }
            .write(&mut w);
        }
        Self::decode(w.as_bytes())
    }
}

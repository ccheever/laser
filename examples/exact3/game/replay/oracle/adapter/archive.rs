use exact_game_core::data::DecodeError;
use grbindings::ffi as k;

pub(crate) fn play(sim: &mut Sim, records: &[Record], to: Tick) -> Result<u64, Error> {
    let mut q = k::gr_play(sim.tick().0, to.0).unwrap();
    loop {
        let record = records.get(q.next as usize);
        let value = match q.request {
            0 => return Ok(q.steps),
            1 => record.map_or(0, |r| r.tick.0),
            2 => {
                for e in record.unwrap().frames.iter().flat_map(Frame::events) {
                    sim.input(e.clone()).map_err(cause::call)?;
                }
                0
            }
            3 => {
                sim.step(1);
                sim.tick().0
            }
            993 => return Err(refusal::stalled(q.tick, q.to)),
            _ => unreachable!(),
        };
        q = k::gr_play_result(&q, record.is_some(), value).unwrap();
    }
}

fn encoded(r: &Record) -> Vec<u8> {
    let mut w = Writer::new();
    for f in &r.frames {
        w.raw(&crate::codec::block(Some(f.tag()),&f.bytes()));
    }
    let mut dst = vec![0; 38 + w.as_bytes().len()];
    let n = k::gr_archive_write(
        &mut dst,
        r.tick.0,
        r.hash.unwrap_or(0),
        r.emitted.unwrap_or(0),
        r.chain,
        r.hash.is_some(),
        r.emitted.is_some(),
        grbindings::width(r.frames.len()),
        w.as_bytes(),
    )
    .unwrap();
    assert!(n as usize <= dst.len());
    dst.truncate(n as usize);
    dst
}
fn status(code: u32, at: u32, why: u32) -> Result<(), DecodeError> {
    if code == 0 {
        return Ok(());
    }
    let at = at as usize;
    if code == 1 {
        return Err(DecodeError::End { at });
    }
    let what = match why {
        1 => "a bool",
        2 => "a length within the bytes",
        3 => "a count within the bytes",
        5 => "the end of the value",
        6 => "a frame's tag",
        7 => "records in tick order",
        _ => unreachable!(),
    };
    Err(DecodeError::Invalid { at, what })
}
fn span(data: &[u8], pos: u32, op: u32) -> Result<k::GDReader, DecodeError> {
    let r = k::gr_archive_span(data, pos, op).unwrap();
    status(r.code, r.at, r.why)?;
    Ok(r)
}
fn payload<'a>(data: &'a [u8], r: &k::GDReader) -> &'a [u8] {
    &data[(r.pos - r.tag) as usize..r.pos as usize]
}
pub(crate) fn decoded(bytes: &[u8]) -> Result<Vec<Record>, DecodeError> {
    let count = span(bytes, 0, 0)?;
    let mut at = count.pos;
    let mut records = Vec::<Record>::new();
    for _ in 0..count.tag {
        let part = span(bytes, at, 1)?;
        let data = payload(bytes, &part);
        at = part.pos;
        let r = k::gr_archive_open(data).unwrap();
        status(r.code, r.at, r.why)?;
        let mut pos = r.pos;
        let mut frames = vec![];
        let tick = Tick(r.tick);
        for _ in 0..r.frames {
            let f = span(data, pos, 2)?;
            let crate::capsule::FrameData(ordinal, events) =
                crate::codec::decoded_frame(payload(data, &f))?;
            pos = f.pos;
            frames.push(match k::gr_archive_tag(f.ty).unwrap() {
                1 => Frame::Arguments {
                    tick,
                    ordinal,
                    events,
                },
                2 => Frame::Messages {
                    tick,
                    ordinal,
                    events,
                },
                3 => Frame::Player {
                    tick,
                    ordinal,
                    events,
                    player: exact_game_core::Player(f.ty as u8),
                },
                _ => {
                    status(2, pos, 6)?;
                    unreachable!()
                }
            });
        }
        let why = k::gr_archive_end(
            pos,
            grbindings::width(data.len()),
            records.last().map_or(0, |r| r.tick.0),
            r.tick,
            !records.is_empty(),
        )
        .unwrap();
        status(why, if why == 7 { at } else { pos }, why)?;
        records.push(Record {
            tick,
            frames,
            hash: (r.hashed != 0).then_some(r.hash),
            emitted: (r.digest != 0).then_some(r.emitted),
            chain: r.chain,
        });
    }
    let why = k::gr_archive_end(at, grbindings::width(bytes.len()), 0, 0, false).unwrap();
    status(why, at, why)?;
    Ok(records)
}

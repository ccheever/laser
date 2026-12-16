// Canonical records consume a prefix of the surrounding Reader. The K
// cursor owns both the failure position and progress after the failure.
use crate::registered::{gc_registered_read, gc_registered_write, GcDecoded};

fn registered_fields(tag: u32, r: &mut data::Reader<'_>) -> Result<GcDecoded, DecodeError> {
    let row = gc_registered_read(
        tag,
        r.delivery_input(),
        r.position().try_into().unwrap(),
        false,
    )
    .unwrap();
    r.delivery_seek(row.pos as usize);
    decode_status(row.code, row.at, row.why)?;
    Ok(row)
}

fn registered_leaf(tag: u32, bytes: &[u8]) -> Result<(u64, &str), DecodeError> {
    let row = gc_registered_read(tag, bytes, 0, true).unwrap();
    decode_status(row.code, row.at, row.why)?;
    Ok((row.bits, topic(&row, bytes)))
}

fn topic<'a>(row: &GcDecoded, bytes: &'a [u8]) -> &'a str {
    std::str::from_utf8(&bytes[row.topic as usize..(row.topic + row.text) as usize]).unwrap()
}

fn body(row: &GcDecoded, bytes: &[u8]) -> Vec<u8> {
    bytes[row.payload as usize..(row.payload + row.length) as usize].to_vec()
}

fn key_fields(row: &GcDecoded) -> CueKey {
    CueKey {
        tick: Tick(row.bits),
        kind: row.kind,
        source: (row.present != 0).then_some(Entity {
            index: row.index,
            generation: row.generation,
        }),
        n: row.n,
    }
}

fn write_record(
    w: &mut data::Writer,
    tag: u32,
    tick: Tick,
    key: Option<&CueKey>,
    topic: &[u8],
    payload: &[u8],
) {
    let source = key.and_then(|k| k.source);
    let entity = source.unwrap_or_default();
    let write = |dst: &mut [u8]| {
        gc_registered_write(
            tag,
            tick.0,
            key.map_or(0, |k| k.kind),
            source.is_some(),
            entity.index,
            entity.generation,
            key.map_or(0, |k| k.n),
            topic,
            payload,
            dst,
        )
        .unwrap()
    };
    let size = write(&mut []);
    assert_ne!(size, 0);
    let mut bytes = vec![0; size as usize];
    assert_eq!(write(&mut bytes), size);
    w.raw(&bytes);
}

impl Message {
    fn delivery_encode(&self, w: &mut data::Writer) {
        write_record(w, 12, self.tick, None, self.topic.as_bytes(), &self.payload)
    }
    fn delivery_decode(r: &mut data::Reader<'_>) -> Result<Self, DecodeError> {
        let row = registered_fields(12, r)?;
        Ok(Self {
            tick: Tick(row.bits),
            topic: topic(&row, r.delivery_input()).to_owned(),
            payload: body(&row, r.delivery_input()),
        })
    }
}

impl CueKey {
    fn delivery_encode(&self, w: &mut data::Writer) {
        write_record(w, 13, self.tick, Some(self), &[], &[])
    }
    fn delivery_decode(r: &mut data::Reader<'_>) -> Result<Self, DecodeError> {
        Ok(key_fields(&registered_fields(13, r)?))
    }
}

impl Cue {
    fn delivery_encode(&self, w: &mut data::Writer) {
        write_record(w, 14, self.key.tick, Some(&self.key), &[], &self.payload)
    }
    fn delivery_decode(r: &mut data::Reader<'_>) -> Result<Self, DecodeError> {
        let row = registered_fields(14, r)?;
        Ok(Self {
            key: key_fields(&row),
            payload: body(&row, r.delivery_input()),
        })
    }
}

fn registered_skip(tag: u32, r: &mut data::Reader<'_>) -> Result<(), DecodeError> {
    let row = crate::registered::gc_registered_skip(
        tag,
        r.delivery_input(),
        r.position().try_into().unwrap(),
    )
    .unwrap();
    r.delivery_seek(row.pos as usize);
    decode_status(row.code, row.at, row.why)
}

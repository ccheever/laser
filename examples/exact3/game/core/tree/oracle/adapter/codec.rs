// Data for Links and the debug WorldMatrix through K (tree/codec.lsrk), in
// place of the derive. K declares both shapes in the published
// game/data graph, writes and reads every value, plans a Links record a
// save holds with other fields, and gives the shape and the about as data.
// This side lends the graph's memory, grown at K's request, takes the
// bytes K reads, and turns K's answers into the crate's types: DecodeError,
// Shape and About. Shape and About hold `&'static str` names and `fn`
// pointers, so the names K gives are leaked once and each About chain
// K describes is mapped to the function that returns it.
use ::exact_game_core::data::{
    About, DecodeError, Fields, Form, Reader, Shape, Told, Writer, DESCRIBED,
};
use std::sync::OnceLock;

struct CodecGraph {
    words: Vec<u64>,
    bytes: Vec<u8>,
    meta: [u32; 6],
}

fn codec_graph() -> &'static CodecGraph {
    static GRAPH: OnceLock<CodecGraph> = OnceLock::new();
    GRAPH.get_or_init(|| {
        let (mut words, mut bytes, mut meta) = (Vec::new(), Vec::new(), [0u32; 6]);
        loop {
            let r = k::gc_tree_codec_declare(&mut words, &mut bytes, &mut meta).unwrap();
            match r.code {
                0 => return CodecGraph { words, bytes, meta },
                8 => {
                    words.resize(r.words as usize, 0);
                    bytes.resize(r.bytes as usize, 0);
                }
                code => panic!("K refused the codec declarations: {code}"),
            }
        }
    })
}

fn codec_write(which: u32, values: &[u64], some: u32, w: &mut Writer) {
    let g = codec_graph();
    let mut dst = [0u8; 64];
    let n = k::gc_tree_codec_write(&g.words, &g.meta, which, values, some, &mut dst).unwrap();
    assert!(n != u32::MAX, "K refused to write a value of its own shape");
    w.raw(&dst[..n as usize]);
}

/// DecodeError::Invalid's text for each of K's why codes, leaked once.
fn codec_what(why: u32) -> &'static str {
    static TEXT: OnceLock<Vec<&'static str>> = OnceLock::new();
    let text = TEXT.get_or_init(|| {
        (0..=12)
            .map(|why| {
                let mut dst = [0u8; 96];
                let n = k::gc_tree_codec_what(why, &mut dst).unwrap() as usize;
                let s = std::str::from_utf8(&dst[..n.min(96)]).expect("K's text is UTF-8");
                &*Box::leak(s.to_owned().into_boxed_str())
            })
            .collect()
    });
    text.get(why as usize).copied().unwrap_or("")
}

fn codec_error(r: &k::GcTreeRead, base: usize) -> DecodeError {
    let at = base + r.at as usize;
    match r.code {
        1 => DecodeError::End { at },
        2 => DecodeError::Invalid { at, what: codec_what(r.why) },
        3 => DecodeError::UnknownField { ty: r.ty, tag: r.tag },
        4 => DecodeError::MissingField { ty: r.ty, tag: r.tag },
        5 => DecodeError::UnknownVariant { ty: r.ty, tag: r.tag },
        6 => DecodeError::TooLong { capacity: r.at as usize, len: r.why as usize },
        7 => DecodeError::Reshaped { ty: r.ty },
        code => panic!("K's codec answered code {code}"),
    }
}

const CODEC_LINKS: u64 = ::exact_game_core::data::fnv1a(b"exact.links");

/// One value read by K from the reader's position. Links saved with other
/// fields than it declares is read through K's plan of them.
fn codec_read(which: u32, r: &mut Reader, got: &mut [u64]) -> Result<u32, DecodeError> {
    let g = codec_graph();
    let base = r.position();
    let src = r.rest();
    let saved = if which == 0 { r.saved_fields(CODEC_LINKS) } else { None };
    let res = match saved {
        None => k::gc_tree_codec_read(&g.words, &g.meta, which, src, got).unwrap(),
        Some(saved) => {
            let (mut tags, mut skips) = (Vec::new(), Writer::new());
            for field in saved.iter() {
                match &field.skip {
                    Some(shape) => {
                        tags.push(u32::MAX);
                        shape.encode(&mut skips);
                    }
                    None => tags.push(field.tag),
                }
            }
            let skips = skips.into_bytes();
            let mut scratch = Vec::new();
            loop {
                let res = k::gc_tree_links_planned(&g.words, &g.meta, src, &tags, &skips, &mut scratch, got).unwrap();
                if res.code != 8 {
                    break res;
                }
                scratch.resize(res.at as usize, 0);
            }
        }
    };
    if res.code != 0 {
        // The reader stands where K stopped, as the derive's reader would.
        r.take((res.read as usize).min(src.len()))?;
        return Err(codec_error(&res, base));
    }
    r.take(res.read as usize)?;
    Ok(res.some)
}

/// Shape::decode of K's wire form, named with K's names, once per type.
fn codec_shape(which: u32) -> Shape {
    static SHAPES: [OnceLock<Shape>; 2] = [OnceLock::new(), OnceLock::new()];
    SHAPES[which as usize]
        .get_or_init(|| {
            let g = codec_graph();
            let (mut wire, mut names, mut types) = ([0u8; 256], [0u8; 512], [0u8; 512]);
            let n = k::gc_tree_codec_shape(&g.words, &g.bytes, &g.meta, which, &mut wire, &mut names, &mut types).unwrap();
            assert!(n.wire != u32::MAX && n.names != u32::MAX && n.types != u32::MAX);
            let mut shape = Shape::decode(&mut Reader::new(&wire[..n.wire as usize])).expect("K's wire form");
            let entries = |s: &[u8]| {
                let mut list = Vec::new();
                let mut at = 0;
                while at < s.len() {
                    let len = u32::from_le_bytes(s[at..at + 4].try_into().unwrap()) as usize;
                    let text = std::str::from_utf8(&s[at + 4..at + 4 + len]).expect("K's names are UTF-8");
                    list.push(&*Box::leak(text.to_owned().into_boxed_str()));
                    at += 4 + len;
                }
                list
            };
            let names = entries(&names[..n.names as usize]);
            let types = entries(&types[..n.types as usize]);
            let mut node = 0;
            codec_name(&mut shape, &names, &types, &mut node);
            assert_eq!(node, names.len());
            shape
        })
        .clone()
}

fn codec_name(shape: &mut Shape, names: &[&'static str], types: &[&'static str], node: &mut usize) {
    let at = *node;
    *node += 1;
    match shape {
        Shape::Record(r) => {
            r.name = types[at];
            for f in r.fields.iter_mut() {
                f.name = names[*node];
                codec_name(&mut f.shape, names, types, node);
            }
        }
        Shape::Option(item) | Shape::Seq(item, _) | Shape::Array(item, _) => codec_name(item, names, types, node),
        _ => {}
    }
}

fn codec_items1() -> About {
    About::Items(About::plain)
}

fn codec_items2() -> About {
    About::Items(codec_items1)
}

/// About from K's rows: the record, its form and Rust name, and for each
/// field the length of its Items chain down to Plain.
fn codec_about(which: u32) -> About {
    static ABOUT: [OnceLock<(&'static str, Form, &'static [Told])>; 2] = [OnceLock::new(), OnceLock::new()];
    let (name, form, fields) = *ABOUT[which as usize].get_or_init(|| {
        let (mut rows, mut text) = ([0u32; 6 * 16], [0u8; 64]);
        let a = k::gc_tree_codec_about(which, &mut rows, &mut text).unwrap();
        assert!(a.rows > 0 && rows[0] == 4, "K describes a record");
        let row = |i: usize| &rows[6 * i..6 * i + 6];
        let at = rows[1] as usize;
        let len = u32::from_le_bytes(text[at..at + 4].try_into().unwrap()) as usize;
        let name = &*Box::leak(std::str::from_utf8(&text[at + 4..at + 4 + len]).unwrap().to_owned().into_boxed_str());
        let form = [Form::Named, Form::Positional, Form::Unit][a.form as usize];
        let mut told = Vec::new();
        let mut i = rows[3] as usize;
        for _ in 0..rows[4] {
            let mut depth = 0;
            while row(i)[0] == 3 {
                depth += 1;
                i = row(i)[3] as usize;
            }
            assert_eq!(row(i)[0], 0, "a chain ends in Plain");
            i += 1;
            let about: fn() -> About = match depth {
                1 => codec_items1,
                2 => codec_items2,
                d => panic!("no About function for {d} Items"),
            };
            told.push(Told { default: None, unit: "", about });
        }
        (name, form, &*Box::leak(told.into_boxed_slice()))
    });
    About::Record(name, Fields { form, fields, marked: &DESCRIBED })
}

impl ::exact_game_core::data::Data for Links {
    fn encode(&self, w: &mut Writer) {
        let row = [self.parent, self.prev, self.next, self.first, self.last];
        let values = row.map(|e| e.map_or(u64::MAX, |v| v.index as u64 | (v.generation as u64) << 32));
        let some = row.iter().enumerate().fold(0, |m, (i, e)| m | (e.is_some() as u32) << i);
        codec_write(0, &values, some, w);
    }
    fn decode(r: &mut Reader) -> Result<Self, DecodeError> {
        let mut got = [0u64; 5];
        let some = codec_read(0, r, &mut got)?;
        let at = |i: usize| {
            (some >> i & 1 != 0).then_some(Entity { index: got[i] as u32, generation: (got[i] >> 32) as u32 })
        };
        Ok(Links { parent: at(0), prev: at(1), next: at(2), first: at(3), last: at(4) })
    }
    fn shape() -> Shape {
        codec_shape(0)
    }
    fn skip(r: &mut Reader) -> Result<(), DecodeError> {
        codec_read(0, r, &mut [0u64; 5]).map(drop)
    }
    fn about() -> About {
        codec_about(0)
    }
}

impl ::exact_game_core::data::Named for Links {
    const NAME: &'static str = "exact.links";
}

impl ::exact_game_core::data::SavedField for Links {
    const INLINE: bool = true;
}

#[cfg(debug_assertions)]
impl ::exact_game_core::data::Data for WorldMatrix {
    fn encode(&self, w: &mut Writer) {
        let mut values = [0u64; 16];
        for (i, v) in self.0.iter().flatten().enumerate() {
            values[i] = v.to_bits() as u64;
        }
        codec_write(1, &values, 0, w);
    }
    fn decode(r: &mut Reader) -> Result<Self, DecodeError> {
        let mut got = [0u64; 16];
        codec_read(1, r, &mut got)?;
        let mut m = [[0f32; 4]; 4];
        for (i, v) in m.iter_mut().flatten().enumerate() {
            *v = f32::from_bits(got[i] as u32);
        }
        Ok(WorldMatrix(m))
    }
    fn shape() -> Shape {
        codec_shape(1)
    }
    fn skip(r: &mut Reader) -> Result<(), DecodeError> {
        codec_read(1, r, &mut [0u64; 16]).map(drop)
    }
    fn about() -> About {
        codec_about(1)
    }
}

#[cfg(debug_assertions)]
impl ::exact_game_core::data::Named for WorldMatrix {
    const NAME: &'static str = "WorldMatrix";
}

#[cfg(debug_assertions)]
impl ::exact_game_core::data::SavedField for WorldMatrix {
    const INLINE: bool = true;
}

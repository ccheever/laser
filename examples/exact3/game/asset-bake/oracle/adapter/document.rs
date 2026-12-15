use crate::gltf_json::{Json, Result};
use std::borrow::Cow;

fn unpack(t: &[u32], text: &[u8], at: usize) -> Json {
    let string = |i: usize| {
        String::from_utf8(text[t[i] as usize..t[i + 1] as usize].to_vec()).unwrap()
    };
    let children = || {
        let mut pos = at + 6;
        std::iter::from_fn(move || {
            if pos == t[at + 1] as usize { return None; }
            let i = pos;
            pos = t[pos + 1] as usize;
            Some((i, unpack(t, text, i)))
        })
    };
    match t[at] {
        0 => Json::Null,
        1 | 2 => Json::Bool(t[at] == 2),
        3 => Json::Number(f64::from_bits(t[at+4] as u64 | ((t[at+5] as u64) << 32))),
        4 => Json::Text(string(at+4)),
        5 => Json::List(children().map(|(_, v)| v).collect()),
        6 => Json::Object(children().map(|(i, v)| (string(i+2), v)).collect()),
        _ => unreachable!(),
    }
}

pub(crate) fn parse(bytes: &[u8]) -> Result<Json> {
    decode(bytes, true).map(|v| v.0)
}

pub(crate) fn read(bytes: &[u8]) -> Result<(Json, Cow<'_, [u8]>)> {
    decode(bytes, false)
}

fn decode(bytes: &[u8], json: bool) -> Result<(Json, Cow<'_, [u8]>)> {
    let mut tape = vec![0; 1024];
    let mut text = vec![0; bytes.len().min(32<<20)];
    let mut bin = Vec::new();
    let mut info = [0;2];
    loop {
        let code = if json {
            ab_bridge::ab_json(bytes, &mut tape, &mut text)
        } else {
            ab_bridge::ab_document(bytes, &mut tape, &mut text, &mut bin, &mut info)
        }.unwrap();
        match code {
            0 => {
                let start = info[0] as usize;
                let len = info[1] as usize;
                let data = if start == 0 {
                    bin.truncate(len);
                    Cow::Owned(bin)
                } else {
                    Cow::Borrowed(&bytes[start..start+len])
                };
                let value=unpack(&tape,&text,6);
                return Ok((Json::Document(Box::new(value),tape,text), data))
            }
            255 => tape.resize(tape.len()*2, 0),
            254 => bin.resize(info[1] as usize, 0),
            c => return Err(MESSAGES[c as usize]),
        }
    }
}

pub const MESSAGES: &[&str] = &[
    "", "JSON exceeds 32 MiB", "bytes after JSON", "JSON nesting or value count exceeds its bound",
    "malformed JSON", "JSON object exceeds 512 fields", "duplicate JSON field", "truncated JSON",
    "malformed JSON literal", "malformed JSON value", "missing JSON digits", "truncated unicode escape",
    "invalid unicode escape", "unterminated string", "invalid UTF-8", "control byte in JSON string",
    "truncated escape", "missing low surrogate", "invalid low surrogate", "invalid unicode scalar",
    "invalid escape", "invalid JSON number", "non-finite JSON number", "", "", "", "", "",
    "choose the embedded glTF export option", "export one embedded buffer", "expected text",
    "export an embedded base64 buffer", "invalid embedded buffer length", "invalid base64 buffer",
    "invalid base64 padding", "noncanonical base64 padding", "embedded buffer length differs from declaration",
    "expected a bounded unsigned integer", "GLB length outside 20 bytes to 128 MiB",
    "expected binary glTF version 2", "GLB declared length differs from its bytes",
    "truncated chunk header", "chunk length is not aligned", "truncated chunk",
    "duplicate or misplaced chunk", "JSON must be the first chunk", "missing binary chunk",
    "expected an array", "export one embedded binary buffer", "buffer length differs from binary chunk",
    "index past its array", "buffer view names another buffer", "invalid byte stride",
    "buffer view past buffer", "sparse data cannot be interleaved", "misaligned accessor",
    "accessor past its view", "accessor count outside its bound", "unknown accessor component type",
    "attribute is not a scalar or vector", "expected a boolean", "invalid normalized component type",
    "sparse count past accessor", "invalid sparse index component",
    "sparse indices must be ordered within accessor", "expected a vector accessor",
    "accessor index out of range", "non-finite attribute",
    "animation data exceeds the 128 MiB model limit; split the model or remove unused nodes and keys",
    "missing sampler",
];

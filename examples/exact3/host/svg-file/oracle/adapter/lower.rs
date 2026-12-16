use crate::{ffi, values, Document, Error, Natural, SvgOp as Op};
use exact_kernel_style::{NodeType, PropId, PropValue, StyleId, StyleProps, StyleValue};
pub const MAX_ELEMENTS: usize = 50000;
pub const MAX_DEPTH: usize = 256;

fn text(bytes: &[u8], a: u32, b: u32) -> &str {
    std::str::from_utf8(&bytes[a as usize..b as usize]).unwrap()
}
fn message(code: u32, line: u32, tag: &str, key: &str, value: &str) -> String {
    let mut dst = vec![0; tag.len() + key.len() + 400];
    let len = ffi::svg_message(
        code,
        line,
        tag.as_bytes(),
        key.as_bytes(),
        value.as_bytes(),
        &mut dst,
    )
    .unwrap();
    assert!(len <= dst.len() as u64);
    dst.truncate(len as usize);
    String::from_utf8(dst).unwrap()
}
fn warn(doc: &mut Document, code: u32, line: u32, tag: &str, key: &str, value: &str) {
    if ffi::svg_warn(u32::try_from(doc.warnings.len()).unwrap()).unwrap() {
        doc.warnings.push(message(code, line, tag, key, value));
    }
}

#[derive(Default)]
struct Loans {
    sheet: Vec<u8>,
    rules: Vec<u32>,
    decl: Vec<u32>,
    ids: Vec<u32>,
    buckets: Vec<u32>,
    links: Vec<u32>,
    m: [u32; 10],
    info: [u32; 4],
    font_bytes: Vec<u8>,
    font_slots: Vec<u64>,
    font_state: [u32; 2],
    weights: Vec<u32>,
}

impl Loans {
    fn stylesheet(&mut self, doc: &mut Document, line: u32, s: &str) -> Result<(), Error> {
        let start = self.m[2] as usize;
        self.sheet
            .resize((self.m[1] as usize + s.len()).min(u32::MAX as usize), 0);
        loop {
            self.rules
                .resize((self.rules.len() * 2).clamp(64, u32::MAX as usize), 0);
            self.decl
                .resize((self.decl.len() * 2).clamp(64, u32::MAX as usize), 0);
            let rc = ffi::svg_sheet(
                s.as_bytes(),
                &mut self.sheet,
                &mut self.rules,
                &mut self.decl,
                &mut self.m,
            )
            .unwrap();
            match rc {
                1 => continue,
                0 => break,
                _ => return Err(Error::at(line as usize, message(rc, line, "", "", ""))),
            }
        }
        self.rules.truncate(self.m[2] as usize);
        self.decl.truncate(self.m[3] as usize);
        for r in self.rules[start..].chunks_exact(5) {
            if r[0] == 0 {
                warn(doc, 31, line, text(&self.sheet, r[1], r[2]), "", "");
            }
        }
        Ok(())
    }

    fn cascade(
        &mut self,
        s: &[u8],
        data: &[u8],
        rows: &[u32],
        tag: &str,
        line: u32,
    ) -> Result<(Vec<u8>, Vec<u32>), Error> {
        if self.links.len() != self.rules.len() / 5 {
            self.buckets = vec![0; self.m[4] as usize * 8];
            self.links.resize(self.rules.len() / 5, 0);
            assert!(
                ffi::svg_index(&self.sheet, &self.rules, &mut self.buckets, &mut self.links)
                    .unwrap()
            );
        }
        if self.ids.len() != self.decl.len() / 4 {
            self.ids.resize(self.decl.len() / 4, 0);
            let count = ffi::svg_ids(
                &self.sheet,
                &self.decl,
                &mut vec![0; self.decl.len()],
                &mut self.ids,
            )
            .unwrap();
            assert_ne!(count, u32::MAX);
        }
        let mut cap = 64;
        loop {
            let mut buf = vec![0; (cap * 4).min(u32::MAX as usize)];
            let mut pairs = vec![0; cap];
            let rc = ffi::svg_cascade(
                s,
                data,
                rows,
                tag.as_bytes(),
                &self.sheet,
                &self.rules,
                &self.decl,
                &self.ids,
                &self.buckets,
                &self.links,
                &mut vec![0; cap],
                &mut buf,
                &mut pairs,
                &mut vec![0; cap],
                &mut vec![0; cap],
                &mut vec![0; cap],
                &mut vec![0; cap],
                &mut vec![0; cap],
                &mut vec![0; (cap * 4).min(u32::MAX as usize)],
                &mut vec![0; (cap * 4).min(u32::MAX as usize)],
                &mut self.info,
            )
            .unwrap();
            match rc {
                0 => {
                    pairs.truncate(self.info[2] as usize);
                    return Ok((buf, pairs));
                }
                1 => cap = crate::next_capacity(cap)?,
                _ => return Err(Error::at(line as usize, message(rc, line, "", "", ""))),
            }
        }
    }

    fn font(&mut self, doc: &mut Document, s: &str) -> Option<u32> {
        let mut rows = [0; 192];
        let mut buf = vec![0; (s.len() * 3 + 1).min(u32::MAX as usize)];
        let n = ffi::svg_families(s.as_bytes(), &mut buf, &mut rows).unwrap();
        if n == 0 {
            return None;
        }
        let rows = &rows[..n as usize];
        let start = self.font_state[0] as usize;
        self.font_bytes.resize(
            (start + buf.len() + rows.len() * 2).min(u32::MAX as usize),
            0,
        );
        let id = ffi::svg_font_id(
            &buf,
            rows,
            &mut self.font_bytes,
            &mut self.font_slots,
            &mut self.font_state,
        )
        .unwrap();
        assert_ne!(id, u32::MAX);
        if self.font_state[1] as usize > doc.fonts.len() {
            doc.fonts.push(
                rows.chunks_exact(3)
                    .map(|r| (r[0] == 1, text(&buf, r[1], r[2]).to_owned()))
                    .collect(),
            );
        }
        Some(id)
    }

    fn patch(
        &mut self,
        doc: &mut Document,
        id: u32,
        parent: u32,
        tag: &str,
        buf: &[u8],
        pairs: &[u32],
    ) {
        let weight = ffi::svg_inherit(parent, &self.weights).unwrap();
        let mut patch = StyleProps::default();
        let mut state = [0; 5];
        for r in pairs.chunks_exact(4) {
            let name = text(buf, r[0], r[1]);
            let raw = text(buf, r[2], r[3]);
            let mut relative = [0; 8];
            let rel = ffi::svg_relative(name.as_bytes(), raw.as_bytes(), &mut relative).unwrap();
            if rel != 0 {
                doc.ops.push(Op::SetProp {
                    id,
                    prop: PropId::SvgRelativeFontWeight,
                    value: PropValue::Str(text(&relative, 0, u32::try_from(rel).unwrap()).into()),
                });
            }
            let v = values::presentation(name, raw, u16::try_from(weight).unwrap());
            let mut payload = [0; 4];
            let kind =
                ffi::svg_attribute(tag.as_bytes(), name.as_bytes(), v.as_bytes(), &mut payload)
                    .unwrap();
            let [wire, bits, retry, _] = payload;
            match kind {
                0 => (),
                1..=4 => {
                    let value = match kind {
                        1 => PropValue::Str(v.as_ref().into()),
                        2 => PropValue::Bool(bits != 0),
                        3 => PropValue::Int(bits as i64),
                        _ => PropValue::Float(f64::from_bits(bits)),
                    };
                    doc.ops.push(Op::SetProp {
                        id,
                        prop: PropId::from_wire(u16::try_from(wire).unwrap()).unwrap(),
                        value,
                    });
                }
                5..=8 => {
                    let row = StyleId::from_bit(u32::try_from(wire).unwrap()).unwrap();
                    let mut value = match kind {
                        5 => StyleValue::Text(v.clone()),
                        6 => StyleValue::Number(f64::from_bits(bits)),
                        7 => StyleValue::Percent(f64::from_bits(bits)),
                        _ => match self.font(doc, &v) {
                            Some(index) => StyleValue::Number(index.into()),
                            None => {
                                warn(doc, 8, 0, tag, name, &v);
                                continue;
                            }
                        },
                    };
                    let mut numeric = retry != 0;
                    loop {
                        let ok = patch.set_dynamic(row, &value).is_ok();
                        match ffi::svg_patch_reply(kind, numeric, ok, &mut state).unwrap() {
                            1 => break,
                            2 => {
                                numeric = false;
                                value = StyleValue::Number(f64::from_bits(bits));
                            }
                            _ => {
                                let mut dst = vec![0; v.len().max(512)];
                                let len =
                                    ffi::svg_rejected(kind, bits, v.as_bytes(), &mut dst).unwrap();
                                warn(
                                    doc,
                                    11,
                                    0,
                                    tag,
                                    name,
                                    text(&dst, 0, u32::try_from(len).unwrap()),
                                );
                                break;
                            }
                        }
                    }
                }
                _ => warn(doc, kind, 0, tag, name, &v),
            }
        }
        let mut dst = [0; 6];
        let len = ffi::svg_fixed(tag.as_bytes(), &mut state, &mut dst).unwrap();
        for &bit in &state[1..1 + state[0] as usize] {
            let _ = patch.set_dynamic(
                StyleId::from_bit(bit).unwrap(),
                &StyleValue::Text(text(&dst, 0, len).into()),
            );
        }
        if ffi::svg_publish(
            id,
            weight,
            patch.font_weight.into(),
            patch.mask.has(StyleId::FontWeight),
            &state,
            &mut self.weights,
        )
        .unwrap()
        {
            doc.ops.push(Op::SetStyle {
                id,
                patch: Box::new(patch),
            });
        }
        if state[3] != 0 {
            doc.ops.push(Op::SetProp {
                id,
                prop: PropId::from_wire(u16::try_from(state[3]).unwrap()).unwrap(),
                value: PropValue::Str(tag.into()),
            });
        }
    }
}

pub fn parse(s: &[u8]) -> Result<Document, Error> {
    let pages = crate::Pages::new(s, false)?;
    lower_pages(pages)
}
pub(super) fn lower_pages(mut pages: crate::Pages<'_>) -> Result<Document, Error> {
    let s = &pages.tape[..];
    let mut meta = [0; 10];
    let mut data = vec![0; crate::scan_capacity(s.len())?];
    let mut rows = vec![0; 128];
    let mut ops = vec![0; 128];
    loop {
        match ffi::svg_parse(s, &mut data, &mut rows, &mut ops, &mut meta).unwrap() {
            0 => break,
            1 => {
                rows.resize(crate::next_capacity(rows.len())?, 0);
                ops.resize(crate::next_capacity(ops.len())?, 0);
            }
            _ => return Err(Error::at(meta[3] as usize, text(&data, 0, meta[4]))),
        }
    }
    pages.relocate(&data, &rows[..meta[0] as usize]);
    let s = &pages.tape[..];
    let mut doc = Document {
        ops: vec![],
        root: meta[7],
        svg: meta[9],
        natural: Natural::default(),
        warnings: vec![],
        text: meta[8] != 0,
        fonts: vec![],
    };
    let mut loans = Loans::default();
    loans.weights = vec![0; meta[7] as usize + 1];
    loans.font_slots = vec![0; 4 * (meta[7] as usize + 1)];
    assert!(ffi::svg_limits(&mut loans.m, &mut loans.info).unwrap());
    for r in ops[..meta[5] as usize].chunks_exact(12) {
        let id = r[1];
        let code = r[2];
        let event = r[3] as usize;
        let line = rows.get(event + 1).copied().unwrap_or_default();
        match r[0] {
            1 => {
                doc.ops.push(Op::CreateView {
                    id,
                    node_type: NodeType::from_wire(u8::try_from(code).unwrap()).unwrap(),
                });
                if r[3] != u32::MAX {
                    let tag = text(s, r[4], r[5]);
                    let attrs = &rows[event + 6..rows[event + 5] as usize];
                    let (buf, pairs) = loans.cascade(s, &data, attrs, tag, line)?;
                    loans.patch(&mut doc, id, r[6], tag, &buf, &pairs);
                }
            }
            2 => doc.ops.push(Op::SetProp {
                id,
                prop: PropId::Text,
                value: PropValue::Str(pages.value(&data, r[4], r[5]).as_ref().into()),
            }),
            3 => {
                let mut children = vec![];
                let mut child = code;
                while child != u32::MAX {
                    children.push(ops[child as usize + 1]);
                    child = ops[child as usize + 7];
                }
                doc.ops.push(Op::SetChildren { id, children });
            }
            4 => warn(&mut doc, code, line, text(s, r[4], r[5]), "", ""),
            5 => doc.ops.push(Op::AttachRoot { id }),
            6 => loans.stylesheet(&mut doc, line, text(&data, r[4], r[5]))?,
            7 => {
                return Err(Error::at(
                    ffi::svg_refusal_line(code, line).unwrap() as usize,
                    message(
                        code,
                        line,
                        text(s, rows[event + 2], rows[event + 3]),
                        "",
                        "",
                    ),
                ))
            }
            _ => unreachable!(),
        }
    }
    let root = meta[6] as usize;
    let mut natural = [0; 9];
    assert!(ffi::svg_read(
        s,
        &data[..meta[1] as usize],
        &rows[root + 6..rows[root + 5] as usize],
        &mut natural
    )
    .unwrap());
    doc.natural = Natural::unpack(natural);
    Ok(doc)
}

use super::*;
use asset_ffi as k;
use contract_syntax::TemplatePart;
use exact_plan::StackMemberKind;

fn packed<'a>(keys: impl Iterator<Item = &'a String>) -> (String, Vec<u32>) {
    let mut text = String::new();
    let ends = keys
        .map(|v| {
            text.push_str(v);
            u32::try_from(text.len()).expect("asset offset exceeds u32")
        })
        .collect();
    (text, ends)
}
fn stack_key<'a>(
    table: impl Iterator<Item = (&'a String, StacksId, Option<&'a [(u16, bool)]>)>,
    name: &str,
    cache: bool,
) -> (Option<DeclaredFont>, String) {
    let mut keys = String::new();
    let (mut ends, mut plans, mut pairs) = (vec![], vec![], vec![]);
    for (key, id, faces) in table {
        keys.push_str(key);
        ends.push(u32::try_from(keys.len()).unwrap());
        plans.push(id.0);
        plans.push(if let Some(rows) = faces {
            for &(weight, italic) in rows {
                pairs.extend([u32::from(weight), u32::from(italic)]);
            }
            u32::try_from(pairs.len()).unwrap()
        } else {
            u32::MAX
        });
    }
    let mut answer = vec![0; 2 + pairs.len() / 2];
    let mut dst = vec![0; name.len() + 1];
    let v = k::cl_replace_family(
        keys.as_bytes(),
        &ends,
        &plans,
        &pairs,
        name.as_bytes(),
        cache,
        &mut answer,
        &mut dst,
        &mut vec![0; ends.len() * 12 + 2],
    )
    .unwrap();
    assert_ne!(v >> 32, u64::from(u32::MAX - 1));
    dst.truncate((v & u64::from(u32::MAX)) as usize);
    let hit = (v >> 32 != u64::from(u32::MAX)).then(|| DeclaredFont {
        stack: StacksId(answer[0]),
        faces: answer[2..2 + answer[1] as usize]
            .iter()
            .map(|&p| (u16::try_from(p >> 1).unwrap(), p & 1 != 0))
            .collect(),
    });
    (hit, String::from_utf8(dst).unwrap())
}

fn measure(cx: &crate::cx::LowerCx, key: &str) -> Option<(exact_forma::Kind, Vec<String>)> {
    let (names, ends) = packed(cx.measures.iter().map(|row| &row.0));
    let (mut tags, mut limits, mut css, mut pool) = (vec![], vec![], vec![], vec![]);
    for (_, kind, values) in &cx.measures {
        tags.push(*kind as u32);
        for v in values {
            css.push(u32::try_from(pool.len()).unwrap());
            pool.push(v);
        }
        limits.push(u32::try_from(css.len()).unwrap());
    }
    let mut ids = vec![0; css.len()];
    let v = k::cl_assets_measure(
        names.as_bytes(),
        &ends,
        &tags,
        &limits,
        &css,
        key.as_bytes(),
        &mut ids,
    )
    .unwrap();
    assert_ne!(v, u64::MAX);
    if let Some((_, kind, _)) = cx.measures.get((v >> 32) as usize) {
        let selected: Vec<_> = ids[..(v as u32) as usize]
            .iter()
            .map(|&i| pool[i as usize].clone())
            .collect();
        return Some((*kind, crate::scale::expanded(*kind, &selected)));
    }
    crate::scale::values(cx, key).map(|v| (exact_forma::Kind::Length, v))
}

fn font_file(file: &File) -> Vec<(&contract_syntax::FontDecl, Span, String)> {
    use crate::asset_document::{Document, NONE};
    let mut d = Document::default();
    let mut rows = vec![];
    let mut owners = Vec::new();
    for f in &file.fonts {
        let name = d.bytes(&f.name);
        let mut faces = vec![];
        for face in &f.faces {
            let src = d.bytes(&face.source);
            let site = d.span(face.span);
            let w = face
                .weight
                .map_or(NONE, |p| d.row(178, 0, &p.map(u32::from)));
            faces.push(d.row(23, 0, &[w, u32::from(face.italic), src, site]));
        }
        let list = d.list(&faces);
        let site = d.span(f.span);
        owners.resize(site as usize + 1, None);
        owners[site as usize] = Some(f);
        rows.push(d.row(21, 0, &[name, list, site]));
    }
    d.file(3, &rows);
    let mut names = vec![0; d.text.len()];
    let mut ends = vec![0; rows.len()];
    let mut sites = vec![0; rows.len() * 2];
    let n = k::cl_assets_declarations(
        &d.rows, &d.cells, &d.ranges, &d.kinds, &d.edges, &d.text, 3, &mut names, &mut ends,
        &mut sites,
    )
    .unwrap();
    sites[..n as usize * 2]
        .chunks_exact(2)
        .enumerate()
        .map(|(i, r)| {
            let start = ends[..i].last().copied().unwrap_or(0) as usize;
            let name = std::str::from_utf8(&names[start..ends[i] as usize]).unwrap();
            (
                owners[r[0] as usize].unwrap(),
                d.site(r[0], r[1]),
                name.to_owned(),
            )
        })
        .collect()
}
fn failure(
    code: u32,
    name: &str,
    source: &str,
    detail: &str,
    face: &[u32],
    span: Span,
) -> LowerError {
    let ids = [
        "",
        "lower-font-path",
        "lower-font-unreadable",
        "lower-font-duplicate",
        "lower-font-face-duplicate",
        "lower-font-format",
        "lower-font-format",
        "lower-font-path",
        "lower-font-path",
        "lower-font-unreadable",
        "lower-font-unreadable",
    ];
    let mut dst = vec![0; name.len() + source.len() + detail.len() + 256];
    let n = k::cl_assets_font_error(
        code,
        name.as_bytes(),
        source.as_bytes(),
        detail.as_bytes(),
        face[0],
        face[1],
        face[2] != 0,
        &mut dst,
    )
    .unwrap();
    dst.truncate(n as usize);
    LowerError {
        id: ids[code as usize],
        message: String::from_utf8(dst).unwrap(),
        span,
    }
}
fn members(name: &str, span: Span, token: bool) -> Result<Vec<String>, LowerError> {
    let mut dst = vec![0; name.len() + 384];
    let mut ends = vec![0; name.len() + 65];
    let n = k::cl_font_uses(name.as_bytes(), token, &mut dst, &mut ends).unwrap();
    assert_ne!(n, u32::MAX);
    if n >> 31 != 0 {
        let id = match n & 0x7fffffff {
            6 => "lower-font-family-generic",
            7 => "lower-font-family-wide",
            _ => "lower-font-family-list",
        };
        dst.truncate(ends[0] as usize);
        return err(id, String::from_utf8(dst).unwrap(), span);
    }
    let mut at = 0;
    Ok(ends[..n as usize]
        .iter()
        .map(|&end| {
            let result = String::from_utf8(dst[at..end as usize].to_vec()).unwrap();
            at = end as usize;
            result
        })
        .collect())
}
fn template(parts: &[TemplatePart]) -> Option<String> {
    let mut text = String::new();
    let kinds: Vec<_> = parts
        .iter()
        .map(|p| match p {
            TemplatePart::Text(s) => {
                text.push_str(s);
                0
            }
            TemplatePart::Expr(Expr::Str(s, _)) => {
                text.push_str(s);
                1
            }
            _ => 2,
        })
        .collect();
    let mut dst = vec![0; text.len()];
    let n = k::cl_assets_template(text.as_bytes(), &kinds, &mut dst).unwrap();
    (n != u32::MAX).then(|| String::from_utf8(dst).unwrap())
}
fn walk(e: &Expr, leaves: bool) -> Vec<(&Expr, u8)> {
    let mut d = crate::asset_document::Document::default();
    let mut owners = vec![];
    let body = d.expr(e, &mut owners);
    d.function(body);
    let mut selected = vec![0; owners.len() * 2];
    loop {
        let n = k::cl_assets_font_walk(
            &d.rows,
            &d.cells,
            &d.ranges,
            &d.kinds,
            &d.edges,
            &d.text,
            leaves,
            &mut selected,
        )
        .unwrap();
        if n == u32::MAX - 2 {
            selected.resize(selected.len() * 2, 0);
            continue;
        }
        return selected[..n as usize * 2]
            .chunks_exact(2)
            .map(|r| (owners[r[0] as usize].unwrap(), u8::try_from(r[1]).unwrap()))
            .collect();
    }
}
fn projection(e: &Expr) -> Vec<u8> {
    walk(e, false).into_iter().map(|(_, op)| op).collect()
}
// Apply K's prefix instructions to disjoint Rust borrows. Only the
// selected strings and foldable templates may be published as targets.
fn targets_mut<'e>(e: &'e mut Expr, program: &[u8]) -> Vec<&'e mut Expr> {
    let mut stack = vec![e];
    let mut result = vec![];
    for &op in program {
        let x = stack.pop().expect("missing requested family arm");
        match (op, x) {
            (1, Expr::Ternary(_, a, b, _)) => stack.extend([&mut **b, &mut **a]),
            (2, Expr::Match { some, none, .. }) => stack.extend([&mut **none, &mut **some]),
            (3, Expr::Let { body, .. }) => stack.push(body),
            (0, x @ Expr::Str(..)) | (4, x @ Expr::Template(..)) => result.push(x),
            (5, _) => {}
            _ => unreachable!("family program mismatched the loan"),
        }
    }
    assert!(stack.is_empty());
    result
}
fn fold(x: &mut Expr) {
    if let Expr::Template(parts, span) = x {
        if let Some(s) = template(parts) {
            *x = Expr::Str(s, *span)
        }
    }
}

impl Lowerer<'_> {
    // Convert only the transaction returned by Plan. The Rust owner
    // assigns global IDs when applying these rows to the enclosing job.
    fn publish_font(&mut self, name: &str, data: &str, rows: &[u32], count: u32) -> DeclaredFont {
        let mut pool = vec![0; name.len() + data.len()];
        let mut result = vec![0; 4 + 8 * (rows.len() / 9)];
        let n = k::cl_assets_plan_family(
            name.as_bytes(),
            data.as_bytes(),
            rows,
            &mut pool,
            &mut result,
        )
        .unwrap();
        assert_ne!(n, u32::MAX);
        assert_eq!(n, count);
        let get = |r: &[u32]| std::str::from_utf8(&pool[r[0] as usize..r[1] as usize]).unwrap();
        let mut faces = Vec::with_capacity(n as usize);
        let mut declared = Vec::with_capacity(n as usize);
        for r in result[4..4 + n as usize * 8].chunks_exact(8) {
            faces.push(exact_plan::builder::Face {
                source: get(r),
                weight: [u16::try_from(r[2]).unwrap(), u16::try_from(r[3]).unwrap()],
                stretch: [u16::try_from(r[4]).unwrap(), u16::try_from(r[5]).unwrap()],
                italic: r[6] != 0,
            });
            declared.push((u16::try_from(r[7] >> 1).unwrap(), r[7] & 1 != 0));
        }
        let local = [self.b.font_family(get(&result), &faces)];
        let kind = StackMemberKind::from_wire(u8::try_from(result[2]).unwrap()).unwrap();
        let stack = self
            .b
            .font_stack(&[(kind, Some(local[result[3] as usize]))]);
        DeclaredFont {
            stack,
            faces: declared,
        }
    }

    fn publish_fallback(&mut self, ids: &[u32]) -> StacksId {
        let mut members = vec![];
        let mut ends = vec![];
        let plan = self.b.plan();
        for &id in ids {
            for index in plan.stack(StacksId(id)).members.iter() {
                let m = plan.stack_member(index);
                members.push(
                    u64::from(m.kind as u8) | (u64::from(m.family.map_or(u32::MAX, |f| f.0)) << 32),
                );
            }
            ends.push(u32::try_from(members.len()).unwrap());
        }
        let mut selected = vec![0; ids.len()];
        let n = k::cl_assets_plan_stack(&ends, &members, &mut selected).unwrap();
        let list: Vec<_> = selected[..n as usize]
            .iter()
            .map(|&v| {
                let kind = StackMemberKind::from_wire(v as u8).unwrap();
                let family = (v >> 32) as u32;
                (
                    kind,
                    (family != u32::MAX).then_some(exact_plan::FamiliesId(family)),
                )
            })
            .collect();
        self.b.font_stack(&list)
    }

    pub(super) fn declare_fonts(
        &mut self,
        file: &File,
        asset_root: Option<&Path>,
    ) -> Result<(), LowerError> {
        for i in 0.. {
            let mut buf = vec![0; 32];
            let n = k::cl_assets_generic(i, &mut buf).unwrap();
            if n == 0 {
                break;
            }
            buf.truncate(n as usize);
            self.font_stacks
                .insert(String::from_utf8(buf).unwrap(), StacksId(i));
        }
        let fonts = font_file(file);
        match k::cl_assets_root(
            u32::try_from(fonts.len()).expect("asset offset exceeds u32"),
            asset_root.is_some(),
        )
        .unwrap()
        {
            0 => return Ok(()),
            1 => return Err(failure(1, "", "", "", &[0; 3], fonts[0].1)),
            _ => {}
        }
        let path = asset_root.unwrap();
        let root = path.canonicalize().map_err(|e| {
            failure(
                2,
                "",
                &path.to_string_lossy(),
                &e.to_string(),
                &[0; 3],
                fonts[0].1,
            )
        })?;
        for (f, span, family_name) in fonts {
            if self.entry(&family_name, false).0.is_some() {
                return Err(failure(3, &family_name, "", "", &[0; 3], span));
            }
            let mut authored = vec![];
            let mut rows = vec![];
            let mut text = String::new();
            for (j, face) in f.faces.iter().enumerate() {
                let [lo, hi] = face
                    .weight
                    .map(|p| p.map(u32::from))
                    .unwrap_or([u32::MAX; 2]);
                let props = [lo, hi, u32::from(face.italic)];
                authored.extend(props);
                let source = &face.source;
                let fail =
                    |code, msg: &str| failure(code, &family_name, source, msg, &props, face.span);
                let start = u32::try_from(text.len()).expect("asset offset exceeds u32");
                text.push_str(source);
                let mut row = [
                    start,
                    u32::try_from(text.len()).expect("asset offset exceeds u32"),
                    props[2],
                    lo,
                    hi,
                    0,
                    0,
                    0,
                    0,
                ];
                let full = root.join(source);
                let mut real = std::path::PathBuf::new();
                let mut bytes: Vec<u8> = vec![];
                let mut phase = 0;
                let mut result: std::io::Result<()> = Ok(());
                loop {
                    let data = if (phase == 13 || phase == 15) && result.is_ok() {
                        let range =
                            k::cl_assets_sfnt_range(bytes.len() as u64, phase == 15, &row).unwrap();
                        let start = (range >> 32) as usize;
                        &bytes[start..start + (range as u32) as usize]
                    } else {
                        &[][..]
                    };
                    phase = k::cl_assets_font_step(
                        phase,
                        result.is_ok(),
                        root.as_os_str().as_encoded_bytes(),
                        real.as_os_str().as_encoded_bytes(),
                        source.as_bytes(),
                        &authored,
                        u32::try_from(j).expect("asset offset exceeds u32"),
                        data,
                        bytes.len() as u64,
                        &mut row,
                    )
                    .unwrap();
                    result = match phase {
                        0 => break,
                        11 => full.canonicalize().map(|p| real = p),
                        12 => std::fs::File::open(&real).map(drop),
                        13 => crate::icons::ordinary(&real).map(|b| bytes = b),
                        15 => Ok(()),
                        14 => {
                            let m = real.metadata().ok();
                            self.font_files.push((
                                full.clone(),
                                real.clone(),
                                m.as_ref().map_or(u64::MAX, |m| m.len()),
                                m.and_then(|m| m.modified().ok()),
                            ));
                            Ok(())
                        }
                        code => {
                            return Err(fail(
                                code,
                                &result.err().map(|e| e.to_string()).unwrap_or_default(),
                            ));
                        }
                    };
                }
                rows.extend(row);
            }
            let count = k::cl_declare_fonts(text.as_bytes(), &mut rows).unwrap();
            let font = self.publish_font(&family_name, &text, &rows, count);
            self.font_stacks.insert(family_name.clone(), font.stack);
            self.declared_fonts.insert(family_name, font);
        }
        Ok(())
    }
    pub(super) fn literal_arms(e: &Expr) -> bool {
        k::cl_literal_arms(&projection(e), false).unwrap()
    }
    pub(super) fn literal_family_arms(e: &Expr) -> bool {
        k::cl_literal_family_arms(&projection(e)).unwrap()
    }
    pub(super) fn font_use(&self, attrs: &[Attr]) -> Result<Vec<FontUse>, LowerError> {
        font_use(&self.cx, &self.declared_fonts, attrs)
    }
    pub(super) fn family_stacks(&mut self, e: &Expr) -> Result<Expr, LowerError> {
        let mut value = e.clone();
        let mut candidates = vec![];
        let mut spans = vec![];
        let program = projection(e);
        for x in targets_mut(&mut value, &program) {
            fold(x);
            if let Expr::Str(name, span) = x {
                for member in members(name, *span, false)? {
                    candidates.push(member);
                    spans.push(*span);
                }
            }
        }
        let (names, ends) = packed(candidates.iter());
        let (declared, labels) = packed(self.declared_fonts.keys());
        let index = k::cl_assets_bundled_arm(names.as_bytes(), &ends, declared.as_bytes(), &labels)
            .unwrap();
        let bundled = spans.get(index as usize).copied();
        let mut dst = vec![0; 256];
        match k::cl_family_stacks(&program, bundled.is_some(), &mut dst).unwrap() {
            0 => {}
            1 => self.replace_family(&mut value)?,
            n => {
                dst.truncate(n as usize);
                return err(
                    "lower-font-runtime-bundled",
                    String::from_utf8(dst).unwrap(),
                    bundled.unwrap(),
                );
            }
        }
        Ok(value)
    }
    fn entry(&self, name: &str, cache: bool) -> (Option<StacksId>, String) {
        let (hit, key) = stack_key(
            self.font_stacks.iter().map(|(key, &id)| (key, id, None)),
            name,
            cache,
        );
        (hit.map(|f| f.stack), key)
    }
    pub(super) fn replace_family(&mut self, e: &mut Expr) -> Result<(), LowerError> {
        // Rust's replace_arms is unreachable for a dynamic arm. Ask K
        // before mutating the expression, including folded templates.
        let program = projection(e);
        assert!(
            k::cl_literal_arms(&program, false).unwrap(),
            "family_arms admitted only these"
        );
        for x in targets_mut(e, &program) {
            let Expr::Str(name, span) = x else { continue };
            let (cached, key) = self.entry(name, true);
            let mut ids = vec![];
            let names = if cached.is_none() {
                members(name, *span, false)?
            } else {
                vec![]
            };
            let stack = loop {
                let cmd = k::cl_assets_stack_step(
                    cached.map_or(u32::MAX, |id| id.0),
                    u32::try_from(names.len()).expect("asset offset exceeds u32"),
                    &ids,
                )
                .unwrap();
                let arg = u32::try_from(cmd & u64::from(u32::MAX)).unwrap();
                match cmd >> 32 {
                    0 => break None,
                    1 => break Some(StacksId(arg)),
                    2 => {
                        let member = &names[arg as usize];
                        let (single, display) = self.entry(member, false);
                        let id = single.unwrap_or_else(|| {
                            let id = self.publish_font(&display, "", &[], 0).stack;
                            self.font_stacks.insert(member.clone(), id);
                            id
                        });
                        ids.push(id.0);
                    }
                    3 | 4 => {
                        let id = if cmd >> 32 == 3 {
                            StacksId(arg)
                        } else {
                            self.publish_fallback(&ids)
                        };
                        self.font_stacks.insert(key, id);
                        break Some(id);
                    }
                    _ => unreachable!(),
                }
            };
            let Some(stack) = stack else { continue };
            *x = Expr::Number(stack.0 as f64, *span)
        }
        Ok(())
    }
}
pub(crate) fn font_use(
    cx: &crate::cx::LowerCx,
    declared: &BTreeMap<String, DeclaredFont>,
    attrs: &[Attr],
) -> Result<Vec<FontUse>, LowerError> {
    font_uses(
        attrs,
        |key| measure(cx, key),
        |key| {
            stack_key(
                declared
                    .iter()
                    .map(|(name, d)| (name, d.stack, Some(d.faces.as_slice()))),
                key,
                false,
            )
            .0
        },
    )
}
pub(super) fn font_uses<F>(
    attrs: &[Attr],
    tokens: impl Fn(&str) -> Option<(exact_forma::Kind, Vec<String>)>,
    declared: impl Fn(&str) -> Option<F>,
) -> Result<Vec<FontUse<F>>, LowerError> {
    let mut d = crate::asset_document::Document::default();
    d.attributes(attrs, None);
    let mut text = vec![0; d.text.len()];
    let mut fields = vec![0; attrs.len() * 3];
    let mut sites = vec![0; attrs.len() * 2];
    let n = k::cl_assets_syntax_attrs(
        &d.rows,
        &d.cells,
        &d.ranges,
        &d.kinds,
        &d.edges,
        &d.text,
        7,
        &mut text,
        &mut fields,
        &mut sites,
    )
    .unwrap();
    let ends: Vec<_> = fields[..n as usize * 3]
        .chunks_exact(3)
        .map(|row| row[0])
        .collect();
    text.truncate(ends.last().copied().unwrap_or(0) as usize);
    let attr = |key: &str| {
        attrs.get(k::cl_assets_find(&text, &ends, key.as_bytes(), false).unwrap() as usize)
    };
    let Some(f) = attr("font-family") else {
        return Ok(vec![]);
    };
    let style = attr("font-style");
    let value = style.and_then(|a| {
        if let Expr::Str(s, _) = &a.value {
            Some(s)
        } else {
            None
        }
    });
    let italic = match k::cl_font_use(
        style.is_some(),
        value.is_some(),
        value.map_or(&[], |s| s.as_bytes()),
    )
    .unwrap()
    {
        2 => None,
        v => Some(v == 1),
    };
    let leaves = walk(&f.value, true);
    let mut names = vec![];
    for (leaf, _) in leaves {
        let mut expr = leaf.clone();
        fold(&mut expr);
        if let Expr::Str(name, span) = &expr {
            let reply = tokens(name);
            let tuples = reply.as_ref().map_or(&[][..], |(_, rows)| rows.as_slice());
            let ids: Vec<_> = (1..=u32::try_from(tuples.len()).unwrap()).collect();
            let mut selected = vec![0; tuples.len().max(1)];
            let n = k::cl_assets_family_values(reply.is_some(), &ids, &mut selected).unwrap();
            for &id in &selected[..n as usize] {
                let text = if id == 0 {
                    name
                } else {
                    &tuples[id as usize - 1]
                };
                names.extend(members(text, *span, id != 0)?)
            }
        }
    }
    Ok(names
        .iter()
        .filter_map(|name| {
            Some(FontUse {
                font: declared(name)?,
                italic,
            })
        })
        .collect())
}

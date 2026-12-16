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
fn lookup<'a, T>(table: &'a BTreeMap<String, T>, name: &str) -> Option<&'a T> {
    let (text, ends) = packed(table.keys());
    let i = k::cl_assets_find(text.as_bytes(), &ends, name.as_bytes(), true).unwrap();
    table.values().nth(i as usize)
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
fn projection(e: &Expr) -> Vec<u8> {
    let mut v = vec![];
    let mut stack = vec![e];
    while let Some(x) = stack.pop() {
        v.push(match x {
            Expr::Str(..) => 0,
            Expr::Ternary(_, a, b, _) => {
                stack.extend([&**b, &**a]);
                1
            }
            Expr::Match { some, none, .. } => {
                stack.extend([&**none, &**some]);
                2
            }
            Expr::Let { body, .. } => {
                stack.push(body);
                3
            }
            Expr::Template(parts, _) if template(parts).is_some() => 4,
            _ => 5,
        });
    }
    v
}
fn arms(e: &mut Expr) -> Vec<&mut Expr> {
    let mut stack = vec![e];
    let mut result = vec![];
    while let Some(x) = stack.pop() {
        match x {
            Expr::Ternary(_, a, b, _) => stack.extend([&mut **b, &mut **a]),
            Expr::Match { some, none, .. } => stack.extend([&mut **none, &mut **some]),
            Expr::Let { body, .. } => stack.push(body),
            _ => result.push(x),
        }
    }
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
        match k::cl_assets_root(
            u32::try_from(file.fonts.len()).expect("asset offset exceeds u32"),
            asset_root.is_some(),
        )
        .unwrap()
        {
            0 => return Ok(()),
            1 => return Err(failure(1, "", "", "", &[0; 3], file.fonts[0].span)),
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
                file.fonts[0].span,
            )
        })?;
        for f in &file.fonts {
            if lookup(&self.font_stacks, &f.name).is_some() {
                return Err(failure(3, &f.name, "", "", &[0; 3], f.span));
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
                let fail = |code, msg: &str| failure(code, &f.name, source, msg, &props, face.span);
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
                    let data = if phase == 15 {
                        let start = row[5] as usize;
                        &bytes[start..start + row[6] as usize]
                    } else {
                        &bytes[..bytes.len().min(u32::MAX as usize)]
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
                        13 => std::fs::read(&real).map(|b| bytes = b),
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
            let faces: Vec<_> = rows
                .chunks_exact(9)
                .filter(|r| r[8] != 0)
                .map(|r| exact_plan::builder::Face {
                    source: &text[r[0] as usize..r[1] as usize],
                    weight: [u16::try_from(r[3]).unwrap(), u16::try_from(r[4]).unwrap()],
                    stretch: [u16::try_from(r[5]).unwrap(), u16::try_from(r[6]).unwrap()],
                    italic: r[2] != 0,
                })
                .collect();
            assert_eq!(faces.len(), count as usize);
            let family = self.b.font_family(&f.name, &faces);
            let stack = self
                .b
                .font_stack(&[(StackMemberKind::Family, Some(family))]);
            self.font_stacks.insert(f.name.clone(), stack);
            self.declared_fonts.insert(
                f.name.clone(),
                DeclaredFont {
                    stack,
                    faces: faces.iter().map(|f| (f.weight[1], f.italic)).collect(),
                },
            );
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
        for x in arms(&mut value) {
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
        match k::cl_family_stacks(&projection(e), bundled.is_some(), &mut dst).unwrap() {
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
        let (text, ends) = packed(self.font_stacks.keys());
        let mut dst = vec![0; name.len() + 1];
        let v =
            k::cl_replace_family(text.as_bytes(), &ends, name.as_bytes(), cache, &mut dst).unwrap();
        dst.truncate(u32::try_from(v & u64::from(u32::MAX)).unwrap() as usize);
        (
            self.font_stacks.values().nth((v >> 32) as usize).copied(),
            String::from_utf8(dst).unwrap(),
        )
    }
    pub(super) fn replace_family(&mut self, e: &mut Expr) -> Result<(), LowerError> {
        // Rust's replace_arms is unreachable for a dynamic arm. Ask K
        // before mutating the expression, including folded templates.
        assert!(
            k::cl_literal_arms(&projection(e), false).unwrap(),
            "family_arms admitted only these"
        );
        for x in arms(e) {
            let Expr::Str(name, span) = x else { continue };
            let (cached, key) = self.entry(name, true);
            let mut ids = vec![];
            let mut list = vec![];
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
                            let family = self.b.font_family(&display, &[]);
                            let id = self
                                .b
                                .font_stack(&[(StackMemberKind::Family, Some(family))]);
                            self.font_stacks.insert(member.clone(), id);
                            id
                        });
                        ids.push(id.0);
                        let plan = self.b.plan();
                        let m = plan.stack_member(plan.stack(id).members.iter().next().unwrap());
                        list.push((m.kind, m.family));
                    }
                    3 | 4 => {
                        let id = if cmd >> 32 == 3 {
                            StacksId(arg)
                        } else {
                            self.b.font_stack(&list)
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
        |key| crate::theme::measure_values(cx, key),
        |key| lookup(declared, key).cloned(),
    )
}
pub(super) fn font_uses<F>(
    attrs: &[Attr],
    tokens: impl Fn(&str) -> Option<(exact_forma::Kind, Vec<String>)>,
    declared: impl Fn(&str) -> Option<F>,
) -> Result<Vec<FontUse<F>>, LowerError> {
    let (text, ends) = packed(attrs.iter().map(|a| &a.name));
    let attr = |key: &str| {
        attrs
            .get(k::cl_assets_find(text.as_bytes(), &ends, key.as_bytes(), false).unwrap() as usize)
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
    let mut leaves = vec![];
    crate::theme::leaves(&f.value, &mut vec![], &mut leaves);
    let mut names = vec![];
    for leaf in leaves {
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

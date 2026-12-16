// The host retains the byte projections. K compares the pieces, selects
// handles, resolves styles, filters positions and owns each offset map.
const PAGE: usize = if cfg!(ta_small_pages) { 64 } else { 1 << 22 };

fn pages(mut s: &str) -> impl Iterator<Item = &str> {
    std::iter::from_fn(move || {
        if s.is_empty() {
            return None;
        }
        let end = s.floor_char_boundary(PAGE.min(s.len()));
        let (part, tail) = s.split_at(end);
        s = tail;
        Some(part)
    })
}

struct MapPage {
    owner: RefCell<Session>,
    byte: u64,
    unit: u64,
}

impl Utf16Map {
    fn fill_pages(&mut self, text: &str) {
        self.1.clear();
        let (mut byte, mut unit) = (0, 0);
        for part in pages(text) {
            let mut owner = new_session();
            assert!(owner.get_mut().fill(0, part.as_bytes()).unwrap());
            self.1.push(MapPage { byte, unit, owner });
            byte += part.len() as u64;
            unit += self
                .1
                .last()
                .unwrap()
                .owner
                .borrow_mut()
                .offset(0, 0, 0)
                .unwrap() as u64;
        }
    }
    fn page_offset(&self, kind: u32, i: usize) -> usize {
        let mut out = [0u64];
        for (n, p) in self.1.iter().enumerate() {
            if p.owner
                .borrow_mut()
                .page_at(
                    0,
                    if kind == 0 { 1 } else { kind },
                    if kind == 0 { u64::MAX } else { i as u64 },
                    p.byte,
                    p.unit,
                    n + 1 == self.1.len(),
                    &mut out,
                )
                .unwrap()
            {
                return out[0] as usize;
            }
        }
        unreachable!()
    }
}

#[derive(Default)]
struct Fields {
    dictionary: Option<RefCell<Session>>,
    values: Vec<String>,
    stems: Vec<Option<(String, bool)>>,
}
impl Fields {
    fn token<'a>(&mut self, text: &'a str) -> std::borrow::Cow<'a, str> {
        if text.len() <= PAGE && !text.starts_with('\0') {
            return text.into();
        }
        let s = self.dictionary.get_or_insert_with(new_session).get_mut();
        let mut hash = 2166136261;
        for page in pages(text) {
            hash = s.page_hash(0, hash, page.as_bytes()).unwrap();
        }
        let mut next = 0;
        loop {
            let id = s.page_candidate(0, hash, next).unwrap();
            if id as usize == self.values.len() {
                self.values.push(text.into());
            } else {
                let known = &self.values[id as usize];
                if known.len() != text.len()
                    || !pages(known)
                        .zip(pages(text))
                        .all(|(a, b)| s.page_equal(0, a.as_bytes(), b.as_bytes()).unwrap())
                {
                    next = id + 1;
                    continue;
                }
            }
            return format!("\0{id}").into();
        }
    }
    fn project(&self, words: &[u32]) -> String {
        let key = string(words);
        match key.strip_prefix('\0') {
            Some(id) => self.values[id.parse::<usize>().unwrap()].clone(),
            None => key,
        }
    }
}
impl AndroidFonts {
    fn prepare(&mut self, base: u32, weight: u32) {
        if self.fields.stems.is_empty() {
            return;
        }
        let id = self.session.borrow_mut().page_stack(0, base).unwrap();
        let Some(Some((stem, plain))) = self.fields.stems.get(id as usize) else {
            return;
        };
        let mut s = self.session.borrow_mut();
        let mut words = vec![0; s.page_style(0, base, weight, *plain).unwrap() as usize];
        assert!(s.read(0, &mut words).unwrap());
        let style = string(&words);
        let (before, after) = style.split_once('\0').unwrap();
        let key = format!("{before}{stem}{after}");
        let token = self.fields.token(&key);
        assert!(s.page_bind(0, id, token.as_bytes()).unwrap());
    }
    fn register_pages(&mut self, stack: u16, members: Vec<String>) {
        let mut stem = String::new();
        let mut plain = false;
        for (i, member) in members.iter().enumerate() {
            let prefix = &member.as_bytes()[..member.len().min(PAGE)];
            let plan = self
                .session
                .borrow_mut()
                .page_member(0, prefix, i == 0, members.len() == 1)
                .unwrap();
            plain = plan >> 16 != 0;
            let separator = (plan >> 8) as u8;
            if separator != 0 {
                stem.push(separator as char)
            }
            stem.push_str(&member[(plan & 255) as usize..]);
        }
        let slot = stack as usize;
        if slot >= self.fields.stems.len() {
            self.fields.stems.resize_with(slot + 1, || None)
        }
        self.fields.stems[slot] = Some((stem, plain));
        self.step(&[3, stack.into()], "", &[]);
    }
    fn marks(&self, text: &str, positions: &[usize]) -> Vec<usize> {
        let mut base = 0;
        let mut result = vec![];
        let v: Vec<_> = positions.iter().map(|&i| i as u64).collect();
        let mut out = vec![0; v.len()];
        for part in pages(text) {
            let n = self
                .session
                .borrow_mut()
                .page_marks(
                    0,
                    part.as_bytes(),
                    &v,
                    base as u64,
                    base + part.len() == text.len(),
                    &mut out,
                )
                .unwrap();
            result.extend(out[..n as usize].iter().map(|&x| x as usize));
            base += part.len();
        }
        result
    }
}

struct PagedRun {
    request: u32,
    glyphs: Vec<HostGlyph>,
    ids: Vec<u32>,
    positions: Vec<u64>,
}
impl<B: AndroidShaperBridge> AndroidShaper<B> {
    fn paged_host(
        &mut self,
        context: &str,
        target: Range<usize>,
        font: FontId,
        size: f32,
        weight: u16,
        lang: Lang,
        rtl: bool,
        fallback: bool,
    ) -> PagedRun {
        self.bind();
        self.fonts.prepare(font.0, weight.into());
        let mut counts = [0u64; 2];
        let request = {
            let mut s = self.fonts.session.borrow_mut();
            let mut base = 0;
            for part in pages(context) {
                assert!(
                    s.page_count(
                        0,
                        part.as_bytes(),
                        target.start as u64,
                        target.end as u64,
                        base,
                        &mut counts
                    )
                    .unwrap()
                );
                base += part.len() as u64;
            }
            let mut r = vec![
                0;
                s.page_request(0, font.0, weight.into(), lang.0, fallback)
                    .unwrap() as usize
            ];
            assert!(s.read(0, &mut r).unwrap());
            r
        };
        self.fonts.sync();
        let end = 3 + request[2] as usize;
        let glyphs = self
            .bridge
            .shape_run(&HostShapeRequest {
                context,
                target_utf16_start: counts[0] as usize,
                target_utf16_len: counts[1] as usize,
                face_key: &self.fonts.fields.project(&request[3..end]),
                lang_tag: &self.fonts.fields.project(&request[end..]),
                size,
                weight: request[1] as u16,
                rtl,
            })
            .glyphs;
        let mut ids = Vec::with_capacity(glyphs.len());
        let indices: Vec<_> = glyphs.iter().map(|g| g.utf16_index).collect();
        let mut positions = vec![0; indices.len()];
        let mut cursor = [0; 8];
        cursor[3] = u32::MAX as u64;
        let mut s = self.fonts.session.borrow_mut();
        for part in pages(context) {
            let last = cursor[0] + part.len() as u64 == context.len() as u64;
            assert!(
                s.page_offsets(
                    0,
                    part.as_bytes(),
                    fallback,
                    last,
                    &indices,
                    &mut cursor,
                    &mut positions
                )
                .unwrap()
            );
        }
        for (i, g) in glyphs.iter().enumerate() {
            let key = self.fonts.fields.token(&g.face_key);
            ids.push(
                s.page_glyph(
                    0,
                    fallback,
                    i as u32,
                    if fallback { request[0] } else { font.0 },
                    request[1],
                    key.as_bytes(),
                )
                .unwrap(),
            );
        }
        drop(s);
        self.fonts.sync();
        PagedRun {
            request: request[0],
            glyphs,
            ids,
            positions,
        }
    }
    fn shape_parts(&mut self, q: &ShapeRequest<'_>, mut v: Vec<u32>) -> Vec<u32> {
        let at = [q.context.start, q.context.end, q.target.start, q.target.end];
        let edges = at.map(|i| q.paragraph.as_bytes().get(i).copied().unwrap_or(0));
        let mut span = at.map(|i| i as u64).to_vec();
        span.push(q.paragraph.len() as u64);
        if !self
            .fonts
            .session
            .borrow_mut()
            .page_valid(0, v[2], &span, &edges)
            .unwrap()
        {
            return vec![0, v[1], v[2]];
        }
        let context = &q.paragraph[q.context.clone()];
        let target = q.target.start - q.context.start..q.target.end - q.context.start;
        if context.len() <= PAGE {
            v[6..].copy_from_slice(&[
                0,
                context.len() as u32,
                target.start as u32,
                target.end as u32,
            ]);
            let mut run = self.run(v, context);
            assert!(
                self.fonts
                    .session
                    .borrow_mut()
                    .page_origin(0, q.context.start as u32, &mut run)
                    .unwrap()
            );
            return run;
        }
        let rtl = q.level.0 & 1 != 0;
        let run = self.paged_host(
            context,
            target,
            q.font,
            q.font.size(),
            400,
            q.lang,
            rtl,
            false,
        );
        let mut clusters: Vec<_> = run
            .positions
            .iter()
            .map(|&p| (p + q.context.start as u64) as u32)
            .collect();
        k::ta_monotone(&mut clusters, rtl).unwrap();
        let mut r = vec![0, run.ids.first().copied().unwrap_or(v[1]), v[2]];
        for (g, c) in run.glyphs.into_iter().zip(clusters) {
            r.extend([
                g.id,
                g.advance.to_bits(),
                g.x_offset.to_bits(),
                g.y_offset.to_bits(),
                c,
            ]);
        }
        r
    }
    fn fallback_parts(
        &mut self,
        text: &str,
        style: &FontStyle,
        lang: Lang,
    ) -> Vec<(Range<usize>, FontId)> {
        let run = self.paged_host(
            text,
            0..text.len(),
            style.font,
            style.size,
            style.weight,
            lang,
            false,
            true,
        );
        let mut out = vec![0u64; 3 * (1 + run.ids.len())];
        let n = self
            .fonts
            .session
            .borrow_mut()
            .page_ranges(
                0,
                text.len() as u64,
                run.request,
                &run.positions,
                &run.ids,
                &mut out,
            )
            .unwrap();
        out[..n as usize]
            .chunks_exact(3)
            .map(|s| {
                (
                    s[0] as usize..s[1] as usize,
                    FontId(s[2] as u32).at_size(style.size),
                )
            })
            .collect()
    }
}

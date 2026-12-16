use crate::webcss_k as k;
use crate::{census::Census, plan::Plan, viewport_pointer};
use crate::{file_map, plan_view};
use exact_kernel_style::StyleId;
use exact_plan::NodesId;
use std::collections::{BTreeMap, BTreeSet};

// A scoped run records the first K return on each named test thread.
// Worker-thread calls alone cannot establish per-case coverage.
pub(crate) fn observed() {
    thread_local! {static SEEN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };}
    if SEEN.with(|seen| seen.replace(true)) {
        return;
    }
    if let (Some(path), Some(name)) = (
        std::env::var_os("WEB_CSS_OBSERVED"),
        std::thread::current().name(),
    ) {
        use std::io::Write;
        let mut log = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .unwrap();
        log.write_all(format!("{name}\n").as_bytes()).unwrap();
    }
}

fn index(x: usize) -> u32 {
    u32::try_from(x).unwrap()
}

const LIMIT: usize = u32::MAX as usize;

fn buffer(size: usize) -> Vec<u8> {
    vec![0; size.clamp(16, LIMIT)]
}

fn grown(size: usize) -> usize {
    let next = size.saturating_mul(2).min(LIMIT);
    assert!(next > size, "CSS result exceeds one ABI slice");
    next
}

pub(crate) fn grow(bytes: &mut Vec<u8>) {
    bytes.resize(grown(bytes.len()), 0)
}

pub(crate) fn output(room: usize, mut f: impl FnMut(&mut [u8]) -> i64) -> String {
    let mut bytes = buffer(room);
    loop {
        let n = f(&mut bytes);
        observed();
        if n != -1 {
            let count = usize::try_from(n).unwrap();
            assert!(count <= bytes.len());
            bytes.truncate(count);
            return String::from_utf8(bytes).unwrap();
        }
        grow(&mut bytes);
    }
}
pub(crate) fn fmt_css_num(n: impl Into<f64>) -> String {
    let bits = n.into().to_bits();
    output(32, |dst| k::web_css_number(bits, dst).unwrap())
}
fn flatten(parts: &[String]) -> (Vec<u8>, Vec<u32>) {
    let mut data = Vec::new();
    let ends = parts
        .iter()
        .map(|s| {
            data.extend_from_slice(s.as_bytes());
            index(data.len())
        })
        .collect();
    (data, ends)
}
pub(crate) fn fold_js_style_parts(parts: Vec<String>) -> Vec<String> {
    let (text, ends) = flatten(&parts);
    let mut offsets = vec![0; ends.len()];
    let mut bytes = buffer(text.len().saturating_add(16));
    loop {
        let n = k::web_css_fold(&text, &ends, &mut offsets, &mut bytes).unwrap();
        observed();
        if n == -1 {
            grow(&mut bytes);
            continue;
        }
        let mut start = 0;
        return offsets[..usize::try_from(n).unwrap()]
            .iter()
            .map(|&end| {
                let s = String::from_utf8(bytes[start..end as usize].to_vec()).unwrap();
                start = end as usize;
                s
            })
            .collect();
    }
}
fn mask(excluded: &BTreeSet<StyleId>) -> u32 {
    use StyleId::*;
    [
        PaddingTop,
        PaddingRight,
        PaddingBottom,
        PaddingLeft,
        MarginTop,
        MarginRight,
        MarginBottom,
        MarginLeft,
        BorderRadiusTopLeft,
        BorderRadiusTopRight,
        BorderRadiusBottomRight,
        BorderRadiusBottomLeft,
        RowGap,
        ColumnGap,
    ]
    .into_iter()
    .enumerate()
    .fold(0, |m, (i, id)| m | ((excluded.contains(&id) as u32) << i))
}
pub(crate) fn normalize_css(prefix: &str, body: &str, excluded: &BTreeSet<StyleId>) -> String {
    output(prefix.len() + body.len() + 1, |dst| {
        k::web_css_normalize(prefix.as_bytes(), body.as_bytes(), mask(excluded), dst).unwrap()
    })
}

pub(crate) fn can_share_class(plan: &Plan, site: NodesId, census: &Census) -> bool {
    let v = plan_view::view(plan);
    match k::web_css_view_share(
        &v.nodes,
        &v.regions,
        &v.arms,
        site.0,
        census.css_sheet.enabled,
        census.split_regions,
    )
    .unwrap()
    {
        0 => false,
        1 => true,
        status => panic!("invalid CSS site {status}"),
    }
}
fn facts(
    plan: &Plan,
    site: usize,
    tag: &str,
    pointer: &viewport_pointer::Sheet,
    share: bool,
) -> (i64, BTreeSet<StyleId>) {
    let v = plan_view::view(plan);
    let mut requests = vec![0; plan.bindings.len()];
    let count = k::web_css_requests(
        &v.nodes,
        &v.bindings,
        index(site),
        tag.as_bytes(),
        &mut requests,
    )
    .unwrap();
    requests.truncate(usize::try_from(count).unwrap());
    let responses: Vec<u8> = requests
        .iter()
        .map(|&request| {
            let i = request & 0x7fff_ffff;
            let mut reply = u8::from(pointer.binding(i));
            if request >> 31 != 0 {
                let expr = plan.binding(exact_plan::BindingsId(i)).expr;
                let lowered = crate::lowering::lower(plan, expr);
                reply |= u8::from(matches!(
                    lowered.map(|e| e.value),
                    Ok(crate::lowering::Expr::Text(_))
                )) << 1;
            }
            reply
        })
        .collect();
    let derives: Vec<u32> = plan
        .derives
        .iter()
        .flat_map(|d| {
            [
                d.body.offset,
                d.body.len,
                d.owner.map_or(u32::MAX, |a| a.0),
                d.unsettled as u32,
                d.ty.0,
            ]
        })
        .collect();
    let mut dynamic = [0; 256];
    let code = k::web_css_view_site(
        &v.bindings,
        &derives,
        &plan.code,
        tag.as_bytes(),
        &requests,
        &responses,
        crate::mode::changing(plan) as u32,
        crate::window_mode::enabled(plan) as u32,
        exact_plan_kernel_helpers::bridge::tuples(plan),
        share,
        &mut vec![0; requests.len()],
        &mut dynamic,
    )
    .unwrap();
    assert!(code >= 0);
    observed();
    (
        code,
        StyleId::ALL
            .into_iter()
            .filter(|&id| dynamic[id as usize] != 0)
            .collect(),
    )
}
pub(crate) fn dynamic_style_ids(
    plan: &Plan,
    site: usize,
    tag: &str,
    pointer: &viewport_pointer::Sheet,
) -> BTreeSet<StyleId> {
    facts(plan, site, tag, pointer, true).1
}
pub(crate) fn can_hoist_site(
    plan: &Plan,
    site: usize,
    tag: &str,
    pointer: &viewport_pointer::Sheet,
) -> bool {
    facts(plan, site, tag, pointer, true).0 == 1
}
pub(crate) fn can_hoist_prefix(
    plan: &Plan,
    site: usize,
    tag: &str,
    pointer: &viewport_pointer::Sheet,
) -> bool {
    facts(plan, site, tag, pointer, true).0 == 2
}

pub(crate) struct Sheet {
    pub(crate) enabled: bool,
    words: Vec<u32>,
    bytes: Vec<u8>,
}
impl Default for Sheet {
    fn default() -> Self {
        let mut sizes = [0; 3];
        assert_eq!(k::web_css_capacity(&[], 0, 0, 0, &mut sizes), Ok(0));
        Self {
            enabled: false,
            words: vec![0; sizes[0] as usize],
            bytes: vec![],
        }
    }
}
impl Sheet {
    pub(crate) const MARK: char = '\x1d';
    fn reset(&mut self, plan: &Plan, blockers: u32) {
        // The K predicate is a scan for a single byte. A positive match
        // disables this sheet for every remaining string in the plan.
        assert_eq!(k::web_css_init(blockers, b"", &mut self.words), Ok(0));
        self.enabled = k::web_css_enabled(&self.words).unwrap();
        for string in plan.strings.iter() {
            if !self.enabled {
                break;
            }
            let mut rest: &str = string;
            while !rest.is_empty() && self.enabled {
                let mut end = rest.len().min(1 << 20);
                while !rest.is_char_boundary(end) {
                    end -= 1
                }
                let (part, tail) = rest.split_at(end);
                assert_eq!(
                    k::web_css_init(blockers, part.as_bytes(), &mut self.words),
                    Ok(0)
                );
                self.enabled = k::web_css_enabled(&self.words).unwrap();
                rest = tail;
            }
        }
        observed();
    }
    pub(crate) fn init(&mut self, plan: &Plan, eligible: bool) {
        self.reset(plan, (!eligible) as u32)
    }
    pub(crate) fn init_for_build(
        &mut self,
        plan: &Plan,
        options: &crate::Build,
        embed: bool,
        edit_only: bool,
        has_paint: bool,
    ) {
        let flags = [
            options.development,
            options.fragment.is_some(),
            embed,
            crate::grouped::selected(plan),
            crate::routes::split::selected(plan),
            edit_only,
            has_paint,
        ];
        self.reset(plan, pack(&flags));
    }
    pub(crate) fn apply_doc(
        &mut self,
        layout: &mut String,
        covered: bool,
        drag: bool,
        sites: bool,
        paint: bool,
    ) {
        layout.push_str(&output(3, |dst| {
            k::web_css_apply(&mut self.words, pack(&[covered, drag, sites, paint]), dst).unwrap()
        }));
        self.enabled = k::web_css_enabled(&self.words).unwrap();
        observed();
    }
    pub(crate) fn next_doc(&mut self) {
        assert!(k::web_css_next(&mut self.words).unwrap())
    }
    fn write(
        &mut self,
        size: usize,
        used: Option<&mut BTreeSet<usize>>,
        mut call: impl FnMut(&mut [u32], &mut [u8], &mut [u32], &mut [u8]) -> i64,
    ) -> String {
        let mut which = [0];
        let mut dst = buffer(size.saturating_add(32));
        loop {
            let n = call(&mut self.words, &mut self.bytes, &mut which, &mut dst);
            observed();
            if n == -1 {
                let mut sizes = [0; 3];
                assert_eq!(
                    k::web_css_capacity(
                        &self.words,
                        index(self.bytes.len()),
                        index(size),
                        index(dst.len()),
                        &mut sizes
                    ),
                    Ok(0)
                );
                self.words.resize(sizes[0] as usize, 0);
                self.bytes.resize(sizes[1] as usize, 0);
                dst.resize(sizes[2] as usize, 0);
                continue;
            }
            let n = usize::try_from(n).unwrap();
            if let (Some(set), Some(i)) = (used, which[0].checked_sub(1)) {
                set.insert(i as usize);
            }
            return String::from_utf8(dst[..n].to_vec()).unwrap();
        }
    }
    fn attr(&mut self, tag: u8, css: &str, used: Option<&mut BTreeSet<usize>>) -> String {
        self.write(css.len(), used, |w, b, u, d| {
            k::web_css_attr(w, b, tag, css.as_bytes(), u, d).unwrap()
        })
    }
    pub(crate) fn html_attr(&mut self, s: &str) -> String {
        self.attr(b'H', s, None)
    }
    pub(crate) fn html_prefix_attr(&mut self, s: &str) -> String {
        self.attr(b'P', s, None)
    }
    pub(crate) fn js_attr(&mut self, s: &str, used: Option<&mut BTreeSet<usize>>) -> String {
        self.attr(b'J', s, used)
    }
    pub(crate) fn js_prefix_attr(&mut self, s: &str, used: Option<&mut BTreeSet<usize>>) -> String {
        self.attr(b'Q', s, used)
    }
    pub(crate) fn emit_js_style_attrs(
        plan: &Plan,
        id: usize,
        tag: &str,
        census: &mut Census,
        mut styles: Vec<String>,
        prefix: usize,
        live: Vec<String>,
        link: bool,
        attrs: &mut Vec<String>,
    ) {
        let share = can_share_class(plan, NodesId(index(id)), census);
        let (kind, excluded) = facts(plan, id, tag, &census.pointer, share);
        let before = styles.len();
        styles.extend(live);
        let (text, ends) = flatten(&styles);
        let attr =
            census
                .css_sheet
                .write(text.len(), census.css_sheet_used.as_mut(), |w, b, u, d| {
                    k::web_css_js(
                        w,
                        b,
                        &text,
                        &ends,
                        index(prefix),
                        index(before),
                        mask(&excluded),
                        kind as u32,
                        census.development,
                        link,
                        u,
                        d,
                    )
                    .unwrap()
                });
        if !attr.is_empty() {
            attrs.push(attr)
        }
    }
    pub(crate) fn finalize(&mut self) {
        assert!(k::web_css_finalize(&mut self.words, &self.bytes).unwrap() >= 0)
    }
    fn count(&self) -> usize {
        usize::try_from(k::web_css_count(&self.words).unwrap()).unwrap()
    }
    pub(crate) fn snapshot_uses(&self) -> Vec<usize> {
        let mut buf = vec![0; self.count()];
        let n = k::web_css_snapshot(&self.words, &mut buf).unwrap();
        buf[..n as usize].iter().map(|&x| x as usize).collect()
    }
    pub(crate) fn diff_uses(&self, prev: &[usize]) -> Vec<(usize, usize)> {
        let mut buf = vec![0; 2 * self.count()];
        let prev: Vec<_> = prev.iter().copied().map(index).collect();
        let n = k::web_css_diff(&self.words, &prev, &mut buf).unwrap();
        buf[..n as usize]
            .chunks_exact(2)
            .map(|a| (a[0] as usize, a[1] as usize))
            .collect()
    }
    pub(crate) fn replay_uses(&mut self, deltas: &[(usize, usize)]) {
        let words: Vec<_> = deltas
            .iter()
            .flat_map(|&(i, n)| [index(i), index(n)])
            .collect();
        assert!(k::web_css_replay(&mut self.words, &words).unwrap());
    }
    fn flags(&self, ids: &BTreeSet<usize>, bit: u32) -> Vec<u32> {
        (0..self.count())
            .map(|i| if ids.contains(&i) { bit } else { 0 })
            .collect()
    }
    pub(crate) fn resolve(
        &self,
        text: &str,
        allowed: &BTreeSet<usize>,
        used: &mut BTreeSet<usize>,
    ) -> String {
        let mut flags = self.flags(allowed, 1);
        let s = output(text.len(), |dst| {
            k::web_css_resolve(&self.words, &self.bytes, text.as_bytes(), &mut flags, dst).unwrap()
        });
        used.extend((0..flags.len()).filter(|&i| flags[i] & 2 != 0));
        s
    }
    fn rules(&self, used: &BTreeSet<usize>, pairs: bool) -> String {
        let flags = self.flags(used, 2);
        output(self.bytes.len(), |dst| {
            k::web_css_rules(&self.words, &self.bytes, &flags, pairs, dst).unwrap()
        })
    }
    pub(crate) fn rules_css(&self, used: &BTreeSet<usize>) -> String {
        self.rules(used, false)
    }
    pub(crate) fn rules_pairs(&self, used: &BTreeSet<usize>) -> Vec<(String, String)> {
        let storage = self.rules(used, true);
        let mut wire = storage.as_str();
        let mut rows = vec![];
        while !wire.is_empty() {
            let (class, tail) = wire.split_once(':').unwrap();
            let (len, tail) = tail.split_once(':').unwrap();
            let (body, rest) = tail.split_at(len.parse().unwrap());
            rows.push((class.into(), body.into()));
            wire = rest;
        }
        rows
    }
    pub(crate) fn finalize_files(
        &mut self,
        files: &mut BTreeMap<String, Vec<u8>>,
        regions: &mut BTreeMap<String, crate::regions::Document>,
        data: &mut BTreeMap<String, std::ops::Range<usize>>,
    ) {
        self.finalize();
        // Each file is an independent publication, including its range map.
        // Bound the flat loan even when the directory exceeds the ABI limit.
        let mut pending = std::mem::take(files);
        let mut batch = BTreeMap::new();
        let mut size = 0usize;
        while let Some((name, bytes)) = pending.pop_first() {
            let entry = name.len() + bytes.len() + 8;
            if !batch.is_empty() && size.saturating_add(entry) > 64 * 1024 * 1024 {
                self.publish_batch(&mut batch, regions, data);
                files.append(&mut batch);
                size = 0;
            }
            size += entry;
            batch.insert(name, bytes);
        }
        self.publish_batch(&mut batch, regions, data);
        files.append(&mut batch);
    }
    fn publish_batch(
        &self,
        files: &mut file_map::Files,
        regions: &mut BTreeMap<String, crate::regions::Document>,
        data: &mut BTreeMap<String, std::ops::Range<usize>>,
    ) {
        let flat = file_map::flat(files);
        let mut names = Vec::new();
        let mut geometry = vec![0; 4];
        for (name, doc) in regions.iter_mut() {
            names.extend_from_slice(name.as_bytes());
            let at = geometry.len();
            geometry.extend([
                index(names.len()),
                0,
                2,
                index(doc.shape_bytes),
                index(doc.activation.start),
                index(doc.activation.end),
            ]);
            let positions = std::cell::RefCell::new(&mut geometry);
            doc.remap_ranges(&|x| {
                positions.borrow_mut().push(index(x));
                x
            });
            geometry[at + 1] = index(geometry.len() - at - 2);
        }
        for (name, range) in data.iter() {
            names.extend_from_slice(name.as_bytes());
            geometry.extend([
                index(names.len()),
                4,
                1,
                0,
                index(range.start),
                index(range.end),
            ]);
        }
        let mut flags = vec![0; self.count()];
        let mut updated = vec![0; geometry.len()];
        let mut dst = buffer(flat.len().saturating_add(16));
        loop {
            let n = k::web_css_publish(
                &self.words,
                &self.bytes,
                &flat,
                &names,
                &geometry,
                &mut updated,
                &mut flags,
                &mut dst,
            )
            .unwrap();
            if n == -1 {
                grow(&mut dst);
                continue;
            }
            *files = file_map::unflat(&dst[..usize::try_from(n).unwrap()]);
            observed();
            break;
        }
        let mut rest = &updated[4..];
        for doc in regions.values_mut() {
            let (row, tail) = rest[2..].split_at(rest[1] as usize);
            doc.shape_bytes = row[1] as usize;
            doc.activation = row[2] as usize..row[3] as usize;
            let iter = std::cell::RefCell::new(row[4..].iter());
            doc.remap_ranges(&|_| *iter.borrow_mut().next().unwrap() as usize);
            rest = tail;
        }
        for range in data.values_mut() {
            *range = rest[4] as usize..rest[5] as usize;
            rest = &rest[6..];
        }
    }
}
fn pack(values: &[bool]) -> u32 {
    values
        .iter()
        .enumerate()
        .fold(0, |m, (i, &b)| m | ((b as u32) << i))
}

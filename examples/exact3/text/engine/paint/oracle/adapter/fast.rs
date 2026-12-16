use engine_k as k;
pub(in crate::lines) struct SimpleLtrSlice {
    meta: k::TeSimpleLtrSlice,
    cache: k::TePaintCache,
    runs: Vec<k::TePaintSpan>,
    cells: Vec<k::TePaintCell>,
}

pub(super) fn lower(p: PreparedRef<'_>, byte: usize) -> usize {
    let mut q = k::te_paint_search(p.runs.len().try_into().unwrap()).unwrap();
    while q.lo < q.hi {
        let end = p.runs[q.at as usize].run.bytes.end;
        assert!(k::te_paint_probe(&mut q, end as u32, byte as u32).unwrap());
    }
    q.at as usize
}
pub(super) fn cp(p: PreparedRef<'_>, i: usize) -> u32 {
    p.flow.cells.get(i).map_or(0, |c| c.ch() as u32)
}
pub(super) fn edges(flags: u32) -> Edges {
    Edges {
        join_start: flags & 1 != 0,
        join_end: flags & 2 != 0,
        hyphen: flags & 4 != 0,
    }
}
pub(in crate::lines) fn check_simple_ltr(
    p: PreparedRef<'_>,
    start: usize,
    end: usize,
    first: usize,
    fit: usize,
    b: BreakPoint,
    caps: ShaperCapabilities,
    sync: bool,
) -> Option<SimpleLtrSlice> {
    let style = p.styles.first()?;
    let base = p.base_at(start) as u32;
    let inventory = [
        !p.itemization.boxes.is_empty(),
        !p.tabs().is_empty(),
        !p.edge_prefix().is_empty(),
        !p.spaced_hyphens().is_empty(),
        p.flow.has_place,
        p.flow.has_paint_positions,
        p.shape_failure.is_some(),
        style.vertical_align != VerticalAlign::Baseline,
    ];
    let flags = inventory
        .iter()
        .enumerate()
        .fold(0, |w, (i, &x)| w | ((x as u32) << i));
    if !k::te_simple_admit(
        (end - start) as u32,
        sync,
        p.styles.len() as u32,
        base,
        flags,
        style.white_space as u32,
        style.text_align as u32,
        b.kind as u32,
        style.letter_spacing.raw(),
        style.word_spacing.raw(),
    )
    .unwrap()
    {
        return None;
    }
    let cells: Vec<_> = (start..end)
        .map(|i| {
            let slot = p.flow.cells[i].end_slot(i as u32);
            k::TePaintCell {
                byte: slot.byte,
                packed: slot.packed,
                source_start: p.flow.source_start(i) as u32,
                source_end: p.flow.source_end(i) as u32,
                level: p.bidi.level(i).map_or(255, u32::from),
            }
        })
        .collect();
    if !k::te_check_simple_ltr(
        &cells,
        (first - start) as u32,
        (fit - start) as u32,
        base,
        style.white_space as u32,
        b.byte() >= p.flow.text.len(),
        p.settings.applies(PlaceRule::NewlineRange),
    )
    .unwrap()
    {
        return None;
    }
    let root = extents(p.strut, style);
    let a = p.flow.byte(first);
    let z = p.flow.byte(fit);
    let mut cache = k::TePaintCache {
        covered: a as u32,
        last: z as u32,
        ascent: root.above,
        descent: root.below,
        ..Default::default()
    };
    let mut runs = Vec::new();
    for i in lower(p, a)..p.runs.len() {
        let r = &p.runs[i];
        if r.run.bytes.start >= z {
            break;
        }
        let seg = k::te_simple_segment(
            r.run.bytes.start as u32,
            r.run.bytes.end as u32,
            cache.covered,
            a as u32,
            z as u32,
            base,
            r.run.level.0.into(),
            cp(p, first.wrapping_sub(1)),
            cp(p, first),
            cp(p, fit - 1),
            cp(p, fit),
            shaping::joining_run(&r.run),
        )
        .unwrap();
        if seg.valid == 0 {
            return None;
        }
        let LineSource::Cached(idx) = r.line_source(
            style,
            seg.start as usize..seg.end as usize,
            p.settings.joining,
            edges(seg.edges),
            caps,
        ) else {
            return None;
        };
        if idx.end > u32::MAX as usize {
            return None;
        }
        let e = extents(p.run_metrics(i), style);
        if cache.count != 0 {
            runs.push(Default::default());
        }
        if !k::te_simple_accept(
            cfg!(target_arch = "aarch64"),
            &mut cache,
            &mut runs,
            i as u32,
            idx.start as u32,
            idx.end as u32,
            seg,
            e.above,
            e.below,
        )
        .unwrap()
        {
            return None;
        }
    }
    let meta = k::te_simple_seal(&cache, fit as u32, base).unwrap();
    (meta.runs > 0).then_some(SimpleLtrSlice {
        meta,
        cache,
        runs,
        cells,
    })
}

fn project<'a>(p: PreparedRef<'a>, span: &k::TePaintSpan) -> (FontId, &'a [Glyph]) {
    let r = &p.core.runs[span.run as usize];
    (r.font, &r.glyphs[span.first as usize..span.end as usize])
}
fn words(dst: &mut Vec<k::TePaintPair>, glyphs: &[Glyph]) {
    dst.clear();
    dst.extend(glyphs.iter().map(|g| k::TePaintPair {
        cluster: g.cluster,
        advance: g.advance.to_bits(),
    }));
}
impl SimpleLtrSlice {
    fn metrics(
        &mut self,
        p: PreparedRef<'_>,
        origin: f64,
        available: f64,
        packed: &mut Vec<k::TePaintPair>,
    ) -> k::TePaintLineMetrics {
        self.cache.pen = origin;
        for index in 0..self.cache.count {
            let span = &k::te_simple_span(&self.cache, &self.runs, index).unwrap();
            let (_, g) = project(p, span);
            words(packed, g);
            self.cache.pen =
                k::te_logical_pen(&packed, self.cache.pen, self.meta.base == 1).unwrap();
        }
        k::te_simple_range(
            &self.cache,
            origin,
            available,
            p.styles[0].text_align as u32,
            self.meta.base.into(),
        )
        .unwrap()
    }
}
pub(in crate::lines) fn simple_ltr_line_range(
    p: PreparedRef<'_>,
    start: usize,
    b: BreakPoint,
    origin: f64,
    available: f64,
    caps: ShaperCapabilities,
) -> Option<(LineRange, f64)> {
    let end = p.flow.index(b.byte());
    let first = p.trim_start_at(start).min(end);
    let fit = p.trim_end_at(end).max(first);
    let mut slice = check_simple_ltr(p, start, end, first, fit, b, caps, true)?;
    let m = slice.metrics(p, origin, available, &mut Vec::new());
    Some((
        LineRange {
            cells: (start, end),
            bytes: (p.flow.byte(start), b.byte()),
            source: (p.flow.source_start(start), p.flow.source_end(end - 1)),
            used: LayoutUnit::from_raw(m.width),
            height: LayoutUnit::from_raw(m.height),
            baseline: LayoutUnit::from_raw(m.baseline),
            forced: b.kind == BreakKind::Forced,
            next: LineCursor { cell: end },
        },
        m.used,
    ))
}
impl PaintJob {
    pub(super) fn try_paint_simple_ltr(
        &mut self,
        p: PreparedRef<'_>,
        shaper: &mut dyn Shaper,
        budget: &mut Budget,
    ) -> Option<Poll<(Line, f64)>> {
        #[cfg(test)]
        if self.lookup_every_cell || self.whole_walk.is_some() {
            return None;
        }
        let mut slice = check_simple_ltr(
            p,
            self.start,
            self.end,
            self.first,
            self.fit_end,
            self.b,
            shaper.capabilities(),
            self.synchronous,
        )?;
        if !budget.charge(1) {
            return Some(Poll::Pending);
        }
        self.ends = None;
        #[cfg(test)]
        {
            self.steps += (self.end - self.start).min(STEPS_PER_CHARGE).max(1);
        }
        let mut packed = Vec::new();
        let m = slice.metrics(p, self.origin, self.available, &mut packed);
        // The final measured span is also the first emitted in RTL and
        // single-run lines. Keep its buffer through placement.
        let mut dst = Vec::new();
        let baseline = LayoutUnit::from_raw(m.baseline);
        let rtl = slice.meta.base == 1;
        let mut pen = k::TePaintPen {
            x: m.aligned,
            cell: if rtl {
                slice.meta.ink_end - self.start as u32
            } else {
                (self.first - self.start) as u32
            },
        };
        let mut glyphs = Vec::with_capacity(slice.cache.glyphs as usize);
        for i in 0..slice.meta.runs {
            let order = k::te_simple_order(i, slice.meta.runs, slice.meta.base.into()).unwrap();
            let span = &k::te_simple_span(&slice.cache, &slice.runs, order).unwrap();
            let (font, g) = project(p, span);
            if i != 0 || order + 1 != slice.meta.runs {
                words(&mut packed, g);
            }
            dst.resize(g.len(), k::TePaintGlyph::default());
            assert!(
                k::te_simple_emit(&mut pen, &slice.cells, &packed, span, rtl, &mut dst).unwrap()
            );
            for (glyph, row) in g.iter().zip(&dst) {
                glyphs.push(PlacedGlyph {
                    glyph: glyph.clone(),
                    font,
                    source: row.source_start as usize..row.source_end as usize,
                    inline: LayoutUnit::from_raw(row.inline_pos),
                    baseline,
                });
            }
        }
        let line = Line {
            bytes: p.flow.byte(self.start)..self.b.byte(),
            source: p.flow.source_start(self.start)..p.flow.source_end(self.end - 1),
            block: self.block,
            origin: LayoutUnit::from_raw(m.origin),
            height: LayoutUnit::from_raw(m.height),
            baseline,
            used: LayoutUnit::from_raw(m.width),
            available: LayoutUnit::from_raw(m.available),
            scrollable_width: LayoutUnit::from_raw(m.scroll),
            selection_extension: None,
            discretionary: None,
            forced: self.b.kind == BreakKind::Forced,
            empty_inline_line: false,
            hanging: None,
            shifted_baselines: false,
            glyphs,
            text_ranges: Vec::new(),
            atomics: Vec::new(),
            pieces: Vec::new(),
            shape_failure: None,
        };
        Some(Poll::Ready((line, m.used)))
    }
}

use engine_k as k;
extern crate te_walk as storage;
use exact_layout::LayoutUnit as Unit;

// A provider or callback can unwind while the prepared core is borrowed.
struct WalkLoan(storage::host::Session);
impl Drop for WalkLoan {
    fn drop(&mut self) {
        if std::thread::panicking() {
            let _ = self.0.close(0, true, &mut [0; 5]);
        }
    }
}

fn index(i: usize) -> u32 {
    i.try_into().expect("prepared u32 index")
}

fn point(j: &k::TeWalkJob) -> BreakPoint {
    BreakPoint {
        byte: j.byte,
        kind: match j.kind {
            0 => BreakKind::Soft,
            1 => BreakKind::Forced,
            2 => BreakKind::Emergency,
            3 => BreakKind::End,
            _ => unreachable!(),
        },
    }
}

fn decode(r: k::TeLineRange) -> LineRange {
    LineRange {
        cells: (r.cell_start as usize, r.cell_end as usize),
        bytes: (r.byte_start as usize, r.byte_end as usize),
        source: (r.source_start as usize, r.source_end as usize),
        used: Unit::from_raw(r.used),
        height: Unit::from_raw(r.height),
        baseline: Unit::from_raw(r.baseline),
        forced: r.forced != 0,
        next: LineCursor {
            cell: r.next as usize,
        },
    }
}

fn encode(r: LineRange) -> k::TeLineRange {
    k::TeLineRange {
        cell_start: index(r.cells.0),
        cell_end: index(r.cells.1),
        byte_start: index(r.bytes.0),
        byte_end: index(r.bytes.1),
        source_start: index(r.source.0),
        source_end: index(r.source.1),
        used: r.used.raw(),
        height: r.height.raw(),
        baseline: r.baseline.raw(),
        forced: r.forced as u8,
        next: index(r.next.cell),
    }
}

impl<T> WalkOutcome<T> {
    pub fn is_exact(&self) -> bool {
        let tag = match self {
            Self::Exact(_) => 0,
            Self::Estimated(_) => 1,
        };
        k::te_walk_outcome_is_exact(k::TeWalkOutcome { tag, value: 0 }).unwrap()
    }

    pub fn into_inner(self) -> T {
        let (tag, payload) = match self {
            Self::Exact(v) => (0, v),
            Self::Estimated(v) => (1, v),
        };
        let id = k::te_walk_outcome_into_inner(k::TeWalkOutcome { tag, value: 0 }).unwrap();
        [payload].into_iter().nth(id as usize).unwrap()
    }
}

fn outcome<T>(job: &k::TeWalkJob, value: T) -> WalkOutcome<T> {
    match job.estimated {
        0 => WalkOutcome::Exact(value),
        1 => WalkOutcome::Estimated(value),
        _ => unreachable!(),
    }
}

fn block(m: k::TeTextBlockMetrics) -> TextBlockMetrics {
    TextBlockMetrics {
        line_count: m.line_count as usize,
        height: Unit::from_raw(m.height),
        max_line_width: Unit::from_raw(m.max_line_width),
    }
}

impl PreparedCore {
    fn walk_input(&self) -> k::TeWalkInput {
        k::TeWalkInput {
            cells: index(self.flow.cells.len()),
            bytes: index(self.flow.text.len()),
            breaks: index(self.breaks.len()),
            runs: index(self.runs.len()),
            metrics: index(self.metrics.len()),
            tabs: index(self.tabs().len()),
            edges: index(self.edge_prefix().len()),
            hyphens: index(self.spaced_hyphens().len()),
            places: self.flow.has_place as u32,
            boxes: index(self.itemization.boxes.len()),
            header: self.plain_prefix_header as u32,
            soft_safe: self.soft_breaks_prefix_exact as u32,
        }
    }

    fn serve_walk(
        &self,
        h: k::TeWalkInput,
        j: &mut k::TeWalkJob,
        offer: LineOffer,
        mut shaper: Option<&mut (dyn Shaper + '_)>,
        mut on_line: impl FnMut(LineRange),
    ) -> (k::TeTextBlockMetrics, k::TeLineRange) {
        let mut line = k::TeLineRange::default();
        let mut metrics = k::TeTextBlockMetrics::default();
        if j.phase == 0 {
            return (metrics, line);
        }
        let input = k::TeLineOffer {
            width: offer.width.raw(),
            indent: offer.indent.raw(),
            filter: offer.filter as u32,
        };
        let s = k::te_walk_settings(
            input,
            self.tab_size.to_bits(),
            self.direction as u32,
            self.joining as u32,
            0,
        )
        .unwrap();
        let settings = Settings {
            width: Unit::from_raw(s.width),
            indent: Unit::from_raw(s.indent),
            tab_size: f64::from_bits(s.tab_size_bits),
            direction: match s.direction {
                0 => Direction::Ltr,
                1 => Direction::Rtl,
                _ => unreachable!(),
            },
            joining: match s.joining {
                0 => Joining::VirtualJoiner,
                1 => Joining::WholeRun,
                _ => unreachable!(),
            },
            vertical_calc: self.vertical_calc(),
            #[cfg(debug_assertions)]
            omitted: None,
        };
        let p = PreparedRef {
            core: self,
            settings: &settings,
            filter: offer.filter,
        };
        let mut store = storage::host::Session::new(1).unwrap();
        store.create(0).unwrap();
        for (i, cell) in self.flow.cells.iter().enumerate() {
            assert!(store.cell(0, index(cell.byte()), index(self.flow.byte(i + 1)),
                cell.walk_packed(), index(self.flow.source_start(i)), index(self.flow.source_end(i)),
                index(self.flow.style(i))).unwrap());
        }
        for b in &self.breaks {
            assert!(store.point(0, b.byte, b.kind as u32).unwrap());
        }
        assert!(store.open(0, h.cells, h.bytes, h.breaks, j.start, j.mode).unwrap());
        let mut loan = WalkLoan(store);
        let store = &mut loan.0;
        let styles: Vec<u8> = self.styles.iter().map(|style|
            u8::from(style.overflow_wrap == OverflowWrap::Anywhere)
            | (u8::from(style.word_break == WordBreak::BreakWord) << 1)).collect();
        let mut q = [0; 12];
        let mut measure = None;
        let mut job = None;
        loop {
            let start = j.start as usize;
            let end = j.cell as usize;
            let mut read = |a, b| {
                let mut dst = [0; 3];
                assert!(store.read(0, j.phase, a, b, input.filter, &styles, &mut dst).unwrap());
                dst
            };
            let mut r = k::TeWalkReply {
                phase: j.phase,
                serial: j.serial,
                ..Default::default()
            };
            match j.phase {
                0 => {
                    let mut result = [0; 5];
                    assert!(store.close(0, false, &mut result).unwrap());
                    assert_eq!(result, [j.start, metrics.line_count, metrics.max_line_width as u32,
                                        metrics.height as u32, j.estimated]);
                    [j.start, metrics.line_count, _, _, j.estimated] = result;
                    metrics.max_line_width = result[2] as i32;
                    metrics.height = result[3] as i32;
                    return (metrics, line);
                }
                1 => {}
                2 => on_line(decode(line)),
                5 | 6 => {
                    let m = if j.phase == 5 {
                        self.strut
                    } else {
                        self.run_metrics(0)
                    };
                    let ext = paint::extents(m, &self.styles[0]);
                    (r.x, r.y) = (ext.above, ext.below);
                }
                7 => r.a = (shaper.as_ref().unwrap().capabilities() == self.shaper_caps) as u32,
                8 => {
                    let m = Measure::new(p, start, j.origin);
                    r.a = index(p.leading(start));
                    r.b = index(m.start);
                    r.c = read(j.start, 0)[0];
                    r.x = self.prefix[m.start];
                    measure = Some(m);
                }
                9 | 10 | 11 | 20 => [r.a, r.b, _] = read(j.index, 0),
                12 | 21 => r.a = read(j.cell, 0)[0],
                13 => r.a = p.allowed_with(&point(j), settings.joining) as u32,
                14 => r.a = index(p.trim_end_at(end)),
                15 => r.x = self.prefix[j.fit as usize],
                16 => {
                    match measure
                        .as_mut()
                        .unwrap()
                        .through(p, end, j.soft != 0, &mut Budget::new(u32::MAX))
                    {
                        Some(used) => r.x = used,
                        None => r.a = 1,
                    }
                }
                17 => r.a = closing_edge_overflows_before_atomic(p, end, j.used, j.closing) as u32,
                18 => r.a = p.after_hanging_space_with(end, &settings) as u32,
                19 => r.a = wrap_before_newline(p, start, end, j.used, j.width) as u32,
                22 => {
                    let mut trim = [0; 2];
                    assert!(store.trim(0, j.start, j.cell, index(p.trim_start_at(start)),
                        index(p.trim_end_at(end)), &mut trim).unwrap());
                    [r.a, r.b] = trim;
                }
                23 => [r.a, r.b, _] = read(j.measure, j.fit),
                24..=26 => {
                    let run = &self.runs[j.run as usize];
                    r.a = index(run.run.bytes.start);
                    r.b = index(run.run.bytes.end);
                    if j.phase == 26 {
                        let ext = paint::extents(self.run_metrics(j.run as usize), &self.styles[0]);
                        (r.x, r.y) = (ext.above, ext.below);
                    } else {
                        let byte = if j.phase == 24 {
                            j.first_byte
                        } else {
                            j.last_byte
                        };
                        r.c = shaping::joining_run(&run.run) as u32;
                        use shaping::SafeBits;
                        let (tag, bits, words): (u32, u64, &[u64]) = match &run.safe {
                            SafeBits::AllUnsafe => (0, 0, &[]),
                            SafeBits::AllSafe => (1, 0, &[]),
                            SafeBits::Inline(word) => (2, *word, &[]),
                            SafeBits::Heap(words) => (3, 0, words),
                        };
                        let glyphs;
                        let keys = match &run.clusters {
                            Some(keys) => keys.as_ref(),
                            None => {
                                glyphs = run.glyphs.iter().map(|g| g.cluster).collect::<Vec<_>>();
                                &glyphs
                            }
                        };
                        r.d = store.safe(0, j.run, tag, bits, words, keys, byte, r.a, r.b)
                            .unwrap().try_into().unwrap();
                    }
                }
                27 => {
                    let caps = shaper
                        .as_ref()
                        .map_or(self.shaper_caps, |sh| sh.capabilities());
                    if let Some((range, used)) = paint::fast::simple_ltr_line_range(
                        p,
                        start,
                        point(j),
                        j.origin,
                        j.width,
                        caps,
                    ) {
                        line = encode(range);
                        r.a = 1;
                        r.x = used;
                    }
                }
                28 | 29 => {
                    if j.phase == 28 {
                        job = Some(LineJob {
                            start,
                            continuation: j.continuation != 0,
                            synchronous: true,
                            ..Default::default()
                        });
                    }
                    match job.as_mut().unwrap().next_ref(
                        p,
                        shaper.as_deref_mut().unwrap(),
                        None,
                        &mut Budget::new(u32::MAX),
                    ) {
                        Poll::Pending => r.a = 1,
                        Poll::Ready(None) => r.a = 2,
                        Poll::Ready(Some(l)) => {
                            line = k::TeLineRange {
                                byte_start: index(l.bytes.start),
                                byte_end: index(l.bytes.end),
                                source_start: index(l.source.start),
                                source_end: index(l.source.end),
                                used: l.used.raw(),
                                height: l.height.raw(),
                                baseline: l.baseline.raw(),
                                forced: l.forced as u8,
                                ..Default::default()
                            };
                            job = None;
                        }
                    }
                    r.a = store.refit(0, j.start, j.phase, r.a).unwrap().try_into().unwrap();
                }
                30 => [r.a, r.b, r.c] = read(j.start, j.cell),
                31 => [r.a, r.b, _] = read(line.byte_start, line.byte_end),
                _ => panic!("walk refused"),
            }
            let previous = metrics.line_count;
            let status =
                k::te_walk_step(j, &h, input, &r, &mut q, &mut line, &mut metrics).unwrap();
            if status.tag == 3 {
                match status.detail {
                    32 => panic!("index out of bounds: the len is {} but the index is {}", h.breaks, j.index),
                    33 => panic!("unlimited budget"),
                    34 => panic!("at least one break candidate"),
                    35 => panic!("called `Option::unwrap()` on a `None` value"),
                    36 => unreachable!("non-empty line"),
                    37 => panic!("defined layout length: NanInput"),
                    _ => panic!("walk refused after {}", r.phase),
                }
            }
            assert!(status.tag < 3);
            if status.written != previous {
                assert!(store.deliver(0, line.cell_start, line.next, line.used,
                    line.height, j.estimated == 0).unwrap());
            }
        }
    }

    pub fn next_line_exact(
        &self,
        cursor: &mut LineCursor,
        offer: LineOffer,
        shaper: &mut dyn Shaper,
    ) -> Option<LineRange> {
        let h = self.walk_input();
        let at = k::TeLineCursor {
            cell: cursor.cell.try_into().unwrap_or(u32::MAX),
        };
        let mut j = k::te_prepared_core_next_line_exact(&h, at).unwrap();
        let (metrics, line) = self.serve_walk(h, &mut j, offer, Some(shaper), |_| {});
        if metrics.line_count == 0 {
            return None;
        }
        cursor.cell = j.start as usize;
        Some(decode(line))
    }

    pub fn next_line_fast(
        &self,
        cursor: &mut LineCursor,
        offer: LineOffer,
    ) -> Option<WalkOutcome<LineRange>> {
        let h = self.walk_input();
        let at = k::TeLineCursor {
            cell: cursor.cell.try_into().unwrap_or(u32::MAX),
        };
        let mut j = k::te_prepared_core_next_line_fast(&h, at).unwrap();
        let (metrics, line) = self.serve_walk(h, &mut j, offer, None, |_| {});
        if metrics.line_count == 0 {
            return None;
        }
        cursor.cell = j.start as usize;
        Some(outcome(&j, decode(line)))
    }

    pub fn walk_line_ranges(
        &self,
        offer: LineOffer,
        shaper: Option<&mut (dyn Shaper + '_)>,
        on_line: impl FnMut(LineRange),
    ) -> WalkOutcome<TextBlockMetrics> {
        let h = self.walk_input();
        let mut j = k::te_prepared_core_walk_line_ranges(&h, shaper.is_some()).unwrap();
        let (metrics, _) = self.serve_walk(h, &mut j, offer, shaper, on_line);
        outcome(&j, block(metrics))
    }

    pub fn measure_block(
        &self,
        offer: LineOffer,
        shaper: Option<&mut (dyn Shaper + '_)>,
    ) -> WalkOutcome<TextBlockMetrics> {
        let h = self.walk_input();
        let mut j = k::te_prepared_core_measure_block(&h, shaper.is_some()).unwrap();
        let (metrics, _) = self.serve_walk(h, &mut j, offer, shaper, |_| {});
        outcome(&j, block(metrics))
    }

    pub fn tight_width_exact(
        &self,
        max_width: Unit,
        precision: Unit,
        mut shaper: Option<&mut (dyn Shaper + '_)>,
    ) -> Result<Unit, TightWidthNeedsShaper> {
        let mut q = [0; 8];
        q[1] = max_width.raw() as i64;
        q[2] = precision.raw() as i64;
        let h = self.walk_input();
        let mut result = k::TeWalkOutcome::default();
        let mut metrics = k::TeTextBlockMetrics::default();
        loop {
            match k::te_prepared_core_tight_width_exact(&mut q, h.cells == 0, result, metrics)
                .unwrap()
            {
                0 => {
                    let offer = LineOffer::width(Unit::from_raw(q[7].try_into().unwrap()));
                    let mut j = k::te_prepared_core_measure_block(&h, shaper.is_some()).unwrap();
                    metrics = self
                        .serve_walk(h, &mut j, offer, shaper.as_mut().map(|s| &mut **s), |_| {})
                        .0;
                    result.tag = j.estimated;
                }
                1 => return Ok(Unit::from_raw(q[7].try_into().unwrap())),
                2 => return Err(TightWidthNeedsShaper),
                _ => unreachable!(),
            }
        }
    }
}

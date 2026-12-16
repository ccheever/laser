"""Substitute the arithmetic and decisions while Rust still owns typed tables."""
from pathlib import Path

folder = Path(__file__).parent


def stage(engine):
    path = engine/'lines/prepared.rs'
    s = path.read_text()

    def replace(first, last, value, anchor=''):
        nonlocal s
        at = s.index(first, s.index(anchor))
        s = s[:at] + value + s[s.index(last, at):]

    replace('        self.rare','    }','''        let bases = self.rare.as_deref().map_or(&[][..], |r| r.bases.as_slice());
        engine_k::te_prepare_base(bases, self.default_base, i as u64).unwrap()
''','fn base_at')
    replace('        LineOffer {','    }\n\n    /// Updates','''        let value = engine_k::te_prepare_offer(
            self.settings.width.raw(), self.settings.indent.raw(), self.filter as u32
        ).unwrap();
        LineOffer {
            width: LayoutUnit::from_raw(value.width),
            indent: LayoutUnit::from_raw(value.indent),
            filter: match value.filter {
                0 => BreakFilter::Layout, 1 => BreakFilter::MaxContent,
                2 => BreakFilter::MinContent, _ => unreachable!(),
            },
        }
''','pub fn offer(')
    replace('        if joining !=','    }\n\n    #[inline(always)]','''        let byte = b.byte();
        let run = self.runs.get(self.runs.partition_point(|r| r.run.bytes.end <= byte));
        engine_k::te_prepare_allowed(
            joining == Joining::WholeRun, self.has_joining_runs,
            run.is_some_and(|r| shaping::joining_run(&r.run)), b.byte,
            run.map_or(0, |r| r.run.bytes.start as u32),
            run.map_or(0, |r| r.cluster_start(byte) as u32)
        ).unwrap()
''','fn allowed_with')
    replace('        let cells =','    }\n\n    #[inline(always)]','''        let cells = &self.flow.cells;
        if end == 0 || end >= cells.len() { return false; }
        let prev = end - 1;
        let Some(next) = cells[end..].iter().find(|c| !c.is_place()) else { return false };
        let word = self.trim_end_at(end);
        let prior = word.saturating_sub(1);
        engine_k::te_prepare_hang(
            cells[end].is_place(), cells[prev].ch() as u32,
            whitespace::phase_two(self.styles[self.flow.style(prev)].white_space) as u32,
            next.ch() as u32, next.is_forced_break(), word > 0 && word < end,
            self.bidi.level(prior) != self.bidi.level(prev),
            self.itemization.context(prev) != self.itemization.context(end),
            self.itemization.context(prior) != self.itemization.context(prev),
            settings.applies(PlaceRule::OverflowingWord)
        ).unwrap()
''','fn after_hanging_space_with')
    path.write_text(s)
    path = engine/'lines/prepare.rs'
    s = path.read_text()
    replace('                    let interval = match','                    shaped.glyphs =','''                    let (size, length) = match style.properties.as_deref().and_then(|p| p.tab_size) {
                        Some(exact_layout::TabSize::Length(length)) => (length.to_f64(), true),
                        Some(exact_layout::TabSize::Spaces(count)) => (f64::from(count), false),
                        None => (settings.tab_size, false),
                    };
                    let stop = engine_k::te_prepare_tab(width, size, length).unwrap();
                    tabs.push((span.start, TabStop {
                        interval: f64::from_bits(stop.interval_bits),
                        minimum: f64::from_bits(stop.minimum_bits),
                    }));
''')
    replace('        let inline_trims =','        let mut trim_end =','''        let inline_trims = engine_k::te_prepare_inline(
            cells as u32, has_edges, flow.has_place, flow.has_paint_positions
        ).unwrap();
''')
    replace('            if c.is_text() {','            if !inline_trims {','''            let prev = i.saturating_sub(1);
            let adjacent = break_space_items.last().is_some_and(|r| r.end == i);
            match engine_k::te_prepare_spaces(
                c.is_text(), styles[c_style].white_space == WhiteSpace::BreakSpaces,
                c.is_forced_break(), adjacent, flow.cells[prev].is_text(),
                flow.style(prev) == c_style, merged.level(prev) == merged.level(i),
                flow.cells[prev].ch() == ' ', c.is_forced_break() && flow.same_text_item(prev, i)
            ).unwrap() {
                0 => (),
                1 => break_space_items.push(i..i+1),
                2 => break_space_items.last_mut().unwrap().end = i+1,
                _ => unreachable!(),
            }
''','engine_k::te_measure_cell')
    replace('        let simple_header =','        let safe_at_byte =','''        let style = &owned_styles[0];
        let simple_header = engine_k::te_prepare_header(
            cells == 0, shaper_caps.unsafe_to_break, shaper_caps.unsafe_to_concat,
            owned_styles.len() as u32, all_text_no_shy, resolved_default_base as u32,
            resolved_default_base != 0 && (0..cells).all(|i| merged.level(i) == Some(1)),
            !bases.is_empty(), !itemization.boxes.is_empty(), !tabs.is_empty(),
            !edge_prefix.is_empty(), !spaced_hyphens.is_empty(), flow.has_place,
            flow.has_paint_positions, shape_failure.is_some(), runs_contiguous_same_level,
            style.vertical_align == VerticalAlign::Baseline, style.white_space == WhiteSpace::BreakSpaces,
            whitespace::phase_two(style.white_space) == whitespace::Trailing::Hang,
            style.letter_spacing != LayoutUnit::ZERO, style.word_spacing != LayoutUnit::ZERO,
            style.text_align == TextAlign::Justify
        ).unwrap();
''')
    replace('        let start_safe =','        merged.compact(','''        let mut exact = engine_k::te_prepare_exact_start(
            simple_header, !simple_header || cells == 0 || check_break_safe(0, &trim_end, &trim_start),
            has_joining_runs
        ).unwrap();
        let mut breaks = Vec::with_capacity(raw_breaks.len());
        let mut states = editable.then(|| Vec::with_capacity(raw_breaks.len()));
        for b in raw_breaks {
            charge!(work);
            if engine_k::te_prepare_exact_check(exact, b.kind as u32, cells == 0).unwrap() {
                let safe = check_break_safe(b.byte, &trim_end, &trim_start);
                exact = engine_k::te_prepare_exact_finish(exact, b.kind as u32, safe).unwrap();
            }
            breaks.push(BreakPoint::new(b.byte, b.kind));
            if let Some(table) = &mut states { table.push((b.state, b.after_lookahead)); }
        }
        let all_breaks_prefix_exact = exact & 2 != 0;
        let soft_breaks_prefix_exact = exact & 1 != 0;
        let edit = states.map(|break_states| Box::new(EditState {
            checkpoints: core::mem::take(&mut merged.checkpoints),
            break_states,
            cluster_starts: cluster_starts.into_iter().map(|b| b as u32).collect(),
        }));
''')
    replace('        let rare = if bases','            None\n        } else {','''        let rare = if !engine_k::te_prepare_rare(
            !bases.is_empty(), !break_space_items.is_empty(), !spaced_hyphens.is_empty(),
            !tabs.is_empty(), !edge_width.is_empty(), !edge_prefix.is_empty(),
            !removed_edge_prefix.is_empty(), !box_fonts.is_empty(),
            !word_segmentations.is_empty(), !vertical_calc.is_empty()
        ).unwrap() {
''')
    replace('        let mut run_cell_cursor', '        let mut has_joining_runs', '''        let mut projection = engine_k::TePrepareProjection::default();
''')
    s=s.replace("        let is_ascii_flow = flow.text.len() == cells;\n", "")
    replace('            let span_start = if is_ascii_flow', '            let span = span_start', '''            let range = engine_k::te_prepare_span(
                &mut projection, flow.text.as_bytes(), cells as u32,
                run.bytes.start.try_into().unwrap(), run.bytes.end.try_into().unwrap()
            ).unwrap();
            assert_ne!(range.start, u32::MAX);
            let span_start = range.start as usize;
            let span_end = span_start + range.count as usize;
''')
    replace('            if is_ascii_flow {','            run.font = shaped.font;', '''            let mut pen = projection;
            for g in &shaped.glyphs {
                charge!(work);
                assert!(engine_k::te_prepare_glyph(
                    &mut pen, flow.text.as_bytes(), &mut advances, g.cluster, f64::from(g.advance)
                ).unwrap());
            }
''')
    path.write_text(s)

extern crate te_payload;

struct LineBatch(te_payload::host::Session);

impl LineBatch {
    fn new() -> Self {
        let mut owner = te_payload::host::Session::new(1).unwrap();
        owner.create(0).unwrap();
        Self(owner)
    }

    fn put(&mut self, tag: u32, fields: [u64; 14]) {
        assert!(self.0.put(0, tag, &fields).unwrap());
    }

    fn push(&mut self, line: Line) {
        let raw = |v: LayoutUnit| v.raw() as u32 as u64;
        for p in line.glyphs {
            let g = p.glyph;
            self.put(
                0,
                [
                    p.source.start as u64,
                    p.source.end as u64,
                    g.id.into(),
                    g.advance.to_bits().into(),
                    g.x_offset.to_bits().into(),
                    g.y_offset.to_bits().into(),
                    g.cluster.into(),
                    p.font.0.into(),
                    p.font.size().to_bits().into(),
                    raw(p.inline),
                    raw(p.baseline),
                    0,
                    0,
                    0,
                ],
            );
        }
        for p in line.atomics {
            self.put(
                1,
                [
                    p.source.start as u64,
                    p.source.end as u64,
                    p.node.index.into(),
                    p.node.generation.into(),
                    raw(p.inline),
                    raw(p.top),
                    raw(p.size.width),
                    raw(p.size.height),
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                ],
            );
        }
        for p in line.pieces {
            let [top, height] = p.atomic.unwrap_or_default();
            self.put(
                2,
                [
                    p.node.index.into(),
                    p.node.generation.into(),
                    p.style as u64,
                    raw(p.inline),
                    raw(p.width),
                    raw(p.baseline),
                    p.edges[0] as u64 | (p.edges[1] as u64) << 1,
                    p.extent_of.is_some() as u64,
                    p.extent_of.map_or(0, |n| n.index.into()),
                    p.extent_of.map_or(0, |n| n.generation.into()),
                    p.atomic.is_some() as u64,
                    raw(top),
                    raw(height),
                    0,
                ],
            );
        }
        for p in line.text_ranges {
            let r = p.range;
            self.put(
                3,
                [
                    r.source.start as u64,
                    r.source.end as u64,
                    p.byte as u64,
                    r.character as u64,
                    raw(r.position.x),
                    raw(r.position.y),
                    raw(r.width),
                    p.glyphs_before as u64,
                    raw(p.gap),
                    raw(p.advance),
                    0,
                    0,
                    0,
                    0,
                ],
            );
        }
        let ext = line.selection_extension.as_ref();
        let [left, right] = line.hanging.unwrap_or_default();
        assert!(self
            .0
            .seal_line(
                0,
                &[
                    line.bytes.start as u64,
                    line.bytes.end as u64,
                    line.source.start as u64,
                    line.source.end as u64,
                    raw(line.block),
                    raw(line.origin),
                    raw(line.height),
                    raw(line.baseline),
                    raw(line.used),
                    raw(line.available),
                    raw(line.scrollable_width),
                    ext.is_some() as u64,
                    ext.map_or(0, |(e, _)| e.source.start as u64),
                    ext.map_or(0, |(e, _)| e.source.end as u64),
                    ext.map_or(0, |(e, _)| raw(e.advance)),
                    ext.map_or(0, |(_, g)| raw(*g)),
                    line.discretionary.map_or(u32::MAX as u64, |v| v as u64),
                    line.forced as u64,
                    line.empty_inline_line as u64,
                    line.hanging.is_some() as u64,
                    raw(left),
                    raw(right),
                    line.shifted_baselines as u64,
                    line.shape_failure.map_or(3, |f| f as u64)
                ]
            )
            .unwrap());
    }

    fn pop(&mut self) -> Option<Line> {
        let mut h = [0; 25];
        if !self.0.take_line(0, &mut h).unwrap() {
            return None;
        }
        let unit = |v: u64| LayoutUnit::from_raw(v as i32);
        let float = |v: u64| f32::from_bits(v.try_into().unwrap());
        let node = |i: u64, g: u64| NodeKey {
            index: i.try_into().unwrap(),
            generation: g.try_into().unwrap(),
        };
        let mut line = Line {
            bytes: h[0] as usize..h[1] as usize,
            source: h[2] as usize..h[3] as usize,
            block: unit(h[4]),
            origin: unit(h[5]),
            height: unit(h[6]),
            baseline: unit(h[7]),
            used: unit(h[8]),
            available: unit(h[9]),
            scrollable_width: unit(h[10]),
            selection_extension: (h[11] != 0).then(|| {
                (
                    LineSelectionExtension {
                        source: h[12] as usize..h[13] as usize,
                        advance: unit(h[14]),
                    },
                    unit(h[15]),
                )
            }),
            discretionary: (h[16] != u32::MAX as u64).then_some(h[16] as usize),
            forced: h[17] != 0,
            empty_inline_line: h[18] != 0,
            hanging: (h[19] != 0).then(|| [unit(h[20]), unit(h[21])]),
            shifted_baselines: h[22] != 0,
            shape_failure: [
                Some(ShapeFailure::Unavailable),
                Some(ShapeFailure::SessionClosed),
                Some(ShapeFailure::InvalidReply),
                None,
            ][h[23] as usize],
            glyphs: vec![],
            atomics: vec![],
            pieces: vec![],
            text_ranges: vec![],
        };
        for at in 0..h[24] {
            let mut v = [0; 14];
            match self.0.take_place(0, &mut v).unwrap() {
                0 => line.glyphs.push(PlacedGlyph {
                    source: v[0] as usize..v[1] as usize,
                    glyph: Glyph {
                        id: v[2].try_into().unwrap(),
                        advance: float(v[3]),
                        x_offset: float(v[4]),
                        y_offset: float(v[5]),
                        cluster: v[6].try_into().unwrap(),
                    },
                    font: FontId(v[7].try_into().unwrap()).at_size(float(v[8])),
                    inline: unit(v[9]),
                    baseline: unit(v[10]),
                }),
                1 => line.atomics.push(PlacedAtomic {
                    source: v[0] as usize..v[1] as usize,
                    node: node(v[2], v[3]),
                    inline: unit(v[4]),
                    top: unit(v[5]),
                    size: LayoutSize {
                        width: unit(v[6]),
                        height: unit(v[7]),
                    },
                }),
                2 => line.pieces.push(PlacedInline {
                    node: node(v[0], v[1]),
                    style: v[2] as usize,
                    inline: unit(v[3]),
                    width: unit(v[4]),
                    baseline: unit(v[5]),
                    edges: [v[6] & 1 != 0, v[6] & 2 != 0],
                    extent_of: (v[7] != 0).then(|| node(v[8], v[9])),
                    atomic: (v[10] != 0).then(|| [unit(v[11]), unit(v[12])]),
                }),
                3 => {
                    // Ranges are the final contiguous group in push().
                    if line.text_ranges.is_empty() {
                        line.text_ranges.reserve_exact((h[24] - at) as usize);
                    }
                    line.text_ranges.push(PlacedTextRange {
                        byte: v[2] as usize,
                        range: LineTextRange {
                            source: v[0] as usize..v[1] as usize,
                            character: char::from_u32(v[3].try_into().unwrap()).unwrap(),
                            position: LayoutPoint {
                                x: unit(v[4]),
                                y: unit(v[5]),
                            },
                            width: unit(v[6]),
                        },
                        glyphs_before: v[7] as usize,
                        gap: unit(v[8]),
                        advance: unit(v[9]),
                    });
                }
                _ => unreachable!(),
            }
        }
        Some(line)
    }

    fn finish(mut self) -> Vec<Line> {
        core::iter::from_fn(|| self.pop()).collect()
    }
}

fn selection_level(p: PreparedRef<'_>, i: usize) -> u32 {
    let b = &p.bidi;
    let value = b.levels.get(i).copied().flatten().unwrap_or(255);
    let original = b.original.get(i).map_or(0, |c| *c as u32);
    let resolved = b.classes.get(i).map_or(original, |c| *c as u32);
    LineBatch::new()
        .0
        .level(
            0,
            b.base.into(),
            original,
            resolved,
            value.into(),
            b.levels.is_empty(),
        )
        .unwrap()
}

struct Discretionaries(Option<te_payload::host::Session>);

impl Discretionaries {
    fn from_prepared(p: PreparedRef<'_>) -> Self {
        let mut owner = None;
        for h in p.spaced_hyphens() {
            let session = owner.get_or_insert_with(|| LineBatch::new().0);
            assert!(session
                .add_hyphen(
                    0,
                    selection_index(h.cell),
                    selection_index(h.end),
                    h.width.to_bits(),
                    h.following as u32
                )
                .unwrap());
        }
        Self(owner)
    }
    fn find(&mut self, start: usize, end: usize, count: usize) -> Option<engine_k::TeSpacedHyphen> {
        let mut fields = [0; 5];
        self.0
            .as_mut()?
            .find_hyphen(0, selection_index(start), selection_index(end), selection_index(count), &mut fields)
            .unwrap()
            .then(|| engine_k::TeSpacedHyphen {
                cell: fields[0].try_into().unwrap(),
                end: fields[1].try_into().unwrap(),
                width_bits: fields[2],
                glyphs: fields[3].try_into().unwrap(),
                following: fields[4].try_into().unwrap(),
            })
    }
}

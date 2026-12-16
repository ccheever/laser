pub(in crate::lines) type Extent = engine_k::TePaintExtent;
pub(super) type Attachment = engine_k::TeAttachment;
#[cfg(test)]
#[derive(Clone, Copy)]
enum Phase {
    Other,
    Resolve(usize),
}

pub(super) struct Alignment {
    state: engine_k::TePaintAlignment,
    map: te_ink::host::Session,
    groups: Vec<engine_k::TePaintGroup>,
    opening: Vec<u32>,
    pub shifted: bool,
    #[cfg(test)]
    phase: Phase,
}

fn measure(
    p: PreparedRef<'_>,
    extent: Extent,
    align: VerticalAlign,
    height: f64,
) -> engine_k::TePaintMeasure {
    use VerticalAlign::*;
    let (tag, value) = match align {
        Baseline => (0, 0.),
        Sub => (1, 0.),
        Super => (2, 0.),
        Top => (3, 0.),
        TextTop => (4, 0.),
        Middle => (5, 0.),
        Bottom => (6, 0.),
        TextBottom => (7, 0.),
        Length(LengthValue::Px(n)) => (8, n.into()),
        Length(LengthValue::Percent(n)) => (9, n.into()),
        Length(length) => {
            let mut table = CalcTable::default();
            let v = match length {
                LengthValue::Calc(CalcId(i)) => {
                    LengthValue::Calc(table.insert(p.settings.vertical_calc[i as usize]))
                }
                other => other,
            };
            let basis = unit(height, Rounding::Trunc);
            (
                8,
                resolve_length(v, Some(basis), &table)
                    .ok()
                    .flatten()
                    .unwrap_or_default()
                    .to_f64(),
            )
        }
    };
    engine_k::TePaintMeasure {
        above: extent.above,
        below: extent.below,
        align: tag,
        value,
        height,
    }
}

fn input(
    p: PreparedRef<'_>,
    font: FontMetrics,
    style: usize,
    align: VerticalAlign,
    end: usize,
) -> engine_k::TePaintGroupInput {
    let style = &p.styles[style];
    engine_k::TePaintGroupInput {
        metrics: measure(p, extents(font, style), align, height(font, style)),
        ascent: font.ascent.into(),
        descent: font.descent.into(),
        x_height: font.x_height.into(),
        size: style.font.size.into(),
        end: end.try_into().unwrap(),
    }
}
impl Alignment {
    pub fn new(p: PreparedRef<'_>, cells: Range<usize>) -> Self {
        let mut groups = vec![engine_k::TePaintGroup::default()];
        let root = input(p, p.strut, 0, VerticalAlign::Baseline, cells.end);
        let state = engine_k::te_alignment_open(
            &mut groups,
            &root,
            paint_index(cells.start),
            paint_index(cells.end),
        )
        .unwrap();
        let mut map = te_ink::host::Session::new(1).unwrap();
        map.create(0).unwrap();
        assert!(map.group(0, 0, u32::MAX, 0, 0, 0, 0).unwrap());
        Self {
            map,
            state,
            groups,
            opening: Vec::new(),
            shifted: false,
            #[cfg(test)]
            phase: Phase::Other,
        }
    }
    pub fn step(&mut self, p: PreparedRef<'_>, start: usize, slots: &mut [Slot]) -> bool {
        #[cfg(test)]
        if let Phase::Resolve(i) = self.phase {
            self.state.target = paint_index(i);
        }
        let s = &mut self.state;
        let cell = s.cell as usize;
        let mut context = u32::MAX;
        let mut parent = u32::MAX;
        let mut data = engine_k::TePaintGroupInput::default();
        let mut measured = false;
        let mut metrics = engine_k::TePaintMeasure::default();
        let q = engine_k::te_alignment_request(s, &self.groups, &self.opening).unwrap();
        if self.groups.len() < q.groups as usize {
            self.groups.resize(q.groups as usize, Default::default());
        }
        if self.opening.len() < q.opening as usize {
            self.opening.resize(q.opening as usize, 0);
        }
        match q.tag {
            1 => {
                context = paint_optional(p.itemization.context(cell));
                let slot = &slots[cell - start];
                measured = slot.measured;
                if measured {
                    metrics = measure(p, slot.extent, slot.align, slot.line_height);
                }
            }
            2 => {
                parent = paint_optional(p.itemization.boxes[q.index as usize].parent);
            }
            3 => {
                let i = q.index as usize;
                let b = &p.itemization.boxes[i];
                data = input(p, p.box_fonts()[i], b.style, b.align, b.cells.end);
                assert!(self
                    .map
                    .group(
                        0,
                        s.count,
                        q.index,
                        s.active,
                        data.metrics.align,
                        paint_index(b.cells.start),
                        paint_index(b.cells.end)
                    )
                    .unwrap());
            }
            4 => assert!(self.map.exit_group(0, q.index).unwrap()),
            _ => {}
        }
        let mut at = Attachment::default();
        {
            let status = engine_k::te_alignment_step(
                cfg!(target_arch = "aarch64"),
                s,
                &mut self.groups,
                &mut self.opening,
                context,
                parent,
                &data,
                measured,
                &metrics,
                &mut at,
            )
            .unwrap();
            assert!(status < 3);
            if q.tag == 5 {
                assert!(self
                    .map
                    .shift(0, q.index, self.groups[q.index as usize].down.to_bits())
                    .unwrap());
            }
            if status == 2 {
                slots[cell - start].attachment = at;
            }
            self.shifted = s.shifted != 0;
            #[cfg(test)]
            {
                self.phase = if s.phase == 3 {
                    Phase::Resolve(s.target as usize)
                } else {
                    Phase::Other
                };
            }
            return status == 1;
        }
    }
    pub fn extent(&self) -> Extent {
        engine_k::te_alignment_extent(&self.groups).unwrap()
    }
    pub fn offset(&self, at: Attachment) -> f64 {
        engine_k::te_alignment_offset(&self.groups, at).unwrap()
    }
    pub fn box_offset(&mut self, inline: usize) -> f64 {
        let v = f64::from_bits(self.map.offset(0, paint_index(inline)).unwrap());
        assert!(!v.is_nan());
        v
    }
}

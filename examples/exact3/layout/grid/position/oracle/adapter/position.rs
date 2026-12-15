use super::*;
use gd_native::position::ffi as k;
fn u(v: i64) -> LayoutUnit {
    LayoutUnit::from_raw(v as i32)
}
fn alignment(v: i64) -> StaticAlignment {
    use StaticAlignment::*;
    match v {
        0 => Near,
        1 => Far,
        7 => SpaceCenter,
        8 => SpaceEnd,
        9 => SafeSpaceCenter,
        10 => SafeSpaceEnd,
        11 => SafeSpaceStart,
        _ => unreachable!(),
    }
}
pub(crate) struct Positioned {
    pub node: NodeKey,
    pub space: ConstraintSpace,
    words: [i64; 48],
    inherited: Option<OutOfFlow>,
    physical_margins: LayoutSides,
    containing: PositioningContainer,
}
impl Positioned {
    pub fn new(
        ctx: &StepContext<'_>,
        parent: &BoxGeometry,
        size: [LayoutUnit; 2],
        node: NodeKey,
        inherited: Option<OutOfFlow>,
        establishes: bool,
        edges: [[Option<LayoutUnit>; 2]; 2],
    ) -> Result<Self, UnitDiagnostic> {
        let a = pos_header(ctx, parent, size, node, inherited, establishes, edges);
        let mut s = [0; 48];
        assert_eq!(k::gd_position_box(&a, &mut s).unwrap(), 1);
        let style = ctx.tree.style(node);
        let calc = ctx.tree.calc_table();
        let cb = inherited.and_then(|e| e.containing_block);
        let writing = cb.map_or(parent.writing, |b| b.writing);
        let rect = LayoutRect {
            x: u(s[6]),
            y: u(s[7]),
            width: u(s[8]),
            height: u(s[9]),
        };
        let containing = PositioningContainer {
            writing,
            padding_box: rect,
        };
        let insets = resolve_lengths(
            style.inset,
            [rect.height, rect.width, rect.height, rect.width].map(Some),
            calc,
        )?;
        let margins = resolve_lengths(style.margin, [Some(u(s[10])); 4], calc)?;
        let facts = pos_edges(ctx.tree.style(ctx.node), style, insets, margins);
        assert_eq!(k::gd_position_axes(&facts, &mut s).unwrap(), 1);
        let bounds = [u(s[10]), u(s[20])];
        let mut space = ConstraintSpace {
            writing: style.writing,
            env: parent.env,
            new_formatting_context: true,
            ..Default::default()
        };
        for i in 0..2 {
            let grid = s[34 + i] as usize;
            space.percent_basis[i] = Some(bounds[grid]);
            let mut facts = pos_style(style, i, grid, space.fixed[0].is_some());
            let mut ratio = None;
            loop {
                let op = k::gd_position_offer(i as u32, &facts, &mut s).unwrap();
                match op {
                    1 => {
                        let axis = s[46 + i] as usize;
                        let origin = cb.map_or([parent.border.left, parent.border.top], |b| {
                            [b.padding_box.x, b.padding_box.y]
                        });
                        let offer = inherited.unwrap().static_offer(
                            axis,
                            origin[axis],
                            [rect.width, rect.height][axis],
                        );
                        facts[6] = 1;
                        facts[7] = pos_raw(offer);
                    }
                    2 => {
                        let size = clamp_stretch(
                            style,
                            i,
                            u(s[36 + i]),
                            Some(bounds[grid]),
                            Some(bounds[s[34] as usize]),
                            calc,
                        )?;
                        space.fixed[i] = Some((size, Definite(true)));
                        break;
                    }
                    3 => {
                        ratio = AspectRatio::preferred(style.aspect_ratio)?;
                        facts[8] = if ratio.is_some() { 2 } else { 1 };
                    }
                    4 => break,
                    5 => {
                        if let Some(max) =
                            resolve_length(style.max_size[1], Some(bounds[1 - grid]), calc)?
                        {
                            facts[9] = pos_raw(
                                ratio
                                    .unwrap()
                                    .transfer(max, !style.writing.mode.is_vertical()),
                            );
                        } else {
                            facts[8] = 1;
                        }
                    }
                    _ => unreachable!(),
                }
            }
            space.available[i] = Available::Definite(u(s[36 + i]));
        }
        Ok(Self {
            node,
            space,
            words: s,
            inherited,
            physical_margins: sides(margins.map(Option::unwrap_or_default)),
            containing,
        })
    }
    pub fn needs_intrinsic(&self, style: &BoxStyle) -> bool {
        k::gd_position_intrinsic(
            &self.words,
            (style.size[0] == LengthValue::Auto) as u32,
            style.leaf_sizing.is_replaced() as u32,
        )
        .unwrap()
            != 0
    }
    pub fn shrink(&mut self, sizes: MinMaxSizes) {
        let Available::Definite(offer) = self.space.available[0] else {
            unreachable!()
        };
        self.space.available[0] = Available::Definite(LayoutUnit::from_raw(
            k::gd_position_shrink(
                offer.raw(),
                sizes.min_content.raw(),
                sizes.max_content.raw(),
            )
            .unwrap(),
        ));
    }
    pub fn static_entry(&self) -> OutOfFlow {
        let mut d = [0; 6];
        assert_eq!(k::gd_position_static(&self.words, &mut d).unwrap(), 1);
        OutOfFlow {
            node: self.node,
            static_position: LayoutPoint {
                x: u(d[0]),
                y: u(d[1]),
            },
            static_writing: self.containing.writing,
            containing_block: None,
            static_rect: Some(StaticPositionRect {
                size: LayoutSize {
                    width: u(d[2]),
                    height: u(d[3]),
                },
                align: [alignment(d[4]), alignment(d[5])],
            }),
        }
    }
    pub fn offset(&self, size: LayoutSize) -> LayoutPoint {
        let mut d = [0; 4];
        assert_eq!(
            k::gd_position_offset(&self.words, size.width.raw(), size.height.raw(), &mut d)
                .unwrap(),
            1
        );
        let entry = self.inherited.unwrap_or_else(|| self.static_entry());
        let value = |i: usize| {
            if d[i + 2] != 0 {
                entry.static_offset(
                    i,
                    [size.width, size.height][i],
                    self.physical_margins,
                    self.containing,
                )
            } else {
                u(d[i])
            }
        };
        LayoutPoint {
            x: value(0),
            y: value(1),
        }
    }
}

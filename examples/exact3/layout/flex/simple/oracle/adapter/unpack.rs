impl SimpleItem {
    pub(super) fn i_unpack(d:&[u32])->Self{
        let sides = |i: usize| LayoutSides {
            top: u(d[i]),
            right: u(d[i + 1]),
            bottom: u(d[i + 2]),
            left: u(d[i + 3]),
        };
        let pair = |i: usize| [u(d[i]), u(d[i + 1])];
        let opt = |i: usize| OptU(d[i] as i32);
        let long = |i: usize| d[i] as u64 | ((d[i + 1] as u64) << 32);
        let bl = |i: usize| (d[i] != 0).then_some(u(d[i + 1]));
        Self {
            node: NodeKey {
                index: d[0],
                generation: d[1],
            },
            padding: sides(2),
            border: sides(6),
            edges: pair(10),
            margin: core::array::from_fn(|i| u(d[12 + i])),
            min: pair(16),
            max: [opt(18), opt(19)],
            size: [opt(20), opt(21)],
            align: match d[22] {
                0=>AlignItems::Normal,
                1=>AlignItems::Stretch,
                2=>AlignItems::Start,
                3=>AlignItems::End,
                4=>AlignItems::FlexStart,
                5=>AlignItems::FlexEnd,
                6=>AlignItems::Center,
                7=>AlignItems::Baseline,
                8=>AlignItems::LastBaseline,
                _ => unreachable!(),
            },
            child_display: match d[23] {
                0=>Display::Inline,
                1=>Display::None,
                2=>Display::Block,
                3=>Display::FlowRoot,
                4=>Display::InlineBlock,
                5=>Display::Flex,
                6=>Display::InlineFlex,
                7=>Display::Grid,
                8=>Display::InlineGrid,
                9=>Display::GridLanes,
                10=>Display::InlineGridLanes,
                11=>Display::Table,
                12=>Display::TableRow,
                13=>Display::TableCell,
                14=>Display::Contents,
                _ => unreachable!(),
            },
            prebuilt_proof: match d[24] {
                0=>HeightProof::Definite,
                1=>HeightProof::Measured,
                2=>HeightProof::Unproved,
                _ => unreachable!(),
            },
            flags: d[25] as u8,
            auto_margin: d[26] as u8,
            viol_sign: d[27] as i8,
            frozen: d[28] != 0,
            obs_flags: d[29] as u8,
            obs_serial: long(30),
            grow: f32::from_bits(d[32]),
            shrink: f32::from_bits(d[33]),
            through: f64::from_bits(long(34)),
            base: u(d[36]),
            min_content_main: u(d[37]),
            hypothetical: u(d[38]),
            target: u(d[39]),
            cross_known: opt(40),
            cross_used: u(d[41]),
            prebuilt_size: pair(42),
            prebuilt_overflow: LayoutRect {
                x: u(d[44]),
                y: u(d[45]),
                width: u(d[46]),
                height: u(d[47]),
            },
            prebuilt_baselines: Baselines {
                first: bl(48),
                last: bl(50),
            },
            nat_min_w: u(d[52]),
            nat_w: u(d[53]),
            nat_h: u(d[54]),
            nat_block_cap: opt(55),
            nat_baseline: bl(56),
            baseline: bl(58),
        }
    }
}
impl SimpleLine {
    pub(super) fn i_unpack(d:&[u32])->Self {
        let long = |i: usize| d[i] as u64 | ((d[i + 1] as u64) << 32);
        Self {
            start: d[0] as usize,
            end: d[1] as usize,
            extras: long(2) as i64,
            hyp_sum: long(4) as i64,
            grow_total: f64::from_bits(long(6)),
            grow_clamped: d[8] != 0,
            any_shrink: d[9] != 0,
            auto_main_margins: d[10] as usize,
            cross: u(d[11]),
            ascent: (d[12] != 0).then_some(u(d[13])),
            descent: u(d[14]),
            main_used: long(15) as i64,
            offset: long(17) as i64,
        }
    }
}

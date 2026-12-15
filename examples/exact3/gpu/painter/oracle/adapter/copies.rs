#[derive(Default)]
pub(crate) struct Copies {
    pub spent: Budget,
    words: Vec<u64>,
}
impl Copies {
    pub fn close(&mut self) {
        if !self.words.is_empty() {
            assert!(gp_copy::gp_close_copies(&mut self.words).unwrap());
        }
    }
}

fn cut(spans: &[RowSpan], fractional: bool) -> Vec<u32> {
    let src: Vec<u32> = spans
        .iter()
        .flat_map(|s| [s.x, s.y, s.width, s.bytes.len() as u32])
        .collect();
    let mut pieces = vec![0; 5 * spans.len()];
    loop {
        let mut tmp = vec![0; pieces.len()];
        let n = gp_copy::gp_copy_cut(&src, fractional, &mut pieces, &mut tmp).unwrap();
        if n != u32::MAX {
            pieces.truncate(n as usize);
            return pieces;
        }
        pieces.resize(2 * pieces.len() + 5, 0);
    }
}
fn restore(spans: &[RowSpan], pieces: &[u32], a: u32, b: u32) -> std::vec::IntoIter<RowSpan> {
    pieces[a as usize..b as usize]
        .chunks_exact(5)
        .map(|p| {
            let s = &spans[p[4] as usize];
            let offset = (p[0] - s.x) as usize;
            let bytes = if p[3] == 0 {
                vec![]
            } else {
                s.bytes[offset..offset + p[3] as usize].to_vec()
            };
            RowSpan {
                x: p[0],
                y: p[1],
                width: p[2],
                bytes,
            }
        })
        .collect::<Vec<_>>()
        .into_iter()
}
pub(crate) fn batches(
    op: CompositeOp,
    shape: Vec<RowSpan>,
    extent: Option<Vec<RowSpan>>,
    ink: Ink,
    scissor: Rect,
    plan: &mut Copies,
    out: &mut VecDeque<Batch>,
) -> Result<(), String> {
    let fractional = extent.is_some();
    let shaded = matches!(ink, Ink::Shaded(_));
    let extent = extent.unwrap_or_default();
    let add = cut(&shape, fractional);
    let erase = cut(&extent, fractional);
    let mut cur = [0; 9];
    let s = &mut plan.words;
    let batch = |spans, ink, pipeline| Batch {
        spans,
        leading: 0,
        ink,
        pipeline,
        scissor: scissor.clone(),
        constant: None,
        copies: vec![],
        group: None,
        glyphs: None,
        blur_tiles: None,
    };
    loop {
        let n = 11 + 4 * s.get(3).copied().unwrap_or_default() as usize;
        if s.len() < n {
            s.resize(n, 0);
        }
        let code = gp_copy::gp_copy_next(
            op as u32,
            out.len() as u32,
            fractional,
            shaded,
            &add,
            &erase,
            s,
            &mut cur,
        )
        .unwrap();
        plan.spent = Budget {
            copies: s[0] as u32,
            breaks: s[1] as u32,
            pixels: s[2],
        };
        match code {
            0 => return Ok(()),
            1..=3 => {}
            4 => {
                return Err(format!(
                    "a list's destination reads exceed the painter's budget of {} copies, {} pass breaks and {} copied pixels; fix: draw fewer or smaller operators that read the destination",
                    COPY_BUDGET.copies, COPY_BUDGET.breaks, COPY_BUDGET.pixels
                ));
            }
            5 => {
                return Err(format!(
                    "{op:?} under a fractional clip with a {SMALL_TILE}-pixel tile past one submission; simplify the clip or the shape"
                ));
            }
            _ => panic!("invalid copy plan loan"),
        }
        if code >= 2 {
            out.push_back(batch(
                restore(&extent, &erase, cur[3], cur[1]),
                Ink::Solid([1.; 4]),
                CompositeOp::DestinationOut as u32,
            ));
        }
        if code != 2 {
            out.push_back(batch(
                restore(&shape, &add, cur[2], cur[0]),
                ink.clone(),
                cur[4],
            ));
            let head = &mut out[s[4] as usize];
            head.group = Some((s[5] as u32, s[6] as u32));
            head.copies.push(Rect {
                x: cur[5],
                y: cur[6],
                width: cur[7],
                height: cur[8],
            });
        }
    }
}

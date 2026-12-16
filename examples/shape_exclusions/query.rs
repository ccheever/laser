// @ref LLP 0038#shape-exclusions — Rust supplies the original shape data
// and sort order. No K call holds a borrow across growth or another call.
use super::*;
use laser_exclusions as k;

fn corners([a, b, c, d]: [LayoutSize; 4]) -> k::Corners {
    k::Corners {
        ax: raw(a.width),
        ay: raw(a.height),
        bx: raw(b.width),
        by: raw(b.height),
        cx: raw(c.width),
        cy: raw(c.height),
        dx: raw(d.width),
        dy: raw(d.height),
    }
}

#[derive(Default)]
struct Spans {
    local: [u64; 17],
    extra: Vec<u64>,
    count: usize,
}

impl Spans {
    fn words(&mut self) -> &mut [u64] {
        if self.extra.is_empty() {
            &mut self.local
        } else {
            &mut self.extra
        }
    }

    // One additional word is reserved for a final gap. A failed
    // capacity check abandons the whole query and uses full-width Rust.
    fn reserve(&mut self, n: usize) -> Option<()> {
        let end = self.count.checked_add(n)?.checked_add(1)?;
        if end > u32::MAX as usize || end > isize::MAX as usize / 8 {
            return None;
        }
        if end > self.words().len() {
            if self.extra.is_empty() {
                self.extra.extend_from_slice(&self.local[..self.count]);
            }
            self.extra.resize(end, 0);
        }
        Some(())
    }

    fn push(&mut self, word: u64) -> Option<()> {
        if word != 0 {
            self.reserve(1)?;
            let pos = self.count;
            self.words()[pos] = word;
            self.count += 1;
        }
        Some(())
    }

    fn append(&mut self, mut fill: impl FnMut(&mut [u64]) -> u32) -> Option<()> {
        let pos = self.count;
        let space = self.words().len() - pos - 1;
        let needed = fill(&mut self.words()[pos..pos + space]) as usize;
        if needed > space {
            self.reserve(needed)?;
            assert_eq!(fill(&mut self.words()[pos..pos + needed]) as usize, needed);
        }
        self.count += needed;
        Some(())
    }
}

fn dimensions(cols: usize, rows: usize, data: &[u8]) -> Option<(u32, u32)> {
    let n = u32::try_from(data.len()).ok()?;
    // No descriptor can address more samples than the actual loan.
    Some((cols.min(n as usize) as u32, rows.min(n as usize) as u32))
}

fn project(list: &mut Spans, band: Band, width: f64, shape: &PlacedShape) -> Option<()> {
    let x = raw(shape.origin.x);
    let top = band.top - raw(shape.origin.y);
    let bottom = band.bottom - raw(shape.origin.y);
    let margin = raw(shape.shape_margin).max(0.);
    let wrap = match shape.wrap_flow {
        WrapFlow::Both => 0,
        WrapFlow::Start => 1,
        WrapFlow::End => 2,
        WrapFlow::Clear => 3,
    };
    match &shape.shape {
        ShapeOutside::Inset { rect: r, radii } => list.push(
            k::inset(
                raw(r.x),
                raw(r.y),
                raw(r.width),
                raw(r.height),
                top,
                bottom,
                margin,
                x,
                width,
                wrap,
                &corners(*radii),
            )
            .unwrap(),
        ),
        ShapeOutside::Circle { cx, cy, r } => list.push(
            k::curved(
                raw(*cx),
                raw(*cy),
                raw(*r),
                raw(*r),
                top,
                bottom,
                margin,
                x,
                width,
                wrap,
                true,
            )
            .unwrap(),
        ),
        ShapeOutside::Ellipse { cx, cy, rx, ry } => list.push(
            k::curved(
                raw(*cx),
                raw(*cy),
                raw(*rx),
                raw(*ry),
                top,
                bottom,
                margin,
                x,
                width,
                wrap,
                false,
            )
            .unwrap(),
        ),
        ShapeOutside::AlphaMask {
            width: cols,
            height,
            threshold,
            data,
        } => {
            let (stride, rows) = dimensions(*cols, *height, data)?;
            let mut cursor = 0;
            loop {
                let pos = list.count;
                let space = list.words().len() - pos - 1;
                let status = k::mask(
                    data,
                    stride,
                    rows,
                    *threshold,
                    top,
                    bottom,
                    margin,
                    x,
                    width,
                    wrap,
                    cursor,
                    &mut list.words()[pos..pos + space],
                )
                .unwrap();
                let written = status as u32 as usize;
                assert!(written <= space);
                list.count += written;
                let token = (status >> 32) as u32;
                if token == 0 {
                    return Some(());
                }
                let next = token - 1;
                assert!(
                    written == space
                        && (space == 0 || next > cursor)
                        && (next as usize) < data.len()
                );
                // All previous spans are initialized. End the loan before
                // growing. Retry only the first run that did not fit.
                list.reserve(list.count.max(1))?;
                cursor = next;
            }
        }
        ShapeOutside::Polygon { points, even_odd } => {
            if points.len() > i32::MAX as usize {
                return None;
            }
            let mut rows = Vec::new();
            let mut ok = Some(());
            polygon::slabs(points, Band { top, bottom }, margin, |lo, hi, crossings| {
                if ok.is_none() || crossings.len() < 2 {
                    return;
                }
                rows.clear();
                rows.extend(crossings.iter().map(|&(at_x, e)| {
                    let slope = e.dx() / e.dy();
                    let tangent = if margin == 0. {
                        0.
                    } else {
                        margin * (slope / slope.hypot(1.))
                    };
                    k::Crossing {
                        at_x,
                        x: e.low[0],
                        y: e.low[1],
                        dx: e.dx(),
                        dy: e.dy(),
                        tangent,
                        winding: e.winding,
                    }
                }));
                ok = list.append(|out| {
                    k::slab_spans(
                        &rows, *even_odd, lo, hi, top, bottom, margin, x, width, wrap, out,
                    )
                    .unwrap()
                });
            });
            ok
        }
    }
}

/// Subtract the union of outward-rounded exclusion intervals from a band.
pub fn free_inline_segments(
    container_inline: LayoutUnit,
    band_top: LayoutUnit,
    band_bottom: LayoutUnit,
    shapes: &[PlacedShape],
) -> Vec<(LayoutUnit, LayoutUnit)> {
    if container_inline <= LayoutUnit::ZERO || band_bottom <= band_top {
        return Vec::new();
    }
    let mut list = Spans::default();
    let band = Band {
        top: raw(band_top),
        bottom: raw(band_bottom),
    };
    for shape in shapes {
        if project(&mut list, band, raw(container_inline), shape).is_none() {
            return rust_free_inline_segments(container_inline, band_top, band_bottom, shapes);
        }
    }
    let n = list.count;
    let words = &mut list.words()[..=n];
    words[..n].sort_unstable();
    let m = k::gaps(container_inline.raw() as u32, n as u32, words).unwrap() as usize;
    if m == u32::MAX as usize || m > words.len() {
        return rust_free_inline_segments(container_inline, band_top, band_bottom, shapes);
    }
    words[..m]
        .iter()
        .map(|&s| {
            (
                LayoutUnit::from_raw((s >> 32) as i32),
                LayoutUnit::from_raw(s as i32),
            )
        })
        .collect()
}

/// Return the next representable exclusion edge strictly after the cursor.
pub fn next_band_y(cursor: LayoutUnit, shapes: &[PlacedShape]) -> Option<LayoutUnit> {
    let y = cursor.raw();
    let mut best = i32::MIN;
    for shape in shapes {
        let base = raw(shape.origin.y);
        let m = raw(shape.shape_margin).max(0.);
        best = match &shape.shape {
            ShapeOutside::Inset { rect, radii } => k::inset_edge(
                y,
                best,
                base,
                raw(rect.y),
                raw(rect.width),
                raw(rect.height),
                m,
                &corners(*radii),
            )
            .unwrap(),
            ShapeOutside::Circle { cy, r, .. } if r.raw() > 0 => {
                k::interval_edge(y, best, base, raw(*cy) - raw(*r), raw(*cy) + raw(*r), m).unwrap()
            }
            ShapeOutside::Ellipse { cy, rx, ry, .. } if rx.raw() > 0 && ry.raw() > 0 => {
                k::interval_edge(y, best, base, raw(*cy) - raw(*ry), raw(*cy) + raw(*ry), m)
                    .unwrap()
            }
            ShapeOutside::Polygon { points, .. } if points.len() >= 3 => {
                let mut coords = [0; 32];
                let mut prev = best;
                for part in points.chunks(coords.len()) {
                    for (out, p) in coords.iter_mut().zip(part) {
                        *out = p.y.raw();
                    }
                    prev = k::vertex_edge(y, prev, base, m, &coords[..part.len()]).unwrap();
                }
                prev
            }
            ShapeOutside::AlphaMask {
                width,
                height,
                threshold,
                data,
            } => {
                let Some((stride, rows)) = dimensions(*width, *height, data) else {
                    return rust_next_band_y(cursor, shapes);
                };
                k::mask_edge(y, best, base, m, data, stride, rows, *threshold).unwrap()
            }
            _ => best,
        }
    }
    (best != i32::MIN).then(|| LayoutUnit::from_raw(best))
}

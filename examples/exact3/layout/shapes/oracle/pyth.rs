// Independent targeted family. At top=y+margin the descending edge's
// exact right reach is x+margin*(c-a)/b, integral when margin=k*b.
// Mirror and reverse to stress both endpoints and winding directions.
use super::{same, unit, LayoutPoint, PlacedShape, ShapeOutside, LOG};
pub fn run(near: bool) {
    let mut seed = 12u64;
    let mut draw = |limit: i32| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % (limit as u64)) as i32
    };
    for i in 0..3_000_000 {
        let m = 2 + draw(48);
        let n = 1 + draw(m - 1);
        let (mut a, mut b) = (m * m - n * n, 2 * m * n);
        if i & 1 != 0 {
            std::mem::swap(&mut a, &mut b);
        }
        let k = 1 + draw(60);
        let scale = 1 + draw(90);
        let (x, y) = (draw(4000) - 2000, draw(4000) - 2000);
        let sign = if i & 2 == 0 { 1 } else { -1 };
        let mut vertices = [
            (x, y),
            (x - scale * a, y + scale * b),
            (x - scale * a - 1 - draw(130000), y + draw(80000)),
        ];
        if i & 4 != 0 {
            vertices.reverse();
        }
        let points = vertices
            .into_iter()
            .map(|(x, y)| LayoutPoint {
                x: unit(sign * x),
                y: unit(y),
            })
            .collect();
        let mut s = PlacedShape::new(ShapeOutside::Polygon {
            points,
            even_odd: i & 8 != 0,
        });
        let shifted = 400000 + draw(50000);
        s.origin.x = unit(if near { 0 } else { shifted });
        s.shape_margin = unit(k * b);
        let top = y + k * b;
        same(900000, top, top + 1 + draw(250), &[s]);
    }
    LOG.with_borrow(|log| println!("targeted {} bands, {} edges", log.count, 2 * log.count));
}

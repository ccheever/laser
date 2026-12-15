// Lossless representation for the Rust records, shared by the observer
// and the thin adapter. Each offset is measured in f64 cells.
#[derive(Default)]
struct Rows {
    frames: Vec<f64>,
    values: Vec<f64>,
    curves: Vec<f64>,
}
impl Rows {
    fn curve(&mut self, e: &Easing) -> usize {
        use Easing::*;
        let at = self.curves.len();
        let mut data = [0.; 8];
        let mut stops = &[][..];
        data[0] = match e {
            Linear => 0.,
            Ease => 1.,
            EaseIn => 2.,
            EaseOut => 3.,
            EaseInOut => 4.,
            CubicBezier { x1, y1, x2, y2 } => {
                data[3..7].copy_from_slice(&[*x1, *y1, *x2, *y2]);
                5.
            }
            Steps { count, position } => {
                data[1] = *count as f64;
                data[2] = *position as u8 as f64;
                6.
            }
            PiecewiseLinear(s) => {
                stops = s;
                data[7] = s.len() as f64;
                7.
            }
        };
        self.curves.extend(data);
        self.curves
            .extend(stops.iter().flat_map(|s| [s.input, s.output]));
        at
    }

    fn entries(&mut self, list: &[(Property, Value)]) {
        for (p, v) in list {
            self.values
                .extend([*p as u8 as f64, v.x, v.y, v.z, v.w, v.oklab as u8 as f64]);
        }
    }
    fn new(frames: &Keyframes, e: &Easing) -> Self {
        let mut s = Rows::default();
        s.curve(e);
        for f in frames.0.iter() {
            let at = f.easing.as_ref().map_or(0, |e| s.curve(e));
            s.frames.extend([
                f.offset,
                at as f64,
                s.values.len() as f64,
                f.values.len() as f64,
                f.dark.len() as f64,
            ]);
            s.entries(&f.values);
            s.entries(&f.dark);
        }
        s
    }
}

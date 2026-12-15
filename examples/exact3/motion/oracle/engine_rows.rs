// Exact bits of the slot and its two timing functions. This codec is
// shared by the private recorder and the facade.
struct EngineRow {
    data: [f64; 64],
    old: Vec<f64>,
    new: Vec<f64>,
    flags: u32,
}
fn selector(t: &Transition) -> u32 {
    match t.property {
        crate::TransitionProperty::Property(p) => p as u32,
        crate::TransitionProperty::All => 29,
        crate::TransitionProperty::BorderColor => 30,
    }
}
fn write_curve(t: &crate::TimingFunction, row: &mut [f64]) -> Vec<f64> {
    use crate::Easing::*;
    let mut values = Vec::new();
    row[0] = match t {
        crate::TimingFunction::Spring(c) => {
            row[3..6].copy_from_slice(&[c.stiffness, c.damping, c.mass]);
            8.
        }
        crate::TimingFunction::Easing(e) => match e {
            Linear => 0.,
            Ease => 1.,
            EaseIn => 2.,
            EaseOut => 3.,
            EaseInOut => 4.,
            CubicBezier { x1, y1, x2, y2 } => {
                row[3..7].copy_from_slice(&[*x1, *y1, *x2, *y2]);
                5.
            }
            Steps { count, position } => {
                row[1] = *count as f64;
                row[2] = *position as u8 as f64;
                6.
            }
            PiecewiseLinear(stops) => {
                row[7] = stops.len() as f64;
                values.extend(stops.iter().flat_map(|s| [s.input, s.output]));
                7.
            }
        },
    };
    values
}
fn write_value(data: &mut [f64], at: usize, v: Value) {
    data[at..at + 5].copy_from_slice(&[v.x, v.y, v.z, v.w, v.oklab as u8 as f64]);
}
fn unpack_value(r: &[f64]) -> Value {
    Value {
        x: r[0],
        y: r[1],
        z: r[2],
        w: r[3],
        oklab: r[4] != 0.,
    }
}
impl EngineRow {
    fn new(slot: Option<&Slot>) -> Self {
        let mut data = [0.; 64];
        let mut flags = 0;
        let mut old = Vec::new();
        if let Some(slot) = slot {
            flags |= 1;
            write_value(&mut data, 0, slot.target);
            write_value(&mut data, 5, slot.presented());
            flags |= (slot.live.is_some() as u32) << 1;
            flags |= match slot.owner() {
                None => 0,
                Some(Owner::Held(_)) => 4,
                Some(Owner::Returning(_)) => 8,
            };
            if let Some(r) = slot.running() {
                flags |= 16;
                write_value(&mut data, 20, r.from);
                write_value(&mut data, 25, r.to);
                write_value(&mut data, 30, r.reversing_adjusted_start);
                data[40] = r.start;
                data[42] = r.reversing_shortening;
                data[43] = r.pending.unwrap_or(f64::NAN);
                let t = match &r.curve {
                    Curve::Spring {
                        config,
                        velocity,
                        settle,
                    } => {
                        write_value(&mut data, 35, *velocity);
                        data[41] = *settle;
                        crate::TimingFunction::Spring(*config)
                    }
                    Curve::Easing { easing, duration } => {
                        data[41] = *duration;
                        crate::TimingFunction::Easing(easing.clone())
                    }
                };
                old = write_curve(&t, &mut data[45..53]);
                data[44] = data[45];
            }
        }
        Self {
            data,
            old,
            new: vec![],
            flags,
        }
    }
    fn change(
        &mut self,
        c: Change,
        cause: LayoutCause,
        still: bool,
        pending: bool,
        explicit: bool,
        matched: Option<&Transition>,
        active: Option<&Transition>,
    ) {
        write_value(&mut self.data, 10, c.value);
        if let Some(v) = c.velocity {
            self.flags |= 32;
            write_value(&mut self.data, 15, v);
        }
        self.flags |= ((cause == LayoutCause::Environment) as u32) << 6;
        self.flags |= (still as u32) << 7;
        self.flags |= (pending as u32) << 8;
        self.flags |= (matched.is_some() as u32) << 9;
        self.flags |= (explicit as u32) << 10;
        self.flags |= (matched.is_some_and(|t| t.starts()) as u32) << 11;
        if let Some(t) = active {
            self.data[53] = selector(t) as f64;
            self.data[54] = t.duration;
            self.data[55] = t.delay;
            self.new = write_curve(&t.timing, &mut self.data[56..64]);
        }
    }
}

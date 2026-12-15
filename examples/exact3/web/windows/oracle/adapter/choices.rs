#[derive(Default)]
struct Words {
    text: Vec<u8>,
    spans: Vec<crate::windows_k::WebWindowsWord>,
}
impl Words {
    fn push(&mut self, s: &str) -> u32 {
        self.spans.push(crate::windows_k::WebWindowsWord {
            start: self.text.len() as u32,
            size: s.len() as u32,
        });
        self.text.extend_from_slice(s.as_bytes());
        self.spans.len() as u32
    }
    fn ordered(&self) -> (Vec<u32>, Vec<u32>) {
        let mut order = vec![0; self.spans.len()];
        let mut ranks = vec![0; self.spans.len()];
        let n = crate::windows_k::web_height_words(&self.text, &self.spans, &mut order, &mut ranks)
            .unwrap();
        order.truncate(n.try_into().unwrap());
        (order, ranks)
    }
}

// Convert transitions supplied by the public interface to numeric motion
// rows. Unused timing slots are zero for every variant.
fn encode_transitions(value: &Transitions) -> Vec<f64> {
    use exact_motion::Easing::*;
    let mut data = Vec::new();
    for t in &value.0 {
        data.extend([selector(t.property) as f64, t.duration, t.delay]);
        let mut args = [0.; 8];
        args[0] = match &t.timing {
            TimingFunction::Spring(c) => {
                args[3] = c.stiffness;
                args[4] = c.damping;
                args[5] = c.mass;
                8.
            }
            TimingFunction::Easing(e) => match e {
                Linear => 0.,
                Ease => 1.,
                EaseIn => 2.,
                EaseOut => 3.,
                EaseInOut => 4.,
                CubicBezier { x1, y1, x2, y2 } => {
                    args[3..7].copy_from_slice(&[*x1, *y1, *x2, *y2]);
                    5.
                }
                Steps { count, position } => {
                    args[1] = *count as f64;
                    args[2] = *position as u8 as f64;
                    6.
                }
                PiecewiseLinear(stops) => {
                    args[7] = stops.len() as f64;
                    7.
                }
            },
        };
        data.extend(args);
        if let TimingFunction::Easing(PiecewiseLinear(stops)) = &t.timing {
            for stop in stops {
                data.extend([stop.input, stop.output]);
            }
        }
    }
    data
}
impl HeightDrags {
    fn append(&mut self, value: &Transitions) {
        let data = encode_transitions(value);
        self.spans.push(crate::windows_k::WebWindowsWord {
            start: self.data.len() as u32,
            size: data.len() as u32,
        });
        self.data.extend(data);
    }
    fn choices(&self, row: &crate::windows_k::WebWindowsTarget) -> Vec<Transitions> {
        self.spans[row.first as usize..][..row.count as usize]
            .iter()
            .map(|s| decode_transitions(&self.data[s.start as usize..][..s.size as usize]))
            .collect()
    }
    fn find_choice(&self, t: &Transitions) -> Option<usize> {
        let n = crate::windows_k::web_height_find_choice(
            &self.targets,
            &self.data,
            &self.spans,
            &encode_transitions(t),
        )
        .unwrap();
        usize::try_from(n).unwrap().checked_sub(1)
    }
}

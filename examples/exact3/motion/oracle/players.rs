#[cfg(test)]
mod players_probe {
    use super::*;
    use crate::{Animations, Keyframes};
    pub(super) fn bit(v: bool) -> f64 {
        v as u8 as f64
    }
    pub(super) fn emit(id: u8, x: &[f64]) {
        let mut raw = vec![id, x.len().try_into().unwrap()];
        for element in x {
            raw.extend(element.to_bits().to_le_bytes());
        }
        println!(
            "PLAYER {}",
            raw.iter().map(|b| format!("{b:02x}")).collect::<String>()
        );
    }
    fn row(p: &AnimationPlay) -> [f64; 6] {
        [
            p.start,
            p.hold.unwrap_or_default(),
            bit(p.hold.is_some()),
            bit(p.dark),
            p.pending.unwrap_or(f64::NAN),
            bit(p.clock_wait),
        ]
    }
    fn name(r: &mut Vec<f64>, s: &str) {
        r.push(s.len() as f64);
        r.extend(s.bytes().map(|c| c as f64));
    }
    pub(super) fn record(
        old: &[AnimationPlay],
        used: &[bool],
        index: Option<usize>,
        play: &AnimationPlay,
        now: f64,
        frame: bool,
        bound: bool,
        clock: bool,
        dark: bool,
        join: f64,
    ) {
        let mut args = vec![old.len() as f64, index.map_or(-1., |i| i as f64)];
        name(&mut args, &play.animation.name);
        for (p, u) in old.iter().zip(used) {
            args.push(bit(*u));
            name(&mut args, &p.animation.name);
        }
        emit(0, &args);
        let mut args = vec![
            now,
            bit(frame),
            bit(bound),
            bit(clock),
            bit(dark),
            bit(play.animation.paused),
            join,
        ];
        args.extend(row(play));
        if let Some(i) = index {
            args.extend(row(&old[i]));
        }
        emit(1, &args);
    }
    pub(super) fn compare(
        old: &[AnimationPlay],
        new: &[AnimationPlay],
        now: f64,
        bound: bool,
        resumed: bool,
    ) {
        let mut args = vec![
            now,
            bit(bound),
            bit(resumed),
            old.len() as f64,
            new.len() as f64,
        ];
        args.extend(old.iter().flat_map(row));
        args.extend(new.iter().flat_map(row));
        for (o, n) in old.iter().zip(new) {
            let mut a = o.animation.clone();
            a.paused = n.animation.paused;
            args.push(bit(a == n.animation));
        }
        emit(2, &args);
    }
    pub(super) fn tick(
        plays: &[AnimationPlay],
        now: f64,
        forced: bool,
        culled: bool,
        lowered: &[bool; Property::SLOTS],
        active: bool,
        dirty: Option<(u32, u32)>,
    ) {
        let lower = lowered
            .iter()
            .enumerate()
            .fold(0u32, |m, (i, b)| m | ((*b as u32) << i));
        let (prior, next) = dirty.unwrap_or_default();
        let mut args = vec![
            now,
            bit(forced),
            bit(culled),
            lower as f64,
            bit(active),
            bit(dirty.is_some()),
            prior as f64,
            next as f64,
        ];
        for p in plays {
            let properties = p
                .animation
                .keyframes
                .properties()
                .iter()
                .fold(0u32, |m, p| m | (1 << (*p as u32)));
            args.extend(row(p));
            args.extend([
                properties as f64,
                p.animation.end_time(),
                p.local(now),
                p.end_at(now),
            ]);
        }
        emit(3, &args);
    }
    impl Engine {
        fn trace_scroll(&mut self, node: u64, x: f64, y: f64) {
            // Observe whether an offset edit was published, even without consumers.
            let prior = self.trace_scroll_value(node);
            self.set_scroll_offset(node, x, y);
            let next = self.trace_scroll_value(node);
            let [a, b] = prior.unwrap_or_default();
            emit(7, &[x, y, bit(prior.is_some()), a, b, bit(prior != next)]);
        }
        fn trace_exit(&mut self, node: u64, exit: &Animations) -> Result<f64, EngineError> {
            let before = self.animation_plays(node).len();
            let now = self.sample_time();
            let answer = self.play_exit(node, exit);
            if let Ok(end) = answer {
                for p in &self.animation_plays(node)[before..] {
                    let mut args = vec![
                        now,
                        exit.end_time(),
                        bit(self.start_on_frame),
                        bit(p.dark),
                        end,
                    ];
                    args.extend(row(p));
                    emit(8, &args);
                }
            }
            answer
        }
    }
    #[test]
    fn extra_inputs() {
        let mut engine = Engine::new();
        let mut seed = 195332u64;
        let mut rand = || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            seed
        };
        let mut a =
            keyframed("a 1s, a 2s, b 3s @keyframes a{to{opacity:0}} @keyframes b{to{opacity:1}}")
                .unwrap();
        for i in 0..72 {
            let bits = rand() >> 40;
            engine.set_lowered_properties(if bits & 1 == 0 {
                &[Property::Opacity]
            } else {
                &[]
            });
            engine.set_node_sampled(7, bits & 2 != 0);
            engine.set_visible(7, bits & 4 != 0);
            engine.set_dark(bits & 8 != 0, bits & 16 != 0);
            engine.set_start_on_frame(bits & 32 != 0, i as f64).unwrap();
            a.0.rotate_right((bits % 3) as usize);
            for (j, item) in a.0.iter_mut().enumerate() {
                item.paused = bits & (64 << j) != 0;
            }
            engine.set_animations(7, &a).unwrap();
            engine.advance(i as f64).unwrap();
            if bits & 512 != 0 {
                engine.present_frame(i as f64 + 0.25).unwrap();
            }
            engine.frame();
        }
        for x in [1., 1., f64::NAN, 0., -0., f64::INFINITY] {
            engine.trace_scroll(0, x, 3.);
        }
    }
    // CASES
}

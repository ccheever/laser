//! Deadline requests against borrowed animation tracks.
use super::{base, k, Curve, Engine};
use crate::Easing;
impl Engine {
    /// Earliest time any sampled value can change.
    pub fn next_change(&self) -> Option<f64> {
        (self.links.next_change)(self)
    }
    pub(super) fn next_change_full(&self) -> Option<f64> {
        let now = self.sample_time();
        let mut wakes = vec![];
        for key in &self.running {
            let Some(run) = self.slots.get(key).and_then(|s| s.running()) else {
                continue;
            };
            let (count, duration) = match &run.curve {
                Curve::Easing {
                    easing: Easing::Steps { count, .. },
                    duration,
                } => (*count as u32, *duration),
                _ => (0, 0.),
            };
            wakes.push(
                k::motion_schedule_run(
                    now,
                    run.start,
                    run.pending.is_some(),
                    count,
                    duration,
                    run.end_at(now),
                )
                .unwrap(),
            );
        }
        for &node in &self.animating {
            for play in &self.animations[&node] {
                for p in play.animation.keyframes.properties() {
                    match k::motion_schedule_request(
                        self.culled.contains(&node),
                        self.lowered_for(node, p),
                        play.hold.is_some(),
                        play.pending.is_some(),
                        play.animation.end_time(),
                    )
                    .unwrap()
                    {
                        0 => (),
                        1 => wakes.push(now),
                        2 => {
                            if let Some(local) =
                                self.target(node, p).or_else(|| base(p)).and_then(|v| {
                                    play.animation.next_change(play.local(now), p, v, play.dark)
                                })
                            {
                                wakes
                                    .push(k::motion_schedule_play(now, play.start, local).unwrap());
                            }
                        }
                        _ => unreachable!(),
                    }
                }
            }
        }
        let next = k::motion_engine_next_change(now, self.clock_pending(), &wakes).unwrap();
        next.present.then_some(next.value)
    }
}

#[cfg(test)]
mod nested {
    use super::*;
    use exact_scene::text::{Paragraph, TextRun};
    use std::rc::{Rc, Weak};

    struct Host {
        cache: Weak<CachedMeasure<Host>>,
        calls: Cell<u32>,
        same_key: bool,
    }

    fn ask(cache: &CachedMeasure<Host>, name: &str) -> Metrics {
        let style = ResolvedStyle::initial();
        cache.measure(&Measurement {
            runs: &[TextRun::new(name, style)],
            paragraph: Paragraph::initial(style),
            width: AxisOffer::MinContent,
            height: AxisOffer::MaxContent,
            exclusions: &[],
            atoms: Default::default(),
        })
    }

    impl AndroidMeasure for Host {
        fn measure(&self, _: &str, _: f32, _: u16, _: f32, _: bool, _: f32) -> Metrics {
            let call = self.calls.get() + 1;
            self.calls.set(call);
            if call == 1 {
                let key = if self.same_key { "outer" } else { "inner" };
                assert_eq!(ask(&self.cache.upgrade().unwrap(), key).width, 2.);
            }
            Metrics {
                width: call as f32,
                height: 7.,
                baseline: 3.,
            }
        }
    }

    #[test]
    fn reentrant_measurement_can_publish_before_its_caller() {
        for same_key in [true, false] {
            let cache = Rc::new_cyclic(|weak| {
                CachedMeasure::new(Host {
                    cache: weak.clone(),
                    calls: Cell::new(0),
                    same_key,
                })
            });
            assert_eq!(ask(&cache, "outer").width, 1.);
            assert_eq!(cache.clock.get(), 2);
            assert_eq!(ask(&cache, "outer").width, 1.);
            if !same_key {
                assert_eq!(ask(&cache, "inner").width, 2.);
            }
            assert_eq!(cache.inner.calls.get(), 2);
            assert_eq!(cache.cache.borrow().len(), if same_key { 1 } else { 2 });
        }
    }
}

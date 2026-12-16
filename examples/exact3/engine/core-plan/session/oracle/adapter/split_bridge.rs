use exact_core_eval::routes::ViewportGeometry as SplitGeometry;

fn split_pair(geometry: Option<SplitGeometry>) -> [u64; 2] {
    geometry.map_or([0, 0], |g| [
        1<<63 | u64::from(g.dual_screen)<<32 | u64::from(g.hinge.is_some())<<33 | u64::from(g.width_px),
        g.hinge.map_or(0, |h| u64::from(h.x_px) | u64::from(h.width_px)<<32),
    ])
}

impl Port {
    pub(super) fn split_initial(&self, geometry: Option<SplitGeometry>) {
        let mut words = [0; 10];
        words[..2].copy_from_slice(&split_pair(geometry));
        assert_eq!(self.call(210, &mut words), 0);
    }

    pub(super) fn split_current(&self) -> Option<SplitGeometry> {
        let mut words = [0; 10];
        assert_eq!(self.call(211, &mut words), 0);
        let [bits, hinge, ..] = words;
        (bits != 0).then(|| SplitGeometry {
            width_px: bits as u32, dual_screen: bits & (1<<32) != 0,
            hinge: (bits & (1<<33) != 0).then_some(exact_core_eval::routes::HingeRect {
                x_px: hinge as u32, width_px: (hinge>>32) as u32,
            }),
        })
    }

    pub(super) fn split_offer(&self, geometry: SplitGeometry, routes: bool) -> bool {
        let mut words = [0; 10];
        words[..2].copy_from_slice(&split_pair(Some(geometry)));
        words[2] = routes.into();
        assert_eq!(self.call(212, &mut words), 0);
        words[0] != 0
    }

    pub(super) fn split_resize(&self, offered: Option<SplitGeometry>, router: bool,
                               whole: bool, width: i32) -> Option<SplitGeometry> {
        let mut words = [0; 10];
        words[..2].copy_from_slice(&split_pair(offered));
        words[2] = router.into();
        words[3] = whole.into();
        words[4] = width as u32 as u64;
        assert_eq!(self.call(213, &mut words), 0);
        (words[0] != 0).then(|| self.split_current().unwrap())
    }

    pub(super) fn split_finish(&self, accepted: bool) {
        let mut words = [0; 10];
        words[0] = accepted.into();
        assert_eq!(self.call(214, &mut words), 0);
    }
}

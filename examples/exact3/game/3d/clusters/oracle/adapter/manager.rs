// Execute typed registration and buffer requests and translate the two
// sides of the render-core callback boundary.
use g3_native as k;
include!("lamp_class.rs");

#[cfg(debug_assertions)]
fn seed_tag(seed: ClusterFault) -> u32 {
    use ClusterFault::*;
    match seed {
        EveryFrame => 1,
        AdmitEveryFrame => 2,
        Instances => 3,
        TickPose => 4,
        NoFalloff => 5,
        NoCone => 6,
        IntensitySquared => 7,
    }
}
#[cfg(debug_assertions)]
fn install_seed(enabled: bool, seed: ClusterFault) -> ClusterFault {
    use ClusterFault::*;
    match k::g3_lamp_seed(enabled, seed_tag(seed)).unwrap().tag {
        1 => EveryFrame,
        2 => AdmitEveryFrame,
        3 => Instances,
        4 => TickPose,
        5 => NoFalloff,
        6 => NoCone,
        7 => IntensitySquared,
        0 => panic!("enable lamps"),
        _ => unreachable!(),
    }
}

impl Lamps {
    fn fault(&self) -> k::G3ClusterFault {
        #[cfg(debug_assertions)]
        let tag = self.seed.map_or(0, seed_tag);
        #[cfg(not(debug_assertions))]
        let tag = 0;
        k::G3ClusterFault { tag }
    }
    fn view_loan(&mut self, view: ViewId, forget: bool) -> usize {
        self.ids.resize(self.views.len() + 2, 0);
        let slot = k::g3_lamp_view(view.0, forget, &mut self.ids).unwrap();
        assert_ne!(slot, u32::MAX - 1);
        if self.ids[0] as usize > self.views.len() {
            self.views.push(Grid::new());
        } else if (self.ids[0] as usize) < self.views.len() {
            self.views.remove(slot as usize);
        }
        slot as usize
    }
}
#[cfg(debug_assertions)]
fn counters(a: ClusterWork, b: ClusterWork, extra: u64, reset: bool) -> ClusterWork {
    fn wire(w: ClusterWork) -> k::G3ClusterWork {
        let ClusterWork {
            visited,
            reached,
            written,
            bytes,
            candidates,
            allocations,
            writes,
        } = w;
        k::G3ClusterWork {
            visited,
            reached,
            written,
            bytes,
            candidates,
            allocations,
            writes,
        }
    }
    let k::G3ClusterWork {
        visited,
        reached,
        written,
        bytes,
        candidates,
        allocations,
        writes,
    } = k::g3_lamp_work(&wire(a), &wire(b), extra, reset).unwrap();
    ClusterWork {
        visited,
        reached,
        written,
        bytes,
        candidates,
        allocations,
        writes,
    }
}
pub(crate) static HOOKS: Hooks = Hooks {
    register: |r| {
        let arg = |i| k::g3_lamp_registration(i).unwrap();
        for i in [1, 2] {
            match arg(i) {
                1 => r.look::<Lamp>(),
                2 => r.look::<Spot>(),
                _ => unreachable!(),
            }
        }
        for i in [3, 5] {
            r.frame_buffer(arg(i), u64::from(arg(i + 1)), Stages::Fragment);
        }
    },
    sync: Lamps::sync,
    frame: Lamps::frame,
    socket_frame: None,
    #[cfg(not(exact_baked_shaders))]
    text: |lamps, text| {
        let local = crate::text::shader!("clusters.wgsl").as_bytes();
        let mut src = std::mem::take(text).into_bytes();
        for stage in 0..3 {
            let capacity = k::g3_lamp_capacity(
                stage,
                src.len().try_into().unwrap(),
                local.len().try_into().unwrap(),
            )
            .unwrap();
            assert_ne!(capacity, u32::MAX);
            let mut dst = vec![0; capacity as usize];
            let len = k::g3_lamp_text(stage, lamps.fault(), &src, local, &mut dst).unwrap();
            assert!(len <= capacity);
            dst.truncate(len as usize);
            src = dst;
        }
        *text = String::from_utf8(src).unwrap();
    },
    report: |p, v| {
        let mut view = [0; 20];
        view[..16].copy_from_slice(&v.matrix().map(f32::to_bits));
        view[16..].copy_from_slice(&v.viewport());
        let t = p.pose.translation;
        let point = [t.x, t.y, t.z].map(f32::to_bits);
        let mut r = [0; 6];
        match k::g3_lamp_report(p.record.sort, &view, &point, p.record.words[0], &mut r).unwrap() {
            0 => Some(
                Placed::new(
                    [r[0], r[1], r[2], r[3]].map(f32::from_bits),
                    f32::from_bits(r[4]),
                )
                .tint(r[5].to_le_bytes()),
            ),
            1 => None,
            _ => unreachable!(),
        }
    },
    forget: |s, v| {
        s.view_loan(v, true);
    },
};

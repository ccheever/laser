impl SwiftHooks {
    pub(super) fn emit(&self, out: &mut String) {
        use crate::build::swift_link::k;
        let mut reference = out.clone();
        self.stock_emit(&mut reference);
        let mut scratch = Vec::new();
        let mut dst = vec![0; 512];
        let flags = self.swift_bits();
        let splits = self.split_cells();
        let routes = self.route_bytes();
        let contacts = self.contacts();
        loop {
            scratch.resize(dst.len(), 0);
            let n = k::at_swift_job(
                &flags,
                0,
                &splits,
                &routes,
                self.auth.as_deref().unwrap_or("").as_bytes(),
                self.world_surface.as_deref().unwrap_or("").as_bytes(),
                &contacts,
                &mut scratch,
                &mut dst,
            )
            .unwrap();
            if n >= 0 {
                out.push_str(std::str::from_utf8(&dst[..n as usize]).unwrap());
                break;
            }
            let needed = u32::try_from(-n).unwrap() as usize;
            assert!(needed > dst.len());
            dst.resize(
                needed
                    .max(dst.len().saturating_mul(2))
                    .min(u32::MAX as usize),
                0,
            );
        }
        assert_eq!(out, &reference);
    }
}

#[test]
fn link_provider_catalogue() {
    use crate::build::swift_link::k;
    for n in 0u32..32 {
        let f = |bit: u32| (n & (1u32 << bit)) != 0;
        let rust = scene_catalogue(f(0), f(1), f(2), f(3), f(4));
        let mut dst = [0; 256];
        let size = k::at_scene_catalogue(f(0), f(1), f(2), f(3), f(4), &mut dst).unwrap();
        assert_eq!(&dst[..size as usize], rust.as_bytes());
    }
}

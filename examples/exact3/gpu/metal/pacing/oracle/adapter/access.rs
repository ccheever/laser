    pub(super) fn pacer(&self, surface: SurfaceId) -> Result<&Pacer, String> {
        self.lookup_pacer(surface, false)
    }

    fn lookup_pacer(&self, surface: SurfaceId, probe: bool) -> Result<&Pacer, String> {
        let surface = self.layers.get(&surface);
        let kind = surface.map_or(0, |s| s.pacing.kind());
        match gm_pacing_device::gm_pacing_access(surface.is_some(), kind, probe).unwrap() {
            0 => Ok(surface.unwrap().pacing.pacer().unwrap()),
            1 => Err("Metal layer is not attached".into()),
            2 => Err("Metal layer is not paced; fix: call pace_metal_layer".into()),
            _ => unreachable!(),
        }
    }

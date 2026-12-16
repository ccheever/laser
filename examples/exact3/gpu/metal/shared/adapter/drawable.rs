    fn drawable_loan(&self) -> (u32, Option<&Obj<dyn CAMetalDrawable>>) {
        match &self.source {
            NextDrawable::NextFromLayer => (0, None),
            NextDrawable::DisplayLink(d) => (1, d.as_ref()),
            NextDrawable::Paced(p) => (2, p.drawable.as_ref().map(|d| &d.0)),
        }
    }
    fn next_drawable(&self) -> Option<Obj<dyn CAMetalDrawable>> {
        // Retain under the lock and release the guard before calling Metal.
        let held = self.held(|slot| {
            slot.as_ref().map(|p| p.drawable.as_ref().map(|d| d.0.clone()))
        }).flatten();
        let tag = match &held { None => 0, Some(None) => 1, Some(Some(_)) => 2 };
        let (source, drawable) = self.drawable_loan();
        let free = tag == 0 && source == 0 && self.pacing.layer_free();
        match gm_surface::gm_surface_drawable(source, tag, drawable.is_some(), free).unwrap() {
            0 => None,
            1 => self.layer.next_drawable(),
            2 => drawable.cloned(),
            3 => held.flatten(),
            _ => unreachable!(),
        }
    }
    pub(super) fn visible(&self) -> bool {
        gm_surface::gm_surface_visible(&self.state).unwrap()
    }
    pub(super) fn drawable_known_missing(&self) -> bool {
        if !self.visible() { return true; }
        #[cfg(exact_world_snapshot)]
        let probe = self.snapshot_sink.as_ref().is_some_and(|s| s.is_offscreen_probe());
        #[cfg(not(exact_world_snapshot))]
        let probe = false;
        let pending = !probe && self.held(|slot| slot.is_some()) == Some(true);
        let (source, drawable) = self.drawable_loan();
        let free = !probe && !pending && source == 0 && self.pacing.layer_free();
        gm_surface::gm_surface_missing(&self.state, source, pending, drawable.is_some(), free, probe).unwrap()
    }
    pub fn fits_pending(&self, pixels: [u32; 2]) -> bool {
        let [w, h] = pixels;
        // Avoid taking the executor lock or reading a texture for an invisible frame.
        if !gm_surface::gm_surface_fits(&self.state, w, h, true, true).unwrap() { return false; }
        let fits = self.held(|slot| {
            slot.as_ref().map(|p| p.matches(pixels).unwrap_or(false))
        }).flatten();
        gm_surface::gm_surface_fits(&self.state, w, h, fits.is_some(), fits.unwrap_or(false)).unwrap()
    }

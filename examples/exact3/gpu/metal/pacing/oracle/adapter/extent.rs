        Self::matches_drawable(self.drawable.as_ref(), [w, h])
    }

    pub(super) fn matches_drawable(
        drawable: Option<&ffi::SendDrawable>,
        [w, h]: [u32; 2],
    ) -> Result<bool, String> {
        let Some(drawable) = drawable else {
            return Ok(gm_pacing::gm_pacing_matches(false, false, 0, 0, w, h).unwrap());
        };
        ffi::native("read the pending drawable extent", || {
            let texture = ffi::drawable_texture(&drawable.0);
            let (width, height) = texture.as_ref().map_or((0, 0), |t| (t.width(), t.height()));
            gm_pacing::gm_pacing_matches(true, texture.is_some(), width as u64, height as u64, w, h).unwrap()
        })
    }
}

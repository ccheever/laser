    pub(super) fn check_size(&self)->Result<(),String> {
        let raw=self.layer.raw();
        match gm_view::gm_surfaces_check_size(self.window_size.is_some(),raw.is_some()).unwrap() {
            0=>Ok(()),
            1=>self.window_size.as_ref().unwrap().check(),
            2=>{
                let size=ffi::native("read drawable size",||raw.unwrap().drawableSize())?;
                if gm_view::gm_surfaces_equal(size.width,size.height,self.state.width.into(),self.state.height.into()).unwrap() {
                    Ok(())
                } else {
                    Err("drawableSize changed outside the executor; fix: disable automatic drawable resizing and reattach the layer".into())
                }
            }
            _=>unreachable!()
        }
    }

type LayoutReply=(gm_surface_slots::GmWindowSize,Option<String>);
pub(super) struct WindowSize(std::sync::Arc<std::sync::OnceLock<LayoutReply>>);

impl WindowSize {
    pub(super) fn request(layer:&ffi::Layer,pixels:[u32;2])->Result<Self,String> {
        let request=Self(Default::default());
        let main=objc2::MainThreadMarker::new();
        if gm_callbacks::gm_on_main(main.is_some()).unwrap()==1 {
            surface::size_view_layer(layer,pixels,main.unwrap())?;
        } else {
            let pending=std::sync::Arc::downgrade(&request.0);
            let layer=layer.clone();
            ffi::on_main(move |main| {
                let result=pending.upgrade();
                let mut row=gm_surface_slots::GmWindowSize {completion:1,..Default::default()};
                if gm_surface_slots::gm_surfaces_issue(&mut row,result.is_some()).unwrap() {
                    let error=surface::size_view_layer(&layer,pixels,main).err();
                    if gm_surface_slots::gm_surfaces_complete(&mut row,error.is_some() as u32).unwrap() {
                        let _=result.unwrap().set((row,error));
                    }
                }
            });
        }
        Ok(request)
    }
    pub(super) fn check(&self)->Result<(),String> {
        let slot=self.0.get();
        let row=slot.map(|s|s.0).unwrap_or_default();
        match gm_surface_slots::gm_surfaces_failure(row).unwrap() {
            0=>Ok(()),
            _=>Err(slot.unwrap().1.as_ref().unwrap().clone()),
        }
    }
}

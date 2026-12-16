    fn apply(&self,layer:&CAMetalLayer,view:bool,restore:bool,
             device:Option<&ProtocolObject<dyn MTLDevice>>,size:Option<CGSize>,pool:usize) {
        let mut batch=[0;6];
        let n=gm_view::gm_surfaces_writes(view,restore,&mut batch).unwrap();
        for op in &batch[..n as usize] {
            match op {
                1637=>layer.setDevice(device),
                1638=>layer.setDrawableSize(size.unwrap()),
                1639=>layer.setPixelFormat(self.format),
                1640=>layer.setColorspace(self.colorspace.as_deref()),
                1641=>layer.setFramebufferOnly(self.framebuffer_only),
                1642=>layer.setAllowsNextDrawableTimeout(self.timeout),
                1643=>layer.setMaximumDrawableCount(pool),
                _=>unreachable!(),
            }
        }
    }
}

pub(super) fn view_config([w,h]:[u32;2])->(MetalSurfaceConfig,usize) {
    let mut c=gm_view::GmSurfaceConfig::default();
    let count=gm_view::gm_surfaces_view(&mut c,w,h).unwrap();
    let format=match c.format {2=>Format::Bgra8Unorm,_=>unreachable!()};
    (MetalSurfaceConfig{width:c.width,height:c.height,format,allows_next_drawable_timeout:c.allows_next_drawable_timeout!=0},count as usize)
}

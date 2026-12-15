
fn aw_host_error(metal:bool)->String {
    let mut buf=[0;96];
    let n=crate::k::aw_host_message(metal,&mut buf).unwrap();
    String::from_utf8(buf[..n as usize].to_vec()).unwrap()
}

#[cfg(target_vendor="apple")]
impl AppleMetalHost {
    fn aw_close(&mut self,d:&mut exact_gpu_metal::MetalDevice,closing:bool)->Option<Closure> {
        let mut op=0;
        let mut lost=false;
        loop {
            op=crate::k::aw_unbind(op,closing,lost).unwrap();
            match op {
                1=>self.executor.unbind(),
                2=>d.detach_surface(SURFACE),
                3=>lost=d.is_lost(),
                4=>return Some(Closure::Released),
                5=>return Some(Closure::DeviceLost),
                6=>return None,
                _=>unreachable!(),
            }
        }
    }
}

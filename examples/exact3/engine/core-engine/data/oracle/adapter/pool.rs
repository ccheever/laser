// Both loans are opaque outside the K owner. Only the ABI transfer spans
// are projected back into the API's owned strings.
#[derive(Default)]
pub(super) struct Messages(Vec<u64>, Vec<u8>);
impl Messages {
    pub(super) fn len(&self) -> usize {
        ce_bindings::ce_data_surface_count(&self.0).unwrap() as usize
    }
    pub(super) fn extend(&mut self, batch: Vec<SurfaceMessage>) {
        for msg in batch {
            loop {
                let need=ce_bindings::ce_data_surface_push(&mut self.0,&mut self.1,
                    msg.target.as_bytes(),msg.text.as_bytes()).unwrap();
                if need==0 {break}
                assert_ne!(need,u64::MAX);
                self.0.resize(self.0.len().max((need>>32) as usize),0);
                self.1.resize(self.1.len().max(need as u32 as usize),0);
            }
        }
    }
    fn drain(&mut self, all:bool)->Vec<SurfaceMessage>{
        let mut spans=vec![0; if all {self.len()+1} else {2}];
        let n=ce_bindings::ce_data_surface_drain(&mut self.0,all,&mut spans).unwrap();
        let string=|lo:u32,hi:u32| String::from_utf8(self.1[lo as usize..hi as usize].to_vec()).unwrap();
        spans[..=n as usize].windows(2).map(|p|{
            let mid=(p[1]>>32) as u32;
            SurfaceMessage{target:string(p[0] as u32,mid),text:string(mid,p[1] as u32)}
        }).collect()
    }
}

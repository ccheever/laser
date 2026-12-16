fn cached(platform: Box<dyn StyledPlatform>) -> Box<dyn StyledPlatform> {
    let mut buckets=crate::bucket_k::host::Session::new(BUCKETS as u32).unwrap();
    for i in 0..BUCKETS { buckets.create(i as u32).unwrap(); }
    Box::new(Labels { platform, hash:RandomState::new(), entries:RefCell::new(buckets) })
}

struct Labels {
    platform: Box<dyn StyledPlatform>,
    hash: RandomState,
    entries: RefCell<crate::bucket_k::host::Session>,
}

impl StyledPlatform for Labels {
    fn measure(&self, request: &Measurement<'_>) -> Metrics {
        let (text,style,inline,start,end):(&str,_,_,_,_)=request.runs.first().map(|run|
            (run.text.as_ref(),crate::text::input(run.style),run.inline.is_some(),
             run.edges.start.to_bits(),run.edges.end.to_bits())).unwrap_or_default();
        let (kind,bits)=crate::text::axis(request.width);
        let key=crate::text::paragraph_input(request.paragraph);
        let code=self.entries.borrow_mut().candidate(0,request.runs.len() as u64,text.len() as u64,
            &style,&key,inline,start,end,crate::text::axis(request.height).0,
            request.exclusions.len() as u64,request.atoms.kinds.len() as u64,request.atoms.faces.len() as u64,kind,bits).unwrap();
        if code==u64::MAX {return self.platform.measure(request);}
        let hash=self.hash.hash_one((text,code as u32,(code>>32) as u32));
        let index=self.entries.borrow_mut().window_slot(0,hash).unwrap();
        let mut dst=[0u32;3];
        if self.entries.borrow_mut().hit(index,text.as_bytes(),&key,kind,bits,&mut dst).unwrap() {
            return Metrics{width:f32::from_bits(dst[0]),height:f32::from_bits(dst[1]),baseline:f32::from_bits(dst[2])};
        }
        let a=self.platform.measure(request);
        self.entries.borrow_mut().commit(index,text.as_bytes(),&key,kind,bits,
            a.width.to_bits(),a.height.to_bits(),a.baseline.to_bits()).unwrap();
        a
    }
}

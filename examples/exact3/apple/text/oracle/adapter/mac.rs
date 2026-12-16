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
        let [run]=request.runs else {return self.platform.measure(request)};
        let flags=1 | (((run.style==request.paragraph.strut) as u32)<<1)
            | ((run.inline.is_none() as u32)<<2) | ((run.edges.is_empty() as u32)<<3)
            | (((request.height==AxisOffer::MaxContent) as u32)<<4)
            | ((request.exclusions.is_empty() as u32)<<5) | (((request.atoms==Default::default()) as u32)<<6);
        let text=run.text.as_ref();
        if !crate::k_text::apple_text_label(text.len() as u64,flags).unwrap() {
            return self.platform.measure(request);
        }
        let (kind,bits)=crate::text::axis(request.width);
        let offer=match kind {1=>u32::MAX,2=>u32::MAX-1,_=>bits};
        let index=(self.hash.hash_one((text,offer,run.style.font_size.to_bits())) as usize%BUCKETS) as u32;
        let key=crate::text::paragraph_input(request.paragraph);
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

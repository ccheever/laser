
// The runner keeps K rows until the run is final. The strings are moved
// intact so a long caption never has to fit into a second display frame.
#[derive(Default)]
struct PendingLines {
    rows: Vec<scenario_k::ScVerdict>,
    text: Vec<String>,
}
impl PendingLines {
    fn append(&mut self, caption:String, status:Status, seen:String) {
        let at=self.rows.len().try_into().unwrap();
        self.text.extend([caption,seen]);
        self.rows.push(Default::default());
        assert!(scenario_k::sc_verdict_put(&mut self.rows,at,status as u32,self.text.len() as u64).unwrap());
    }
    fn publish(mut self, report:&mut Report) {
        for row in self.rows {
            let status=[Status::Passed,Status::Failed,Status::Refused,Status::Unverified][row.status as usize];
            let caption=std::mem::take(&mut self.text[row.text.caption as usize]);
            let seen=std::mem::take(&mut self.text[row.text.seen as usize]);
            report.push(LineReport::new(row.position.try_into().unwrap(),caption,status,seen));
        }
    }
}

// Keep the same geometry for preflight, pointer conversion, observation
// and restoring a view. K owns the ordered boxes and name indices used on restore.
struct Screen {
    data: scenario_k::ScScreen,
    anchors: Vec<scenario_k::ScAnchor>,
    names: Vec<Vec<u8>>,
}
impl Screen {
    fn capture(v:&ViewStart)->Self {
        let mut data=[scenario_k::ScScreen::default()];
        assert!(scenario_k::sc_screen_put(&mut data,0,v.id,v.size[0].to_bits(),v.size[1].to_bits(),
            v.scale.to_bits(),&v.safe_area.map(f32::to_bits)).unwrap());
        let mut anchors=vec![scenario_k::ScAnchor::default();v.anchors.len()];
        let mut names=Vec::with_capacity(anchors.len());
        for (i,a) in v.anchors.iter().enumerate(){
            let mut bytes=vec![0;a.name.len()];
            for (src,dst) in a.name.as_bytes().chunks(65536).zip(bytes.chunks_mut(65536)){
                assert!(scenario_k::sc_keep_bytes(src,dst).unwrap());
            }
            assert!(scenario_k::sc_keep_anchor(&mut anchors,i.try_into().unwrap(),bytes.len() as u64,
                                               &a.rect.map(f32::to_bits)).unwrap());
            names.push(bytes);
        }
        Self{data:data[0],anchors,names}
    }
    fn size(&self)->[f32;2] {
        [self.data.width,self.data.height].map(f32::from_bits)
    }
    fn safe(&self)->[u32;4] {
        let s=self.data.safe;
        [s.top,s.right,s.bottom,s.left]
    }
    fn spec(&self)->ViewStart {
        ViewStart{id:self.data.id,size:self.size(),scale:f32::from_bits(self.data.scale),
            safe_area:self.safe().map(f32::from_bits),anchors:Vec::new()}
    }
    fn make(&self)->View {
        self.spec().make_with(&self.anchors,&self.names)
    }
}

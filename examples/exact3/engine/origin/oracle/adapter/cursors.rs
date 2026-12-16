#[derive(Default)]
struct Cursors {
    rows:Vec<k::EoCursor>,
    frames:Vec<Vec<Vec<u8>>>,
}

impl Cursors {
    const CHUNK:usize=1<<20;
    fn chunks(bytes:&[u8])->impl Iterator<Item=&[u8]> {
        bytes.chunks(Self::CHUNK).chain(bytes.is_empty().then_some(bytes))
    }
    fn hash(s:&str)->u64 {
        Self::chunks(s.as_bytes()).fold(0xcbf29ce484222325,|h,b|k::eo_hash(h,b).unwrap())
    }
    fn contains(&self,s:&str)->bool {
        let hash=Self::hash(s);
        let mut after=0;
        loop {
            after=k::eo_candidate(&self.rows,hash,s.len() as u64,after).unwrap();
            if after==0 {return false}
            let frames=&self.frames[after as usize-1];
            if frames.iter().zip(Self::chunks(s.as_bytes()))
                .all(|(frame,b)|k::eo_cursor(frame,b).unwrap()==1) {return true}
        }
    }
    fn insert(&mut self,s:String) {
        if self.contains(&s) {return}
        let count=self.frames.len();
        let old=self.rows.len();
        let size=k::eo_bins(count as u64,old as u64).unwrap() as usize;
        self.rows.resize(size,Default::default());
        let frames=Self::chunks(s.as_bytes()).map(|b|{
            let mut frame=vec![0;b.len()+4];
            assert!(k::eo_store_cursor(&mut frame,0,b).unwrap());
            frame
        }).collect();
        assert!(k::eo_index(&mut self.rows,count.try_into().unwrap(),old.try_into().unwrap(),
            Self::hash(&s),s.len() as u64).unwrap());
        self.frames.push(frames);
    }
}

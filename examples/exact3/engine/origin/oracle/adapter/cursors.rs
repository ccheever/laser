#[derive(Default)]
struct Cursors {
    bins:Vec<Vec<CursorEntry>>,
    count:usize,
}
struct CursorEntry {
    hash:u64,
    frames:Vec<Vec<u8>>,
}

impl Cursors {
    // Each ABI call sees at most one frame, regardless of total history.
    const CHUNK:usize=1<<20;
    fn chunks(bytes:&[u8])->impl Iterator<Item=&[u8]> {
        bytes.chunks(Self::CHUNK).chain(bytes.is_empty().then_some(bytes))
    }
    fn hash(s:&str)->u64 {
        Self::chunks(s.as_bytes()).fold(0xcbf29ce484222325,|h,b|k::eo_hash(h,b).unwrap())
    }
    fn bin(&self,hash:u64)->usize {
        k::eo_bucket(hash,self.bins.len() as u64).unwrap() as usize
    }
    fn contains(&self,s:&str)->bool {
        let hash=Self::hash(s);
        let Some(bin)=self.bins.get(self.bin(hash)) else { return false };
        bin.iter().any(|entry| {
            entry.hash==hash && entry.frames.len()==s.len().div_ceil(Self::CHUNK).max(1)
                && entry.frames.iter().zip(Self::chunks(s.as_bytes()))
                    .all(|(frame,b)|k::eo_cursor(frame,b).unwrap()==1)
        })
    }
    fn insert(&mut self,s:String) {
        if self.contains(&s) { return }
        let size=k::eo_bins(self.count as u64,self.bins.len() as u64).unwrap() as usize;
        if size!=self.bins.len() {
            let old=std::mem::take(&mut self.bins);
            self.bins.resize_with(size,Vec::new);
            for entry in old.into_iter().flatten() {
                let slot=self.bin(entry.hash);
                self.bins[slot].push(entry);
            }
        }
        let hash=Self::hash(&s);
        let frames=Self::chunks(s.as_bytes()).map(|b|{
            let mut frame=vec![0;b.len()+4];
            assert!(k::eo_store_cursor(&mut frame,0,b).unwrap());
            frame
        }).collect();
        let slot=self.bin(hash);
        self.bins[slot].push(CursorEntry{hash,frames});
        self.count+=1;
    }
}

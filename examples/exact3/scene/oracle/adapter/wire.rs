// The ABI projection carries exact float bits in little-endian words.
// K determines format, validity, diagnostics and the published prefix.
use scene_k::ffi as k;

fn word(b:&mut Vec<u8>,n:u32){b.extend(n.to_le_bytes())}
fn bytes(b:&mut Vec<u8>,v:&[u8]){word(b,v.len() as u32);b.extend(v)}
struct Output<'a>(&'a [u8]);
impl Output<'_>{
    fn word(&mut self)->u32{
        let (head,rest)=self.0.split_at(4);self.0=rest;
        u32::from_le_bytes(head.try_into().unwrap())
    }
    fn scalar(&mut self)->f32{f32::from_bits(self.word())}
    fn text(&mut self)->String{
        let n=self.word() as usize;
        let (head,rest)=self.0.split_at(n);self.0=rest;
        String::from_utf8(head.to_vec()).unwrap()
    }
}

fn diagnostic(b:&[u8])->&'static str{
    const MESSAGES:&[&str]=&[/* STATIC K ERRORS */];
    MESSAGES.iter().copied().find(|msg|msg.as_bytes()==b).expect("unrecognized K diagnostic")
}
fn buffers(n:usize,mut run:impl FnMut(&mut [u8],&mut [u8])->i64)->Result<Vec<u8>,&'static str>{
    let mut cap=n.max(128);
    loop{
        let mut dst=alloc::vec![0;cap];
        let mut work=alloc::vec![0;cap];
        let size=run(&mut dst,&mut work);
        if size== -1 {cap=cap.checked_mul(2).unwrap();continue}
        if size<0 {return Err(diagnostic(&dst[..(-size-2) as usize]))}
        dst.truncate(size as usize);
        return Ok(dst)
    }
}

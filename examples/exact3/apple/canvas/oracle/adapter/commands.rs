use crate::k_canvas as k;
use exact_canvas::list::Op;

// Private view for the two consumers. exact_canvas::Record keeps raw
// private. Only expose the K-validated byte ranges to Swift formatting.
pub struct Record<'a> {
    pub op: Op,
    raw: &'a [u8],
}
impl Record<'_> {
    pub fn at(&self, i:usize) -> f64 {
        f64::from_le_bytes(self.raw[i*8..][..8].try_into().unwrap())
    }
}

pub type Command = k::AppleDrawCommand;

fn check(n:i64, error:&[u8]) -> Result<usize,String> {
    if n>=0 {return Ok(n as usize)}
    if n < -256 {return Err("canvas output exceeds capacity".into())}
    Err(std::str::from_utf8(&error[..(-n) as usize]).unwrap().into())
}

pub fn records(bytes:&[u8]) -> Result<Vec<Record<'_>>,String> {
    // Any longer list has the same over-seal witness. Preserve that
    // witness across the u32 binding even for a larger host allocation.
    let bytes=&bytes[..bytes.len().min(exact_canvas::list::SEAL_BYTES+1)];
    let mut offsets=vec![0;bytes.len()/8];
    let mut error=[0;256];
    let n=check(k::apple_canvas_records(bytes,&mut offsets,&mut error).unwrap(),&error)?;
    Ok(offsets[..n].iter().enumerate().map(|(i,&start)| {
        let end=offsets[..n].get(i+1).map_or(bytes.len(),|&n|n as usize);
        let start=start as usize;
        let op=Op::from_code(u32::from_le_bytes(bytes[start..start+4].try_into().unwrap())).unwrap();
        Record{op,raw:&bytes[start+8..end]}
    }).collect())
}

pub fn validate(record:&Record<'_>) -> Result<(),String> {
    let args:Vec<_>=record.raw.chunks_exact(8).map(|b|u64::from_le_bytes(b.try_into().unwrap())).collect();
    let op=record.op as u32;
    let code=k::apple_canvas_validate(op,&args).unwrap();
    if code==0 {return Ok(())}
    let mut error=[0;256];
    check(k::apple_canvas_refusal(op,code,&mut error).unwrap(),&error).map(|_|())
}

fn batches(lists:&[Vec<u8>],mut lend:impl FnMut(&[u32],&[u8])->Result<(),String>)->Result<(),String> {
    let mut lengths=Vec::new();
    let mut bytes=Vec::new();
    for list in lists {
        let size=list.len().min(exact_canvas::list::SEAL_BYTES+1);
        if size>u32::MAX as usize-bytes.len() || lengths.len()==u32::MAX as usize {
            lend(&lengths,&bytes)?;
            lengths.clear();
            bytes.clear();
        }
        lengths.push(size as u32);
        bytes.extend_from_slice(&list[..size]);
    }
    lend(&lengths,&bytes)
}

pub fn preflight(lists:&[Vec<u8>])->Result<(),String> {
    batches(lists,|lengths,bytes| {
        let mut error=[0;256];
        check(k::apple_canvas_preflight(bytes,lengths,&mut error).unwrap(),&error).map(drop)
    })
}

pub fn lower(lists:&[Vec<u8>]) -> Result<Vec<Command>,String> {
    let mut out=Vec::new();
    batches(lists,|lengths,bytes| {
        let start=out.len();
        out.resize(start+bytes.len()/8,Command::default());
        let mut error=[0;256];
        let n=check(k::apple_canvas_lower(bytes,lengths,&mut out[start..],&mut error).unwrap(),&error)?;
        out.truncate(start+n);
        Ok(())
    })?;
    Ok(out)
}

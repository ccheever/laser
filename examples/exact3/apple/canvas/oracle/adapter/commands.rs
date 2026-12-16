use crate::k_canvas as k;
use exact_canvas::list::{Op, Record};

pub type Command = k::AppleDrawCommand;

fn check(n:i64, error:&[u8]) -> Result<usize,String> {
    if n>=0 {return Ok(n as usize)}
    if n < -256 {return Err("canvas output exceeds capacity".into())}
    Err(std::str::from_utf8(&error[..(-n) as usize]).unwrap().into())
}

pub fn records(bytes:&[u8]) -> Result<Vec<Record<'_>>,String> {
    let mut offsets=vec![0;bytes.len().min(1<<20)/8];
    let mut error=[0;256];
    let n=check(k::apple_canvas_records(bytes,&mut offsets,&mut error).unwrap(),&error)?;
    Ok(offsets[..n].iter().enumerate().map(|(i,&start)| {
        let end=offsets[..n].get(i+1).map_or(bytes.len(),|&n|n as usize);
        let start=start as usize;
        let op=Op::from_code(u32::from_le_bytes(bytes[start..start+4].try_into().unwrap())).unwrap();
        Record::canvas_loan(op,&bytes[start+8..end])
    }).collect())
}

pub fn validate(record:&Record<'_>) -> Result<(),String> {
    let args:Vec<_>=record.operands().map(f64::to_bits).collect();
    let op=record.op as u32;
    let code=k::apple_canvas_validate(op,&args).unwrap();
    if code==0 {return Ok(())}
    let mut error=[0;256];
    check(k::apple_canvas_refusal(op,code,&mut error).unwrap(),&error).map(|_|())
}

pub fn lower(lists:&[Vec<u8>]) -> Result<Vec<Command>,String> {
    let lengths:Vec<_>=lists.iter().map(|b|u32::try_from(b.len()).unwrap()).collect();
    let bytes=lists.concat();
    let mut dst=vec![Command::default();bytes.len()/8];
    let mut error=[0;256];
    let n=check(k::apple_canvas_lower(&bytes,&lengths,&mut dst,&mut error).unwrap(),&error)?;
    dst.truncate(n);
    Ok(dst)
}

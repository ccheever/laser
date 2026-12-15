// A repeatable mix of raw tags, structured values and damaged encodings.
use exact_plan::Value;
fn random(seed:&mut u64)->u32 {
    *seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    (*seed>>32) as u32
}

fn input(i:u32,seed:&mut u64,bytes:&mut Vec<u8>) {
    bytes.clear();
    if i%8==0 {
        bytes.push((i/8) as u8);
        for _ in 0..random(seed)%24 {bytes.push(random(seed) as u8)}
        return
    }
    let wraps=if i%97==0 {random(seed)%70} else {random(seed)%5};
    bytes.resize(wraps as usize,5);
    let kind=random(seed)%3;
    let n=if kind==0 {1} else {random(seed)%8};
    if kind!=0 {
        bytes.push(5+kind as u8);
        bytes.extend(n.to_le_bytes());
    }
    for _ in 0..n {
        if kind==2 && random(seed)&1==1 {bytes.push(5)}
        match random(seed)%6 {
            0=>{bytes.push(0);bytes.extend(random(seed).to_le_bytes());bytes.extend(random(seed).to_le_bytes());}
            1=>bytes.extend([1,random(seed) as u8]),
            2|3=>{
                bytes.push(2);
                let len=random(seed)%32;
                bytes.extend(len.to_le_bytes());
                for _ in 0..len {bytes.push((random(seed)%128) as u8)}
            }
            4=>bytes.push(3),
            _=>bytes.push(4),
        }
    }
    match random(seed)%5 {
        0=>bytes.truncate(random(seed) as usize%bytes.len()),
        1=>bytes.push(random(seed) as u8),
        2=>{let j=random(seed) as usize%bytes.len();bytes[j]=random(seed) as u8;}
        _=>{}
    }
}

fn project(v:&Value,id:usize,types:&mut Vec<u32>,ops:&mut Vec<u64>,text:&mut Vec<u8>) {
    let base=types.len()/3;
    match v {
        Value::Number(x)=>ops.extend([0,x.to_bits()]),
        Value::Bool(x)=>ops.extend([1,u64::from(*x)]),
        Value::Unit=>ops.extend([4,0]),
        Value::Option(None)=>ops.extend([3,0]),
        Value::Option(Some(x))=>{
            types[id*3..id*3+3].copy_from_slice(&[1,u32::try_from(base).expect("projection exceeds u32"),1]);
            types.extend([0;3]);
            project(x,base,types,ops,text);
            ops.extend([5,0]);
        }
        Value::Record(xs)=>{
            types[id*3..id*3+3].copy_from_slice(&[3,u32::try_from(base).expect("projection exceeds u32"),u32::try_from(xs.len()).expect("projection exceeds u32")]);
            types.resize(types.len()+3*xs.len(),0);
            let reservation=ops.len() as u64;
            ops.extend([61,id as u64]);
            for (j,x) in xs.iter().enumerate() {project(x,base+j,types,ops,text)}
            ops.extend([13,reservation]);
        }
        Value::List(xs)=>{
            types[id*3..id*3+3].copy_from_slice(&[2,u32::try_from(base).expect("projection exceeds u32"),1]);
            types.extend([0;3]);
            for x in xs.iter(){project(x,base,types,ops,text)}
            ops.extend([14,xs.len() as u64]);
        }
        _=>{
            let s=v.as_str().unwrap();
            ops.extend([2,(u64::from(u32::try_from(s.len()).unwrap())<<32)|text.len() as u64]);
            text.extend(s.as_bytes());
        }
    }
}
// Only opcode zero has a floating operand. Never classify an integer
// handle or a packed text range as NaN, even if its bit pattern fits.
fn same_ops(got:&[u64],want:&[u64])->bool {
    got.len()==want.len() && got.chunks_exact(2).zip(want.chunks_exact(2)).all(|(a,b)| {
        a[0]==b[0] && (a[1]==b[1] || (a[0]==0 && f64::from_bits(a[1]).is_nan() && f64::from_bits(b[1]).is_nan()))
    })
}
fn main() {
    let nan=f64::NAN.to_bits();
    assert!(same_ops(&[0,nan],&[0,nan^((1u64<<63)|1)]));
    assert!(!same_ops(&[0,nan],&[0,0]));
    assert!(!same_ops(&[2,nan],&[2,nan^1]));
    assert!(!same_ops(&[0,0],&[0,(-0.0f64).to_bits()]));
    let mut seed=1243;
    let mut bytes=vec![];
    let mut accepted=0;
    let mut types=vec![];
    let mut ops=vec![];
    let mut text=vec![];
    let mut body=[0u64;1024];
    let mut strings=[0u8;1024];
    let mut message=[0;128];
    for i in 0..1_000_000u32 {
        input(i,&mut seed,&mut bytes);
        let r=Value::from_bytes(&bytes);
        types.clear();types.extend([0;3]);
        ops.clear();text.clear();
        if let Ok(v)=&r {project(v,0,&mut types,&mut ops,&mut text)}
        let status=cl_ffi::cl_expr_static_data(&bytes,&types,&mut body,&mut strings).unwrap();
        let matches=match &r {
            Ok(_)=>{
                accepted+=1;
                status==ops.len() as u64 && same_ops(&body[..ops.len()],&ops) && strings[..text.len()]==text
            }
            Err(e)=>{
                let n=cl_ffi::cl_expressions_data_error(status as u32,body[0],body[1],&mut message).unwrap();
                status>>32==1 && message.get(..n as usize)==Some(format!("{e:?}").as_bytes())
            }
        };
        let program=cl_ffi::cl_expr_static_program(0x1ffffffff,&bytes,&types,&mut body,&mut strings).unwrap();
        let scheduled=match &r {
            Ok(_)=>{
                let end=2+ops.len();
                for pair in ops.chunks_exact_mut(2) {
                    if pair[0]==13 {pair[1]+=2}
                }
                program==end as u64+8 && body[..2]==[62,0] && same_ops(&body[2..end],&ops)
                    && body[end..end+8].chunks_exact(2).enumerate().all(|(j,p)|p==[63+j as u64,u32::MAX as u64])
                    && strings[..text.len()]==text
            }
            Err(e)=>{
                let n=cl_ffi::cl_expressions_data_error(program as u32,body[0],body[1],&mut message).unwrap();
                program==status && message.get(..n as usize)==Some(format!("{e:?}").as_bytes())
            }
        };
        assert!(matches && scheduled,"case {i} {bytes:02x?}, Rust {r:?} {ops:?}, K {status:x} {:?}",&body[..ops.len().max(2)]);
    }
    println!("{accepted} accepted, {} refused",1_000_000-accepted);
}

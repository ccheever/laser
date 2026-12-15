// A fallible oracle for the two field shapes consumed in share_edges.rs.
// This uses the standard integer parsers from the example so a rejected
// field can be counted without unwinding the test runner.
fn reference(data:&[u8],at:usize,item:bool)->Option<[u32;17]>{
    let mut q=[0;17];
    let rest=data.get(at..)?;
    if rest.is_empty()&&!item{q[0]=3;return Some(q);}
    let n=rest.iter().position(|&b|b==9||b==10).unwrap_or(rest.len());
    let sep=rest.get(n);
    let raw=std::str::from_utf8(&rest[..n]).ok()?;
    let field=if sep==Some(&10){raw.strip_suffix('\r').unwrap_or(raw)}else{raw};
    q[0]=if sep==Some(&9){2}else{1};
    q[1]=(at+n+usize::from(sep.is_some()))as u32;
    let length=|n:u32|((n as i32)as f32/64.).to_bits();
    if item{
        let mut v=field.split(' ');
        for j in 0..7{
            let part=v.next()?;
            q[2+j]=if j==2||j==3{u32::from_str_radix(part,16).ok()?}else{part.parse::<i32>().ok()? as u32};
        }
        for (j,k) in [2,3,6,7].into_iter().enumerate(){q[9+j]=length(q[k]);}
        q[16]=u32::from(q[6]!=0)+2*u32::from(q[7]!=0);
    }else{
        let (dir,main)=field.split_once(' ')?;
        let dir=dir.parse::<usize>().ok()?;
        if dir>=4{return None;}
        q[2]=dir as u32;
        q[3]=main.parse::<i32>().ok()? as u32;
        q[9]=length(q[3]);
        q[10]=length(512);
        q[13]=q[2]/2;
        q[14]=1-q[13];
        q[15]=if q[13]==0{3}else{0};
    }
    Some(q)
}

fn grammar(mut visit:impl FnMut(&[u8],usize,bool),count:usize){
    let mut seed=0xcdd031ab_u32;
    let mut next=||{seed^=seed<<13;seed^=seed>>17;seed^=seed<<5;seed};
    let decimals=["0","-0","+0","-1","2147483647","-2147483648","+2147483647","2147483648",
        "-2147483649","1e8","-","", "٠","0009","999999999999999999999"];
    let bits=["0","FFFFFFFF","ffFFFfff","+7fa01234","-0","100000000","0x11","-1","fffffffff","a","g","000000000001"];
    for i in 0..count{
        for item in [false,true]{
            let at=(next()%7) as usize;
            let mut bytes=vec![b'x';at];
            let r=next();
            let mut parts=if item{
                vec![format!("{}",next() as i32),format!("{}",next() as i32),format!("{:x}",next()),
                    format!("{:X}",next()),"0".into(),"0".into(),format!("{}",next() as i32)]
            }else{vec![format!("{}",next()%4),format!("{}",next() as i32)]};
            let j=next() as usize%parts.len();
            match i%12{
                0|1|2|3=>{let pool=if j==2||j==3{bits.as_slice()}else{decimals.as_slice()};parts[j]=pool[r as usize%pool.len()].into();}
                4=>parts.truncate(j),
                5=>parts.push("extra 🦀".into()),
                6=>parts[j]=format!("+000{}",r%4),
                7=>parts[j]="0".repeat((r%130)as usize),
                _=>{}
            }
            bytes.extend_from_slice(parts.join(" ").as_bytes());
            if i%12==8||i%12==9{
                let pos=at+next()as usize%(bytes.len()+1-at);
                bytes.insert(pos,(i/12)as u8);
            }
            if i%12==10{bytes.extend_from_slice(&[32,0xed,0xa0,0x80]);}
            bytes.extend_from_slice(["","\t1 2","\n","\r\n","\r","\n1 4\t","\t","\t\n"][next()as usize%8].as_bytes());
            visit(&bytes,at,item);
        }
    }
}

type Errors = Vec<(u32, Fault)>;

struct Parsed {
    h: [u32;19],
    text: Vec<u8>,
    rows: Vec<u32>,
}

fn wide(v: &[u32]) -> u64 {
    u64::from(v[0]) | (u64::from(v[1])<<32)
}

fn string(bytes:&[u8], range:&[u32]) -> String {
    String::from_utf8(bytes[range[0] as usize..range[1] as usize].to_vec()).unwrap()
}

fn read_settings(s:&str, is_manifest:bool) -> Result<Parsed,Errors> {
    let mut h=[0;19];
    let mut text=vec![0;s.len()];
    let mut cap=32;
    loop {
        let mut rows=vec![0;cap];
        let mut errors=vec![0;cap];
        let code=ab_bridge::ab_settings(s.as_bytes(),is_manifest,&mut text,&mut vec![0;cap],&mut h,&mut rows,&mut errors).unwrap();
        match code {
            2 => cap*=2,
            0 => {
                rows.truncate(h[0] as usize*8);
                return Ok(Parsed{h,text,rows});
            },
            1 => return Err(errors.chunks_exact(6).take(h[1] as usize).map(|e| {
                let word=&text[e[2] as usize..e[3] as usize];
                let mut msg=vec![0;word.len()+256];
                let mut fix=[0;256];
                let mut near=[0;12];
                let mut sizes=[0;3];
                let id=ab_bridge::ab_setting_fault(e[1],word,wide(&e[4..]),is_manifest,
                    &mut msg,&mut fix,&mut near,&mut sizes).unwrap();
                let fault=Fault{
                    id:match id {1=>"A-syntax",2=>"A-setting",_=>unreachable!()},
                    message:string(&msg,&[0,sizes[0]]),
                    fix:string(&fix,&[0,sizes[1]]),
                    nearest:(sizes[2]!=0).then(||string(&near,&[0,sizes[2]])),
                };
                (e[0],fault)
            }).collect()),
            _ => unreachable!(),
        }
    }
}

fn sampling(tag:u32)->Option<Sampling>{
    [None,Some(Sampling::Nearest),Some(Sampling::Linear)][tag as usize]
}

pub fn settings(s:&str)->Result<Settings,Errors>{
    let Parsed{h,text,rows}=read_settings(s,false)?;
    Ok(Settings{
        grid:(h[3]!=0).then_some([h[4],h[5]]),
        rects:rows.chunks_exact(8).map(|r|(string(&text,r),[r[2],r[3],r[4],r[5]],[r[6] as i32,r[7] as i32])).collect(),
        aseprite:(h[14]!=0).then(||(string(&text,&h[15..]),string(&text,&h[17..]))),
        filter:sampling(h[2]),
        whole:[None,Some("tiles"),Some("glyphs")][h[6] as usize],
        keepers:(h[7]!=0).then_some(h[7]),
        group:(h[11]!=0).then(||string(&text,&h[12..])),
        pack_pcm:(h[10]!=0).then_some(h[10]),
    })
}

pub fn manifest(s:&str)->Result<Manifest,Errors>{
    let Parsed{h,text,rows}=read_settings(s,true)?;
    use Encoding::*;
    let list:Vec<_>=h[10..10+h[9] as usize].iter().map(|&i|[Rgba8,Astc4x4,Astc8x8,Bc7][i as usize]).collect();
    Ok(Manifest{
        layer:h[3], filter:sampling(h[2]).unwrap(),
        pool:(h[14]!=0).then_some(h[4]),
        limit:h[5],
        delivered:(h[6]!=0).then(||wide(&h[7..])),
        groups:rows.chunks_exact(8).map(|r|(string(&text,r),wide(&r[2..]))).collect(),
        model_pictures:match list.as_slice() {
            [Rgba8]=>PictureEncodings::Rgba8,
            [v]=>PictureEncodings::Single(*v),
            _=>PictureEncodings::Variants(list)
        },
    })
}

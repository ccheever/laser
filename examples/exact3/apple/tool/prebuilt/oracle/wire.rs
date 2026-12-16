#[allow(dead_code,unused_imports)]
mod k {include!("abi/apple_join.rs");}
fn bytes(text:&str)->Vec<u8>{
    text.as_bytes().chunks_exact(2).map(|pair|u8::from_str_radix(std::str::from_utf8(pair).unwrap(),16).unwrap()).collect()
}
fn main(){
    let mut n=0;
    for row in include_str!("wire.tsv").lines(){
        let fields:Vec<_>=row.split('\t').collect();
        let data=bytes(fields[0]);
        let mut work=vec![0;fields[1].parse().unwrap()];
        let mut dst=vec![0;fields[2].parse().unwrap()];
        let mut spans=vec![0;fields[3].parse().unwrap()];
        let expected=bytes(fields[4]);
        let mut output=vec![0;expected.len()];
        let every=fields[5]=="1";
        let lists=fields[6]=="1";
        if every {
            assert_ne!(k::at_prebuilt_registry(true,lists,&data,&mut work,&mut spans,&mut output,&mut dst[..1]).unwrap(),0);
            let n=output.len();
            assert_eq!(k::at_prebuilt_registry(true,lists,&data,&mut work,&mut spans,&mut output[..n-1],&mut dst[..2]).unwrap(),u32::MAX-1);
            assert_eq!(dst[0],expected.len() as u64);
            assert!(output.iter().all(|b|*b==0));
        }
        if !every {
            for draws in [false,true]{
                let status=k::at_prebuilt_for_plan(&data,draws,&mut work,&mut dst).unwrap();
                if expected.is_empty(){
                    assert_ne!(status,0);
                    let mut other=vec![0;dst.len()];
                    assert_eq!(status,k::at_selection_wire_sources(&data,&mut work,&mut other).unwrap());
                    assert_eq!(dst,other);
                }else{
                    assert_eq!(status,0);
                    assert_eq!(dst[0],u64::from(draws)*2+u64::from(lists));
                    assert_eq!(dst[1],u32::MAX as u64);
                }
                n+=1;
            }
        }
        let status=k::at_prebuilt_registry(every,lists,&data,&mut work,&mut spans,&mut output,&mut dst).unwrap();
        if expected.is_empty(){assert_ne!(status,0);}
        else{
            assert_eq!(status,0);
            assert_eq!(dst[0],expected.len() as u64);
            assert_eq!(dst[1],fields[7].parse::<u64>().unwrap());
            assert_eq!(output,expected);
        }
        n+=1;
    }
    println!("{n}");
}

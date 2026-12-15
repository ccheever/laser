#[path="abi/content.rs"]
mod api;
use std::io::{self,BufRead};
fn decode(hex:&str)->Vec<u8>{
    (0..hex.len()).step_by(2).map(|i|u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect()
}
fn word(bytes:&[u8],i:usize)->usize {
    u32::from_le_bytes(bytes[i..i+4].try_into().unwrap()) as usize
}
fn main(){
    let mut failed=0;
    let mut cases=0;
    for (i,line) in io::stdin().lock().lines().enumerate(){
        let line=line.unwrap();
        let mut cols=line.split('\t');
        let op=cols.next().unwrap().parse().unwrap();
        let data=decode(cols.next().unwrap());
        let want=decode(cols.next().unwrap());
        let mut dst=vec![0;want.len()];
        if op==21{
            let mut commands=vec![0;data.len()+2];
            let n=api::cl_warnings_count_plan(&data,&mut commands).unwrap() as usize;
            assert!(n>=2 && n<=commands.len() && n%2==0);
            assert_eq!(&commands[n-2..n],&[0,0]);
            assert_eq!(api::cl_warnings_count_plan(&data,&mut commands[..n-1]).unwrap(),u32::MAX-1);
        }
        match op{
            22=>{
                let mut rows=vec![];
                let mut key=0;
                let mut values=vec![];
                dst.clear();
                while key<data.len(){
                    let size=u32::try_from(rows.len()/2).unwrap();
                    let found=api::cl_warnings_style_find(&data,&rows,size,u32::try_from(key).unwrap()).unwrap();
                    dst.extend(((found>>32) as u32).to_le_bytes());
                    dst.extend((found as u32).to_le_bytes());
                    if found as u32==u32::MAX {
                        assert_eq!(api::cl_warnings_style_insert(&data,&mut rows,size,u32::try_from(key).unwrap()).unwrap(),u32::MAX-1);
                        rows.extend([0,0]);
                    }
                    let slot=api::cl_warnings_style_insert(&data,&mut rows,size,u32::try_from(key).unwrap()).unwrap();
                    assert_eq!(slot,(found as u32).min(size));
                    values.resize(rows.len()*2,0);
                    assert_eq!(api::cl_warnings_style_store(&mut values,slot,1,4,slot+1,2).unwrap(),slot);
                    assert_eq!(api::cl_warnings_style_value(&values,slot,2).unwrap(),slot+1);
                    key+=24+word(&data,key+20);
                }
            }
            20=>dst[0]=api::cl_warnings_names_may_match(&data).unwrap() as u8,
            12=>{
                let mut cuts=[0;4];
                let yes=api::cl_warnings_split_light_dark(&data,&mut cuts).unwrap();
                dst.clear();
                if yes{for c in cuts{dst.extend(c.to_le_bytes());}}
            }
            13=>dst[0]=api::cl_warnings_same_light_dark(&data).unwrap() as u8,
            14=>dst[0]=api::cl_warnings_dark_accent_fill(&data).unwrap() as u8,
            15=>{
                let r=api::cl_warnings_applied(&data).unwrap();
                let table=include_str!("aria");
                dst=table.as_bytes()[(r>>32) as usize..][..r as u32 as usize].to_vec();
            }
            _=>{
                if !want.is_empty() {
                    let n=api::cl_warnings_content(op,&data,&mut dst[..want.len()-1]).unwrap();
                    assert_eq!(n,u32::MAX-1,"short output accepted at {i} op {op}");
                }
                let n=api::cl_warnings_content(op,&data,&mut dst).unwrap() as usize;
                assert_eq!(n,want.len(),"length at {i} op {op}");
                let mut p=0;
                while p<n{
                    let row=word(&dst,p+4);
                    dst[p+4..p+8].copy_from_slice(&data[row+8..row+12]);
                    let end=word(&dst,p);
                    assert!(end>p && end<=n);
                    p=end;
                }
            }
        }
        if dst!=want{
            eprintln!("mismatch {i} op {op}: {:?} vs {:?}",String::from_utf8_lossy(&dst),String::from_utf8_lossy(&want));
            failed+=1;
        }
        cases+=1;
    }
    assert_eq!(failed,0);
    println!("{cases} native calls matched");
}

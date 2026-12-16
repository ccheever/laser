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
        let mut data=decode(cols.next().unwrap());
        if matches!(op,2|6|7|11|17) {
            let mut spans=vec![];
            let original=data.clone();
            let mut p=0;
            while p<data.len(){
                spans.extend([0,word(&data,p+8) as u32,0,1]);
                data[p+8..p+12].fill(255);
                p+=21+word(&data,p+12);
            }
            let mut slots=vec![0;spans.len()/2+1];
            assert!(api::cl_warnings_span_keys(&mut data,&spans,&mut slots).unwrap());
            assert_eq!(data,original);
        }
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
                    let end=key+24+word(&data,key+20);
                    assert_eq!(found,api::cl_warnings_style_lookup(&data[..key],&rows,size,&data[key..end]).unwrap());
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

type Result<T> = std::result::Result<T,String>;
fn tool_command(name:impl std::fmt::Debug)->std::process::Command{panic!("unexpected tool {name:?}")}
fn raise_open_file_limit(){unreachable!()}
mod selection;
mod reference;
mod k {include!("abi/apple_join.rs");}
fn main(){
    let rows=include_str!("wire.tsv").lines().filter_map(|s|{
        let mut fields=s.split('\t');
        let data=fields.next().unwrap();
        if data.is_empty()||fields.nth(3).unwrap().is_empty(){return None}
        Some(data.as_bytes().chunks_exact(2).map(|p|u8::from_str_radix(std::str::from_utf8(p).unwrap(),16).unwrap()).collect::<Vec<u8>>())
    }).collect::<Vec<_>>();
    let mut state=17u64;
    let mut work=vec![0;8192];
    let mut spans=vec![0;8192];
    let mut dst=vec![0;256];
    let mut output=vec![0;8192];
    let mut n=0;
    let mut valid=0;
    for i in 0..std::env::args().nth(1).unwrap().parse::<usize>().unwrap(){
        state^=state<<13; state^=state>>7; state^=state<<17;
        let mut bytes=rows[state as usize%rows.len()].clone();
        let j=(state>>32) as usize%bytes.len();
        match i%16 {
            0=>(),
            1=>{bytes[j]^=state as u8;},
            2=>bytes.truncate(j),
            3=>bytes.extend(state.to_le_bytes()),
            _=>{bytes[..8].copy_from_slice(&state.to_le_bytes());bytes.truncate(j);}
        }
        let draws=state&1==1;
        let want=reference::ResidentKind::for_plan(&bytes,draws);
        let tag=k::at_prebuilt_for_plan(&bytes,draws,&mut work,&mut dst).unwrap();
        assert_eq!(tag==0,want.is_ok(),"kind {i} {bytes:?} {tag}");
        if let Ok(kind)=want {
            valid+=1;
            assert_eq!(dst[0],kind as u64,"{i} {bytes:?}");
        }
        let every=i%59==0;
        let lists=state&2!=0;
        let reg=reference::registry(every,lists,&bytes);
        let code=k::at_prebuilt_registry(every,lists,&bytes,&mut work,&mut spans,&mut output,&mut dst).unwrap();
        assert_eq!(code==0,reg.is_ok(),"registry {i} {bytes:?} {code}");
        if let Ok(((h,s),router))=reg {
            let mut expected=(h.len() as u32).to_le_bytes().to_vec();
            expected.extend(h.as_bytes());expected.extend(s.as_bytes());
            assert_eq!(&output[..dst[0] as usize],expected,"case {i} {bytes:?}");
            assert_eq!(dst[1],router as u64);
        }
        n+=1;
    }
    println!("{n} {valid}");
}

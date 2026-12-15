use super::{k,r,random};
pub fn check(seed:&mut u32) {
    let words=["","0","1","-.5","1.","+64.0","50%","0%","100%","100.1%","medium","large","fit-content","NaN","inf","1e-325","3e-324","35%","-2","1e309","90deg","x","z","1rad","1GRAD",".5turn","none","1e-45"];
    for s in words {assert_eq!(r::detents::detent_word(s),k::sc_detent_word(s.as_bytes()).unwrap());}
    for i in 0..5000 {
        let mut pick=||words[(random(seed) as usize>>8)%words.len()];
        let a=[pick(),pick(),pick(),pick()];
        let slice=&a[..i%5];
        let text=slice.join(" ");
        let mut data=String::new();
        let ends=slice.iter().map(|s|{data.push_str(s);data.len() as u32}).collect::<Vec<_>>();
        let idx=k::sc_order(data.as_bytes(),&ends).unwrap();
        assert_eq!(slice.get(idx as usize).copied(),r::detents::detent_out_of_order(slice),"{slice:?}");
        let mut bad=[u32::MAX;2];
        let status=k::sc_detents(text.as_bytes(),&mut bad).unwrap();
        use r::detents::Error::*;
        let (code,word)=match r::detents::validate(&text) {Ok(())=>(0,None),Err(Fit)=>(2,None),Err(Word(w))=>(1,Some(w)),Err(Order(w))=>(3,Some(w))};
        assert_eq!(status,code,"{text}");
        if let Some(w)=word {assert_eq!(&text[bad[0] as usize..bad[1] as usize],w);assert_eq!(bad[0] as usize,w.as_ptr() as usize-text.as_ptr() as usize);}
        let mut v=[9.;4];
        let ok=k::sc_rotation(text.as_bytes(),&mut v).unwrap();
        let want=r::rotation::parse(&text);
        assert_eq!(ok,want.is_some(),"{text}");
        if let Some(([x,y,z],a))=want {assert_eq!(v.map(f32::to_bits),[x,y,z,a].map(f32::to_bits),"{text}");}
        else {assert_eq!(v,[9.;4]);}
    }
    println!("detent words 28, order / validation / rotation 5000 each");
}

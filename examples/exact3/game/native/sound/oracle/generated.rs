#[test]
fn generated_headers() {
    let mut bytes=[0u8;128];
    let mut state=9191u32;
    let mut total=0usize;
    for i in 0..1_000_000 {
        total+=1;
        state=state.wrapping_mul(1664525).wrapping_add(1013904223);
        let n=if i%3==0{state}else{state%97};
        let len=((state>>11)%129) as usize;
        bytes[28..32].copy_from_slice(&n.to_le_bytes());
        bytes[i%28]=(state>>24) as u8;
        let src=&bytes[..len];
        assert_eq!(crate::k::ns_commands(src).unwrap(),crate::handoff::commands(src),"{i} {src:?}");
    }
    std::fs::write(concat!(env!("PORT"),"/header-count"),total.to_string()).unwrap();
}

#[test]
fn generated_queue(){
    use crate::{k,Output,Recorder,Told};
    let mut rust=Recorder::new(None);
    let mut q=k::NsQueue::default();
    let mut rows=[k::NsMessage::default();128];
    let mut state=0x5bad95ddu32;
    let mut latest=0;
    let mut total=0usize;
    for i in 0..8192 {
        state=state.wrapping_mul(1664525).wrapping_add(1013904223);
        if state&1==0 || i%128<32{
            let tag=if state&4==0{
                rust.lose(None);
                1
            }else{
                latest=i+1;
                rust.open(latest,Box::new(|_|panic!("missing device")));
                3
            };
            assert_ne!(k::ns_push(&mut q,&mut rows,latest,0,0,tag).unwrap(),0);
        }
        if state&1==1 || i%128==127{
            loop{
                let mut result=k::NsMessage::default();
                let id=k::ns_pop(&mut q,&mut rows,&mut result).unwrap();
                match rust.told(){
                    Some((g,event))=>{
                        let kind=match event{Told::Lost=>1,Told::Opened(Err(_))=>3,_=>panic!()};
                        assert_ne!(id,0);
                        assert_eq!((result.generation,result.kind),(g,kind),"{i} {state}");
                    }
                    None=>{assert_eq!(id,0);break}
                }
                if i%128!=127{break}
            }
        }
        total+=1;
    }
    std::fs::write(concat!(env!("PORT"),"/queue-count"),total.to_string()).unwrap();
}

include!("mix.rs");
#[test]
fn generated_mix(){
    let special=[0.,-0.,f32::INFINITY,f32::NEG_INFINITY,f32::NAN,f32::from_bits(1),-f32::from_bits(1)];
    let mut seed=333u32;
    let mut total=0usize;
    for i in 0..8192 {
        let mut p=[0.;16];
        for v in &mut p{
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            *v=special.get(i).copied().unwrap_or(f32::from_bits(seed));
        }
        let ch=1+i%4;
        let mut a=[p[0];33];
        let mut b=a;
        let n=ch*8+(ch>1) as usize;
        mix(&p,&mut a[..n],ch,1,i%13==12,i%3==0);
        assert!(crate::k::ns_mix(&p,&mut b[..n],ch as u32,1,i%13==12,i%3==0,false).unwrap());
        for (x,y) in a.into_iter().zip(b){
            if x.is_nan() && y.is_nan(){continue}
            assert_eq!(x.to_bits(),y.to_bits(),"{i} {p:?}");
        }
        total+=1;
    }
    std::fs::write(concat!(env!("PORT"),"/mix-count"),total.to_string()).unwrap();
}

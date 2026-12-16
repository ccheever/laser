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
        assert_eq!(crate::k::ns_header(&src[..len.min(32)],len as u64).unwrap(),crate::handoff::commands(src));
        assert_eq!(crate::k::ns_commands(src).unwrap(),crate::handoff::commands(src),"{i} {src:?}");
    }
    std::fs::write(concat!(env!("PORT"),"/header-count"),total.to_string()).unwrap();
}

mod paged {
    use crate::Format;
    include!("fifo.rs");
    pub(super) fn exercise(){
        let mut queue=Pending::<String,3>::default();
        for i in 0..15{
            queue.push(i,1,Format{rate:48000,channels:2},Some(i.to_string()));
        }
        for i in 0..15{
            let (g,_,_,value)=queue.pop().unwrap();
            assert_eq!(g,i);
            assert_eq!(value.unwrap(),i.to_string());
            queue.push(i+15,2,Format{rate:44100,channels:1},None);
        }
        for i in 15..30{
            let (g,kind,f,value)=queue.pop().unwrap();
            assert_eq!((g,kind,f.rate,value),(i,2,44100,None));
        }
        assert!(queue.pop().is_none());
    }
}

#[test]
fn generated_queue(){
    paged::exercise();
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
include!("loans.rs");
#[test]
fn generated_mix(){
    let special=[0.,-0.,f32::INFINITY,f32::NEG_INFINITY,f32::NAN,f32::from_bits(1),-f32::from_bits(1)];
    let mut seed=333u32;
    let mut total=0usize;
    for i in 0..8192 {
        let mut p=[0.;128];
        let stride=1+(i/4)%8;
        for v in &mut p{
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            *v=special.get(i).copied().unwrap_or(f32::from_bits(seed));
        }
        let ch=1+i%4;
        let mut a=[p[0];33];
        let mut b=a;
        let n=ch*8+(ch>1) as usize;
        mix(&p,&mut a[..n],ch,stride,i%13==12,i%3==0);
        assert!(crate::k::ns_mix(&p,&mut b[..n],ch as u32,stride as u32,i%13==12,i%3==0,false).unwrap());
        let mut c=[p[0];33];
        mix_windows(&p,&mut c[..n],ch as u32,stride,i%13==12,i%3==0,4+i%11);
        for (x,y) in a.into_iter().zip(b).chain(a.into_iter().zip(c)){
            if x.is_nan() && y.is_nan(){continue}
            assert_eq!(x.to_bits(),y.to_bits(),"{i} {p:?}");
        }
        total+=1;
    }
    std::fs::write(concat!(env!("PORT"),"/mix-count"),total.to_string()).unwrap();
}

#[test]
fn generated_numbers() {
    use crate::k;
    let mut v=3249u64;
    let mut total=0;
    let limits=[0,1,2,u32::MAX as u64,1<<32,(1<<32)+1,u64::MAX];
    let mut bytes=[0u8;20];
    for i in 0..8192 {
        v=limits.get(i).copied().unwrap_or_else(||v.wrapping_mul(6364136223846793005).wrapping_add(1));
        let capacity=v.max(1);
        assert_eq!(k::ns_capacity(v).unwrap(),capacity);
        for cursor in limits {
            assert_eq!(k::ns_slot(cursor,capacity).unwrap(),cursor%capacity);
        }
        let (current,increment)=(v as u32,(v>>32) as u32);
        assert_eq!(k::ns_growth(current,increment).unwrap(),current.saturating_mul(2).saturating_add(increment));
        let n=k::gd_decimal(&mut bytes,v).unwrap() as usize;
        assert_eq!(&bytes[..n],v.to_string().as_bytes());
        let n=k::gd_hex16(&mut bytes,v).unwrap() as usize;
        assert_eq!(&bytes[..n],format!("{v:016x}").as_bytes());
        total+=1;
    }
    std::fs::write(concat!(env!("PORT"),"/numbers-count"),total.to_string()).unwrap();
}

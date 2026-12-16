#[allow(dead_code, unused_imports)]
mod queue { include!(env!("ANDROID_QUEUE")); }
fn main(){
    let n:u64=std::env::args().nth(1).unwrap().parse().unwrap();
    let mut q=queue::host::Session::new(1).unwrap();
    q.create(0).unwrap();
    let mut stock:Vec<([u64;13],Vec<u8>)>=vec![];
    let mut data=[0;13];
    assert!(!q.read(0,0,&mut data).unwrap());
    assert!(!q.strings(0,0,&mut []).unwrap());
    for (tag,len) in [(9,6),(2,5),(1,7)] {
        assert!(!q.enqueue(0,1,tag,&[0;7][..len],&[],&[],&[],&[],false).unwrap());
    }
    let mut seed=0xda23ab43u64;
    let mut next=||{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);seed};
    let mut seen=0;
    let mut taken=0;
    let mut detached=0;
    for i in 0..n {
        let node=next()%13;
        let tag=i%9;
        let bits=[0.,-0.,f64::NAN,f64::INFINITY,f64::NEG_INFINITY,f64::from_bits(1)].map(f64::to_bits);
        let words=std::array::from_fn::<_,6,_>(|j|if i%2==0{bits[(i as usize/2+j)%6]}else{next()});
        let fields=[b"".as_slice(),b"a\0b","ß長".as_bytes(),b"list",b"0123456789"];
        let [a,b,c,d]=std::array::from_fn(|_|fields[(next()%5) as usize]);
        let present=next()>>63;
        assert!(q.enqueue(0,node,tag as u32,&words,a,b,c,d,present!=0).unwrap());
        let mut row=[0;13];
        row[..2].copy_from_slice(&[node,tag]);
        row[2..8].copy_from_slice(&words);
        row[8..12].copy_from_slice(&[a,b,c,d].map(|x|x.len() as u64));
        row[12]=present;
        stock.push((row,[a,b,c,d].concat()));
        if i%7==2 {
            let node=next()%13;
            stock.retain(|v|v.0[0]!=node);
            assert_eq!(q.remove(0,false,node).unwrap() as usize,stock.len());
            detached+=1;
        }
        if i%31==30 || i+1==n {
            assert_eq!(q.count(0).unwrap() as usize,stock.len());
            for (index,(want,text)) in std::mem::take(&mut stock).into_iter().enumerate() {
                let index=index as u32;
                assert!(!q.read(0,index,&mut [0;12]).unwrap());
                assert!(q.read(0,index,&mut data).unwrap());
                assert_eq!(data,want,"operation {i} index {index}");
                assert!(!q.strings(0,index,&mut [0;41]).unwrap());
                let mut dst=vec![0;text.len()];
                assert!(q.strings(0,index,&mut dst).unwrap());
                assert_eq!(dst,text,"operation {i} index {index}");
                taken+=1;
            }
            assert_eq!(q.remove(0,true,0).unwrap(),0);
            assert_eq!(q.count(0).unwrap(),0);
        }
        seen+=1;
    }
    println!("{{\"pushes\":{seen},\"detaches\":{detached},\"taken\":{taken}}}");
}

#[allow(dead_code,unused_imports)]
mod packet{ include!(env!("ANDROID_PACKET")); }
fn main(){
    let mut s=packet::host::Session::new(1).unwrap();
    s.create(0).unwrap();
    let mut seen=0;
    let mut stock=Vec::new();
    for i in 0..std::env::args().nth(1).unwrap().parse::<usize>().unwrap(){
        let bytes:Vec<u8>=(0..i%73).map(|j| (j^i) as u8).collect();
        assert!(s.append(0,&bytes,i%2==0).unwrap());
        stock.push(bytes);
        if i%139==138 {
            drain(&mut s,&mut stock,&mut seen);
            s.destroy(0).unwrap();
            s.create(0).unwrap();
        }
    }
    drain(&mut s,&mut stock,&mut seen);
    println!("{{\"fields\":{seen}}}");
}
fn drain(s:&mut packet::host::Session,stock:&mut Vec<Vec<u8>>,seen:&mut usize){
    for want in stock.drain(..) {
        assert!(s.pending(0).unwrap());
        assert_eq!(s.more(0).unwrap(),*seen%2==0);
        let len=s.length(0).unwrap();
        assert_eq!(len as usize,want.len());
        assert!(!s.receive(0,&mut [0;73]).unwrap());
        let mut dst=vec![0;len as usize];
        assert!(s.receive(0,&mut dst).unwrap());
        assert_eq!(dst,want,"command {}",*seen);
        *seen+=1;
    }
    assert!(!s.more(0).unwrap());
    assert!(!s.pending(0).unwrap());
    assert_eq!(s.length(0).unwrap(),0);
    assert!(!s.receive(0,&mut []).unwrap());
}

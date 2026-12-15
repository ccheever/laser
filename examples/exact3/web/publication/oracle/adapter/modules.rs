mod k {
    include!(env!("BINDINGS"));
}
fn decode(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i+2],16).unwrap()).collect()
}
fn main() {
    let mut count=0;
    for line in include_str!("../modules.tsv").lines() {
        let (mode,rest)=line.split_once('\t').unwrap();
        let mode=mode.parse().unwrap();
        let a:Vec<_>=rest.split('\t').map(decode).collect();
        let mut dst=vec![0;2*a[6].len()];
        let n=k::web_bundle_module(&a[0],&a[1],&a[2],&a[3],&a[4],&a[5],mode,mode!=0,mode==2,&mut dst).unwrap();
        assert!(n>=0,"{n}");
        dst.truncate(n as usize);
        let want=&a[6];
        if &dst!=want {
            let i=dst.iter().zip(want).take_while(|(x,y)| x==y).count();
            panic!("mode {mode}, offset {i}, len {n} vs {}. got {:?}, want {:?}",want.len(),String::from_utf8_lossy(&dst[i..dst.len().min(i+80)]),String::from_utf8_lossy(&want[i..want.len().min(i+80)]));
        }
        count+=1;
    }
    println!("{count}");
}

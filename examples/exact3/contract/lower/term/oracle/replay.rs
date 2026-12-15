include!(concat!(env!("K_ABI"),"/term.rs"));
fn bytes(s:&str)->Vec<u8>{s.as_bytes().chunks_exact(2).map(|v|u8::from_str_radix(std::str::from_utf8(v).unwrap(),16).unwrap()).collect()}
fn words(b:&[u8])->Vec<u32>{b.chunks_exact(4).map(|s|u32::from_le_bytes(s.try_into().unwrap())).collect()}
fn main(){
    let mut total=0;
    for line in std::fs::read_to_string("plans.txt").unwrap().lines(){
        let mut it=line.split(' ');
        let name=it.next().unwrap();
        let mode=it.next().unwrap().parse().unwrap();
        let mut take=||bytes(it.next().unwrap());
        let p=words(&take());let text=take();let code=take();
        let expected:Vec<_>=take().chunks_exact(8).map(|b|u64::from_le_bytes(b.try_into().unwrap())).collect();
        let spans=words(&take());let warnings=take();
        let mut m=vec![0;256];
        loop {
            let status=cl_termination_check(&mut m,&p,&text,&code,mode,0).unwrap_or_else(|e|panic!("{name}: {e:?} capacity {}",m.len()));
            if status==0 {break;}
            assert_eq!(status,2,"{name}");
            assert!(m.len()<1<<24);m.resize(m.len()*2,0);
        }
        let mut d=vec![m[38],m[50],m[33]];
        for i in 0..14 {d.extend([m[64+i],m[80+i]]);}
        let mut s=m[31] as usize;
        while s!=0{
            d.extend(&m[s+1..s+4]);
            for j in 4..6{
                let q=m[s+j] as usize;
                let root=m[q+6] as usize;
                if root==0{d.extend([0,m[q+5]])}
                else if m[root]==0{d.extend([1,m[root+2]])}
                else{let start=m[root+4] as usize; d.extend([2,m[root+5]]);d.extend(&m[start..start+m[root+5] as usize])}
            }
            s=m[s] as usize;
        }
        if d!=expected{
            let i=d.iter().zip(&expected).position(|(a,b)|a!=b).unwrap_or(d.len().min(expected.len()));
            panic!("{name} at {i} K {:?} Rust {:?}",&d[i..d.len().min(i+10)],&expected[i..expected.len().min(i+10)]);
        }
        println!("{name} {} {} {} {} {}",m[33],m[20],m[22],warnings.len(),spans.len());
        total+=m[33];
    }
    println!("{total} sites");
}

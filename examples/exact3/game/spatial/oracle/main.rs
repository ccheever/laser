#[allow(dead_code)]
mod k { include!(env!("K_BINDINGS")); }
fn main() {
    replay(&std::env::args().nth(1).unwrap());
    // The source helper is private. Exercise its exclusive scan law
    // independently before comparing the public batches.
    let mut seed = 1u64;
    for _ in 0..1000 {
        let mut counts = [0u64; 64];
        for n in &mut counts {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            *n = seed >> 32;
        }
        let mut offsets = counts;
        assert!(k::game_space_starts(&mut offsets, false).unwrap());
        for (i,n) in offsets.iter().enumerate() {
            assert_eq!(*n, counts[..i].iter().sum::<u64>());
        }
    }
    println!("1000 exclusive scans matched");
}
fn word(data:&[u8],at:usize)->u32 {
    u32::from_le_bytes(data[at..at+4].try_into().unwrap())
}
fn replay(root:&str) {
    let mut worlds=0;
    let mut total=0;
    for entry in std::fs::read_dir(root).unwrap() {
        let p=entry.unwrap().path();
        let data=std::fs::read(&p).unwrap();
        if !data.starts_with(&u32::MAX.to_le_bytes()){continue}
        let mut at=0;
        let mut world=0;
        while at<data.len(){
            assert_eq!(word(&data,at),u32::MAX);
            let n=word(&data,at+4) as usize;
            at+=8;
            let rows=&data[at..at+36*n];
            at+=36*n;
            let mut requests=Vec::new();
            let mut expected=Vec::new();
            while at<data.len() && word(&data,at)!=u32::MAX {
                let kind=word(&data,at) as usize;
                let count=word(&data,at+52) as usize;
                requests.extend_from_slice(&data[at..at+52]);
                at+=52;
                let width=[2,2,3,9,9,2,2][kind];
                for _ in 0..1+count*width {expected.push(word(&data,at));at+=4;}
                total+=1;
            }
            let mut out=vec![0u32;expected.len()];
            let name=p.file_name().unwrap().to_str().unwrap();
            let size=if name.starts_with("edges-") {if world<2{1.}else{1e-30}}
            else if name.starts_with("extremes-") {match world {0..=3|8..=11=>1e-30,4..=5|12..=15=>2.,_=>1e20}}
            else {2.};
            let progress=k::game_space_batch(rows,&requests,size,8,&mut out).unwrap();
            world+=1;
            assert_eq!(progress.error,0,"{p:?} world {worlds}, request {}",progress.done);
            assert_eq!(progress.done as usize,requests.len()/52);
            assert_eq!(progress.remaining,0);
            if let Some(i)=out.iter().zip(&expected).position(|(x,y)|x!=y){
                panic!("{p:?} world {worlds}, word {i} found {:x}, expected {:x}",out[i],expected[i]);
            }
            worlds+=1;
        }
    }
    println!("{total} requests across {worlds} snapshots matched");
}

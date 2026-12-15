mod bindings {include!(env!("LA_PAGES"));}
fn main() {
    let source=std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    let mut meta=vec![0;81+8*131072];
    let mut pool=vec![0;4194304];
    let mut pos=0;
    let mut total=0;
    let mut owner=0;
    while pos<source.len(){
        let n=u32::from_le_bytes(source[pos..pos+4].try_into().unwrap()) as usize;
        pos+=4;
        let data=&source[pos..pos+40*n];
        let failure=bindings::la_pages_replay(&mut meta,&mut pool,data).unwrap();
        if failure!=0{
            let at=(failure as usize-1)*40;
            let info=data[at..at+40].chunks_exact(4).map(|w|u32::from_le_bytes(w.try_into().unwrap())).collect::<Vec<_>>();
            panic!("owner {owner} of length {n}, row {failure} {info:?} header {:?}",&meta[..17]);
        }
        total+=n;
        pos+=40*n;
        owner+=1;
    }
    println!("native pages {total} operations on {owner} tables");
}

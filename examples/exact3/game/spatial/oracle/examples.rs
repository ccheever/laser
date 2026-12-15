#![allow(unused)]
mod bench;
mod spatial_entries;
#[path="kept/readings.rs"] mod readings;
fn main(){
    use std::io::Write;
    readings::record();
    let mut data=std::fs::File::create("points.bin").unwrap();
    let regular=(0..512u32).map(|i|(i,if i%2==0{1000}else{64000}));
    for (i,n) in regular.chain([(999,1000),(63999,64000),(0,16),(15,16)]) {
        let (p,bits)=bench::sample(i,n);
        data.write_all(&bits.to_le_bytes()).unwrap();
        for v in [p,spatial_entries::sample(i,n,false),spatial_entries::sample(i,n,true)]{
            for c in [v.x,v.y,v.z]{data.write_all(&c.to_le_bytes()).unwrap();}
        }
    }
}

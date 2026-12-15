#![allow(unused)]
mod bench;
mod spatial_entries;
#[path="kept/readings.rs"] mod readings;
fn main(){
    use std::io::Write;
    readings::record();
    let mut data=std::fs::File::create("points.bin").unwrap();
    for i in 0..512u32 {
        let n=if i%2==0{1000}else{64000};
        let (p,bits)=bench::sample(i,n);
        data.write_all(&bits.to_le_bytes()).unwrap();
        for v in [p,spatial_entries::sample(i,n,false),spatial_entries::sample(i,n,true)]{
            for c in [v.x,v.y,v.z]{data.write_all(&c.to_le_bytes()).unwrap();}
        }
    }
}

"""Call the original example helpers without running the timing campaigns."""
from pathlib import Path
import sys,shutil
src,dst=map(Path,sys.argv[1:])
shutil.copytree(src/'examples',dst/'examples',dirs_exist_ok=True)
(dst/'tests/spatial').mkdir(parents=True,exist_ok=True)
shutil.copyfile(src/'tests/spatial/meter.rs',dst/'tests/spatial/meter.rs')
with (dst/'examples/bench.rs').open('a') as f:f.write('''
pub fn sample(i:u32,n:u32)->(Vec3,u64){(place(i,side(n),i%9),Rng(i as u64).bits())}
''')
with (dst/'examples/spatial_entries.rs').open('a') as f:f.write('''
pub fn sample(i:u32,n:u32,clustered:bool)->Vec3{point(i,Args{n,clustered})}
''')
with (dst/'examples/kept/readings.rs').open('a') as f:f.write('''
pub fn record(){
    use std::io::Write;
    let mut out=std::fs::File::create("readings.bin").unwrap();
    for line in KEPT.lines().filter(|l|!l.starts_with('#')) {
        let name=line.split_whitespace().next().unwrap();
        let (a,b)=kept(name).unwrap();
        for ms in [a,a*1.1,b*1.25] {
            out.write_all(&[name.len() as u8]).unwrap();
            out.write_all(name.as_bytes()).unwrap();
            for v in [ms,a,b,ms/a,ms/b]{out.write_all(&v.to_le_bytes()).unwrap();}
            out.write_all(&[beside(name,ms).ends_with("SLOWER") as u8]).unwrap();
        }
    }
}
''')

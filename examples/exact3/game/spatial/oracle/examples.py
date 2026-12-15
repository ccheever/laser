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
    let mut lines=std::fs::File::create("lines.bin").unwrap();
    let mut check=|name:&str,ms:f64,head:bool|{
        let expected=if head{header().to_owned()}else{beside(name,ms)};
        lines.write_all(&(name.len() as u32).to_le_bytes()).unwrap();
        lines.write_all(name.as_bytes()).unwrap();
        lines.write_all(&ms.to_le_bytes()).unwrap();
        lines.write_all(&(head as u32).to_le_bytes()).unwrap();
        lines.write_all(&(expected.len() as u32).to_le_bytes()).unwrap();
        lines.write_all(expected.as_bytes()).unwrap();
    };
    check("",0.,true);
    for v in [0.0625,0.1875,-0.0,-12345.6789,f64::INFINITY,f64::NEG_INFINITY,f64::NAN,1.0e22,f64::MIN_POSITIVE]{
        check("未記録 🎵",v,false);
    }
    check("abcdefghijklmnopqrstuvwxyz1234567890",1.0,false);
    for line in KEPT.lines().filter(|l|!l.starts_with('#')) {
        let name=line.split_whitespace().next().unwrap();
        let (a,b)=kept(name).unwrap();
        check(name,b*1.25,false);
        for ms in [a,a*1.1,b*1.25] {
            out.write_all(&[name.len() as u8]).unwrap();
            out.write_all(name.as_bytes()).unwrap();
            for v in [ms,a,b,ms/a,ms/b]{out.write_all(&v.to_le_bytes()).unwrap();}
            out.write_all(&[beside(name,ms).ends_with("SLOWER") as u8]).unwrap();
        }
    }
}
''')

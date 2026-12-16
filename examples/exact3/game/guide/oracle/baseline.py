from pathlib import Path as P
import sys,os
root=P(os.environ['SOURCE'])
src=root.read_text()
name=P.cwd().name
if name=='sky':
    s=root.with_name('vortex.rs').read_text()
    body=s[s.index('#[derive'):s.index('components!')].replace(', Data)]',')]')
    body+="""
const COUNT:u32=100000;
fn reference(i:u32)->u32 {
 let mut x=VolumetricVortex::default();
 x.sun_dir_density[3]=(i+1) as f32;
 black_box(x).validate().is_ok() as u32
}
fn port(i:u32)->u32{
 let mut row=[0.;32];
 assert!(k::sky_vortex_default(&mut row).unwrap());
 row[11]=(i+1) as f32;
 (k::sky_vortex_validate(&black_box(row)).unwrap()==0) as u32
}
"""
elif name=='sounding':
    expression=src.split('.map(|i| ',1)[1].split(')\n',1)[0]
    body="""
const COUNT:u32=480000;
fn reference(index:u32)->u32 {
 let i=(index%480) as i32;
 (EXPRESSION) as u16 as u32
}
fn port(i:u32)->u32{k::sounding_sample(i%480).unwrap()}
""".replace('EXPRESSION',expression)
else:
    body=src[src.index('pub const SECTIONS'):src.index('#[cfg(test)]\nmod tests')]
    body+="""
const COUNT:u32=20000;
fn reference(i:u32)->u32{
 let s=if i%2==0 {"// guide:shape\\nbody// guide:shape:end"} else {""};
 check_examples("",black_box(s)).is_err() as u32
}
fn port(i:u32)->u32{
 let s=if i%2==0 {"// guide:shape\\nbody// guide:shape:end"} else {""};
 (k::guide_check(b"",black_box(s.as_bytes())).unwrap()!=0) as u32
}
"""
(P(sys.argv[1])/'bench.rs').write_text(P('oracle/bench.rs').read_text()+body)

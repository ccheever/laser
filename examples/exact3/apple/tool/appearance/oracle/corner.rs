include!("corner.in");

include!("raster.rs");

fn main() {
    sample_rasters();
    let region = Region {x:1,y:1,w:48,h:32};
    let mut seed=42u32;
    let mut samples=vec![];
    for mask in [0,1,2,4,8,9,15] {
        for (x,y) in [(3.5,3.5),(44.5,3.5),(3.5,28.5),(44.5,28.5),(24.,16.)] {
            samples.push((x,y,12.,2.,mask));
        }
    }
    for border in [0.,2.,6.] {
        for (x,y) in [(0.,12.),(1.,12.),(-1.,12.),(3.,12.),(5.,5.),(5.1,5.9),
                     (4.9,5.1),(6.,12.),(12.,0.),(12.,3.),(12.01,0.),(0.,12.01),
                     (9.,8.),(7.,12.),(12.,7.),(0.,0.),(9.,12.)] {
            samples.push((x,y,12.,border,15));
        }
    }
    samples.extend([(0.,0.,0.,0.,15),(24.,0.,24.,0.,1),(0.,16.,16.,0.,1)]);
    for _ in 0..64 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        samples.push(((seed%96) as f64*0.5,((seed>>8)%64) as f64*0.5,12.,4.,15));
    }
    for (x,y,r,b,m) in samples {
        let portable=on_corner_aa(x,y,&region,r,b,m);
        let platform=platform_corner(x,y,&region,r,b,m);
        let u=if x>24. {48.-x} else {x};
        let v=if y>16. {32.-y} else {y};
        let a=libm::hypot(u-r,v-r).to_bits();
        let diff=a.abs_diff((u-r).hypot(v-r).to_bits());
        println!("[\"corner\",{x},{y},{r},{b},{m},{portable},{a},{diff},{platform}]");
    }
}

include!("raster.in");

fn sample_rasters() {
    // Use a crop with an RGB or RGBA halo. Keep alpha deliberately different.
    let region=Region{x:1,y:1,w:8,h:6};
    for &(label,radius,border,corners) in &SHAPES {
        for (id,delta) in [0,64,65,80,81,88,89,255].into_iter().enumerate() {
            let mc=3+id%2;
            let ac=3+(id/2)%2;
            let mut left=Pixels{width:10,height:8,channels:mc,bytes:vec![0;80*mc]};
            let mut right=Pixels{width:10,height:8,channels:ac,bytes:vec![0;80*ac]};
            if ac==4 {for p in right.bytes.chunks_mut(ac) {p[3]=255;}}
            for &i in &[0,11,18,61,68,79,35] {
                if i%2==0 {left.bytes[i*mc+(id%3)]=delta;}
                else {right.bytes[i*ac+(id%3)]=delta;}
            }
            if delta==255 {right.bytes[ac*79]=19;}
            let masked=((),left);
            let actual=((),right);
            let scale=0.25;
            include!("compare.in");
        }
    }
    for attempt in [1,15,16] {
        for sharp in [100,101] {
            for gray in [0,50,51,usize::from(u16::MAX),u32::MAX as usize] {
                for blurred in [0,1,100,101,102,103] {
                    let tones=[[0,blurred],[sharp,gray]];
                    let answer=blur_result(tones,attempt);
                    println!("[\"blur\",{attempt},{sharp},{gray},{blurred},{answer}]");
                }
            }
        }
    }
}

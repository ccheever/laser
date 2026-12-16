#[allow(dead_code,unused_imports)] #[path="asciiabi/ascii.rs"] mod k;

fn main(){
    let mut seed=0x5eed_u32;
    let alphabet=b"0123456789.,+-:%$";
    let mut widths=[0;17];
    let mut s=Vec::with_capacity(80);
    let mut checks=0;
    for i in 0..1_000_000u32 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        for (j,w) in widths.iter_mut().enumerate() {
            *w=((seed.rotate_left(j as u32) as f64)/65536.).to_bits();
        }
        s.clear();
        for j in 0..(i%32) {
            s.push(alphabet[(seed.rotate_left(j)%17) as usize]);
        }
        if i%3==0 { s.push((i/3) as u8); }
        if i%7==0 { widths[(seed%17) as usize]=f64::NAN.to_bits(); }
        let start=if i%19==0 {u32::MAX} else {i%4};
        let n=if i%23==0 {u32::MAX} else {(s.len() as u32).saturating_sub(start)};
        let reference=(||{
            if n==0 {return None;}
            let mut sum=0.;
            for ch in s.get(start as usize..start.checked_add(n)? as usize)? {
                let w=f64::from_bits(widths[alphabet.iter().position(|v|v==ch)?]);
                if w.is_nan() {return None;}
                sum+=w;
            }
            Some(sum.to_bits())
        })().unwrap_or(u64::MAX);
        assert_eq!(k::apple_text_ascii(&s,start,n,&widths).unwrap(),reference,"{i}: {s:?}");
        let file=i%4;
        let count=(seed%5) as usize;
        s.clear();
        for _ in 0..count {s.extend(b"clampBaseline(");}
        if i%2==0 {s.extend(b"run.style.numeric == SceneKernelFontVariantNumeric.tabularnums.rawValue");}
        if i%5==0 {s.extend(b"func clampBaseline(_ baseline: CGFloat, height: Float) -> Float");}
        s.push((seed>>16) as u8);
        let want=std::str::from_utf8(&s).is_ok_and(|t|{
            let n=t.matches("clampBaseline(").count();
            match file {
                0=>n==3 && t.contains("func clampBaseline(_ baseline: CGFloat, height: Float) -> Float"),
                1=>n==1,
                2=>n==3 && t.matches("run.style.numeric == SceneKernelFontVariantNumeric.tabularnums.rawValue").count()==1,
                _=>false
            }
        });
        assert_eq!(k::apple_text_swift(&s,file).unwrap(),want,"{i}: {s:?}");
        checks+=1;
    }
    println!("{checks}");
}

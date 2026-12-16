extern crate alloc;
// Extracted Rust functions stay in a separate module. The native K
// entry is called on every case, including malformed byte sequences.
pub fn random(seed: u32) -> usize {
    let mut x=seed;
    let mut p=plan("placeholder",1);
    let index=p.strings.iter().position(|s|s=="placeholder").unwrap();
    let mut pool=String::new();
    let mut rows=[0,4,4,0,0,0,1,0];
    let stack=[1,2,3,4,5,6,7,8];
    let members=[0,1,2,3,4,5,6,7];
    let mut cases=0;
    for i in 0..1_000_000 {
        x=x.wrapping_mul(1664525).wrapping_add(1013904223);
        let digits=match i%8 {
            0=>format!("-{}e{}",x>>16,(x&1023) as i32-512),
            1=>format!("+.{}",x>>4),
            2=>format!("{}.",x),
            3=>format!("{}e-{}",x,x&255),
            4=>format!("{}.{:08}",x>>16,x&65535),
            5=>["0","-0","+0e3","1E","+",".","-1.3e+","nan"][x as usize%8].into(),
            6=>format!("{}{}{}",x,char::from((i>>3) as u8),x>>12),
            _=>format!("{}",x),
        };
        let unit=["px","rem","em","%", "","Px"," px","vw"][(x>>20) as usize%8];
        let value=format!("{digits}{unit}");
        pool.clear();
        pool.push_str("none");
        pool.push_str(&value);
        p.strings.set(index,value.as_str());
        rows[3]=pool.len() as u32;
        let bound=exact_core_plan::theme_fixed_literal(&p,"none").map_or(u32::MAX as u64,|s|{
            let lo=4+value.find(s).unwrap() as u64;
            ((lo+s.len() as u64)<<32)|lo
        });
        assert_eq!(ffi::cp_fixed_literal(pool.as_bytes(),&rows,b"none").unwrap(),bound,"literal {i} {value:?}");
        assert_eq!(ffi::cp_fixed_scalar(pool.as_bytes(),&rows,b"none").unwrap(),bound,"scalar {i} {value:?}");
        let subtract=x&32!=0;
        let math=exact_core_plan::math_px(&Value::str(&digits),"","",subtract)
            .map(u64::from_le_bytes).unwrap_or(0x7ff8000000000000);
        assert_eq!(ffi::cp_math_px(digits.as_bytes(),b"",b"",subtract).unwrap(),math,"math {i} {digits:?}");
        let text=match i%4 {
            0=>format!("{value}\t{digits}%"),
            1=>format!("1px {digits}%\n-23px"),
            2=>format!("{digits} 0 0"),
            _=>value.clone(),
        };
        let axes=parse_translate_parts_open(&text).map(|(a,b,c)|[a[0],a[1],b[0],b[1],c].map(f32::to_bits));
        let mut dst=[0;5];
        let ok=ffi::cp_styles_translate_parts(text.as_bytes(),&mut dst).unwrap();
        assert_eq!(ok.then_some(dst),axes,"axes {i} {text:?}");
        let percent=format!("{digits}%");
        let expected=Size::parse(&Value::str(&percent))
            .and_then(|s|s.resolve(BodyFont::from_points(16.).unwrap()).ok()).map(|s|s.points().to_bits());
        let mut font=[0;3];
        let st=ffi::cp_styles_stage(false,0,percent.as_bytes(),16f32.to_bits(),false,&mut font).unwrap();
        assert_eq!((st==1).then_some(font[2] as u32),expected,"percent {i} {percent:?}");
        let prefix=["#","//","+",".","https:","file://","/","xx","fit-content,",""][((x>>5)%10) as usize];
        let url=format!("{prefix}{}:{digits}",char::from((x>>13) as u8));
        assert_eq!(ffi::cp_styles_href(url.as_bytes(),false).unwrap(),href(&url),"href {i} {url:?}");
        let split=url.split(|c:char|c==','||c.is_ascii_whitespace()).any(|w|w=="fit-content");
        assert_eq!(ffi::cp_styles_fit_content(url.as_bytes()).unwrap(),split,"detent {i} {url:?}");
        let part=["'serif'","ui-monospace","sans-serif","serif","UI-ROUNDED","'",",",""][((x>>16)%8) as usize];
        let key=match i%4 {
            0=>format!("#{}",x%10),
            1=>format!("{digits},{part}"),
            2=>format!("{part},'a,b'"),
            _=>format!("\u{a0}{part}  "),
        };
        let idx=font_family_stack(&p,&key).map_or(u32::MAX,u32::from);
        assert_eq!(ffi::cp_styles_stack(key.as_bytes(),b"",&[],&stack,&members).unwrap(),idx,"stack {i} {key:?}");
        let bad=[(i&255) as u8,0xff];
        assert!(!ffi::cp_styles_href(&bad,false).unwrap());
        assert!(!ffi::cp_styles_translate_parts(&bad,&mut dst).unwrap());
        cases+=1;
    }
    cases
}

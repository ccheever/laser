use super::*;
use exact_scene_images as images;

pub fn run() {
    let mut count=0;
    for name in images::Role::SPELLINGS.split(' ').chain(["img","presentation","","\u{b}","\u{a0}","\u{2002}","\u{3000}","garbage","🇨🇦","nonsense tab link"]) {
        for v in [name.to_owned(),name.to_uppercase(),format!("\r\twrong {name}\nbutton")] {
            let core=Role::authored(&v).map(|r|r.map_or(u32::MAX-1,|r|r as u32)).unwrap_or(u32::MAX);
            let image=images::Role::authored(&v).map(|r|r.map_or(u32::MAX-1,|r|r as u32)).unwrap_or(u32::MAX);
            assert_eq!(ffi::scene_authored(v.as_bytes(),false).unwrap(),core,"{v}");
            assert_eq!(ffi::scene_authored(v.as_bytes(),true).unwrap(),image,"{v}");
            count+=2;
        }
    }
    let mut seed=33;
    for i in 0..1024 {
        let fit=i&1;
        let extend=i&2;
        let tint=(i&4!=0).then(||[random(&mut seed),random(&mut seed)]);
        let ink=i&8;
        let render=i&16;
        let palette: Vec<_>=(0..i%7).map(|_|[random(&mut seed),random(&mut seed),random(&mut seed)]).collect();
        let style=images::ImageStyle::for_image(i,fit,extend,tint,ink,render,&palette);
        let mut row=[99;18];
        let got=ffi::scene_for_image(i,fit,extend,tint.as_ref().map_or(&[],|t|&t[..]),ink,render,palette.as_flattened(),&mut row).unwrap();
        assert_eq!(got,style.is_some() as u32);
        if let Some(s)=style {
            assert_eq!(row,[s.node,s.fit,s.extend,s.tint,s.light,s.dark,s.symbol_ink,s.symbol_rendering,s.palette_count,
                           s.palette_1_light,s.palette_1_dark,s.palette_1_role,s.palette_2_light,s.palette_2_dark,s.palette_2_role,
                           s.palette_3_light,s.palette_3_dark,s.palette_3_role]);
        } else {
            assert_eq!(row,[99;18]);
        }
    }
    println!("{count} role lookups and 1024 image styles matched");
}

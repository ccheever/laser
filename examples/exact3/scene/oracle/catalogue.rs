use super::*;
use exact_scene_images as images;

pub fn run() {
    let mut count=0;
    let mut check=|v:&str|{
        let core=Role::authored(v).map(|r|r.map_or(u32::MAX-1,|r|r as u32));
        let image=images::Role::authored(v).map(|r|r.map_or(u32::MAX-1,|r|r as u32));
        for (images,answer) in [(false,core),(true,image)]{
            let got=ffi::scene_authored(v.as_bytes(),images).unwrap();
            assert_eq!(got,answer.as_ref().copied().unwrap_or(u32::MAX),"{v:?}");
            if let Err(message)=answer{
                let mut dst=vec![0;v.len()+64];
                let n=ffi::scene_role_error(v.as_bytes(),&mut dst).unwrap();
                assert_eq!(&dst[..n as usize],message.as_bytes(),"{v:?}");
            }
            count+=1;
        }
    };
    let names=images::Role::SPELLINGS.split(' ').chain(["img","presentation","","\u{b}","\u{a0}","\u{2002}","\u{3000}","garbage","🇨🇦","nonsense tab link"]).collect::<Vec<_>>();
    for &name in &names {
        for v in [name.to_owned(),name.to_uppercase(),format!("\r\twrong {name}\nbutton")] {
            check(&v);
        }
    }
    let mut state=7463;
    let mut list=String::new();
    for i in 0..1_000_000 {
        list.clear();
        for j in 0..i%5 {
            let item=names[(random(&mut state)>>8) as usize%names.len()];
            if j>0{list.push([' ', '\n','\t','\r','\x0c','\x0b','\u{2002}','\0'][i%8])}
            for c in item.chars(){
                list.push(if random(&mut state)&256==0{c.to_ascii_uppercase()}else{c})
            }
        }
        check(&list);
    }
    let mut scalars=0;
    for c in (0..=0x10ffff).filter_map(char::from_u32){
        let mut buf=[0;4];
        let value=c.encode_utf8(&mut buf);
        let blank=ffi::scene_authored(value.as_bytes(),false).unwrap()==u32::MAX-1;
        assert_eq!(blank,c.is_whitespace(),"U+{:04X}",c as u32);
        for (upper,expected) in [(false,c.to_lowercase().to_string()),(true,c.to_uppercase().to_string())] {
            let mut mapped=[0;12];
            let n=ffi::base_case(value.as_bytes(),upper,&mut mapped).unwrap();
            assert_eq!(n,expected.len() as i64,"{c:?} upper={upper}");
            assert_eq!(&mapped[..n as usize],expected.as_bytes(),"{c:?} upper={upper}");
        }
        scalars+=1;
    }
    println!("{scalars} Unicode White_Space and upper/lower mappings matched");
    let mut styles=0;
    let mut seed=33;
    for i in 0..1024 {
        styles+=1;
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
    println!("{count} role lookups and {styles} image styles matched");
}

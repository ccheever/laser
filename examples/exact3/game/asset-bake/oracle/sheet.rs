use exact_game_asset::record::Sampling;
use exact_game_asset_bake::{layout,png::Image,settings::Settings,Seed,Seeds};
use crate::hex;

fn words(v:&[u32])->String{hex(&v.iter().flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>())}

pub fn harvest(){
    let mut state=123456789u32;
    for (idx,(w,h,cols,rows,layer,named,whole)) in [
        (6,4,3,2,20,0,false),(4,4,0,0,7,2,false),(4,4,0,0,16,2,false),
        (4,4,2,2,2,0,true),(4,4,0,0,4,0,false),
        (4,4,2,2,12,1,false),(4,4,0,0,12,3,false),(5,7,2,3,20,0,false),
        (u32::MAX,3,1,1,4096,0,false),(4,4,0,0,6,1,true),
    ].into_iter().enumerate(){
        let mut s=Settings::default();
        if cols!=0{s.grid=Some([cols,rows]);}
        if whole{s.whole=Some("tiles");}
        let mut names=Vec::new();
        let mut cells=Vec::new();
        for &(name,rect,pivot) in &[("z",[1u32,0,3,3],[-7i32,4]),("a",[0,1,3,2],[0,-1]),("bad",[1,0,u32::MAX,1],[0,0])][..named]{
            s.rects.push((name.into(),rect,pivot));
            let start=names.len() as u32;
            names.extend_from_slice(name.as_bytes());
            cells.extend([start,names.len() as u32]);
            cells.extend(rect);
            cells.extend(pivot.map(|v|v as u32));
            cells.extend([0,0]);
        }
        for (j,(seed,bit)) in [(None,4),(None,0),(Some(Seed::NoBorder),12),(Some(Seed::BorderAroundFile),20),
        (Some(Seed::LayerUnchecked),36),(Some(Seed::NoBleed),132),(Some(Seed::BleedInSource),260),(Some(Seed::PaletteHeld),516),(Some(Seed::RefusedAfterHeld),68)].into_iter().enumerate(){
            if idx>=5 && j!=0 && j!=4{continue;}
            if idx==8 && j==1 {continue;}
            let seeds=seed.map(Seeds::seeded).unwrap_or_default();
            let sampling=if j==1{Sampling::Nearest}else{Sampling::Linear};
            let [c,r]=s.grid.unwrap_or([1,1]);
            let header=[w,h,c,r,bit|u32::from(cols!=0)|u32::from(whole)*2,layer];
            let mut src=vec![];
            let mut result=Vec::new();
            let mut pixels=Vec::new();
            match layout::plan([w,h],&s,sampling,layer,seeds){
                Ok(plan)=>{
                    for i in 0..w*h {
                        state=state.wrapping_mul(1664525).wrapping_add(1013904223);
                        src.extend([(state>>24) as u8,(state>>16) as u8,state as u8,if i%3!=1{0}else{213}]);
                    }
                    let laid=layout::lay(Image{width:w,height:h,rgba:src.clone()},&plan,seeds).unwrap();
                    use exact_game_asset::record::{Cut,write_picture};
                    let cut=match laid.grid{
                        Some([cols,rows])=>Cut::Grid{cols,rows},
                        None=>Cut::Rects(&laid.rects)
                    };
                    let output=write_picture(laid.size,laid.sampling,laid.border as u8,cut,&laid.pixels);
                    let png=crate::encode::rgba_png(w,h,&src);
                    println!("makesheet 0 {} {} {} {} {}",words(&header),hex(&names),words(&cells),hex(&png),hex(&output));
                    result.extend([0,laid.size[0],laid.size[1],laid.border]);
                    for v in laid.rects{result.extend([v.name as u32,(v.name>>32) as u32,v.x,v.y,v.w,v.h,v.pivot[0] as u32,v.pivot[1] as u32]);}
                    pixels=laid.pixels;
                }
                Err(f)=>{
                    assert_eq!(f.id,"A-layout");
                    println!("layoutfault {} {} {} {} {}",words(&header),hex(&names),words(&cells),
                        hex(f.message.as_bytes()),hex(f.fix.as_bytes()));
                    result.push(if f.message.contains("cut both"){1}else if f.message.contains("outside"){2}
                    else if f.message.contains("does not divide"){3}else if f.message.contains("larger than a layer"){4}
                    else if f.message.contains("more than a picture"){5}else{panic!("{f:?}")});
                }
            }
            if result[0]!=0 && w<10{
                let png=crate::encode::rgba_png(w,h,&vec![0;(w*h*4)as usize]);
                println!("makesheet {} {} {} {} {} ",result[0],words(&header),hex(&names),words(&cells),hex(&png));
            }
            println!("sheet {} {} {} {} {} {}",words(&header),hex(&names),words(&cells),hex(&src),words(&result),hex(&pixels));
        }
    }
}

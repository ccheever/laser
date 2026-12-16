use crate::hex;
use exact_game_asset_bake::Seeds;
use crate::gltf_json::{self,Json};
use std::collections::{BTreeMap,BTreeSet};

fn words(v:&[u32])->String{
    hex(&v.iter().flat_map(|w|w.to_le_bytes()).collect::<Vec<_>>())
}

pub fn harvest(){
    let png=crate::encode::rgba_png(4,2,&[0;32]);
    for (old,new,code,needle) in [
        ("?","?",0,""),("forward","reverse",0,""),("forward","pingpong",0,""),
        ("pivot","unknown",0,""),("hitbox","abc",0,""),("lift","absent",0,""),
        ("\"x\":1,\"y\":2","\"x\":-1,\"y\":-2",0,""),
        ("\"duration\":45","\"duration\":1",0,""),
        ("\"to\":2","\"to\":3",24,"tuck"),
        ("\"x\":2,\"y\":0","\"x\":5,\"y\":0",8,"land"),
        ("\"filename\":\"tuck\"","\"filename\":\"other\"",0,""),
        ("\"filename\":\"tuck\"","\"filename\":\"idle\"",21,"duplicate"),
        ("\"frames\"","\"wrong\"",1,"array"),
        ("\"duration\":45","\"duration\":0",14,"zero duration"),
        ("\"duration\":45","\"duration\":-1",13,"duration:"),
        ("sourceSize","missing",4,"w:"),
        ("\"w\":8,\"h\":8","\"w\":8,\"h\":null",5,"h:"),
        ("\"x\":0","\"x\":null",6,"x:"),
        ("\"y\":0","\"y\":-1",7,"y:"),
        ("\"x\":1,\"y\":2","\"x\":1.5,\"y\":2",9,"signed"),
        ("\"x\":1,\"y\":2","\"x\":2147483647,\"y\":2",10,"exceeds i32"),
        ("\"duration\":45","\"rotated\":true,\"duration\":45",12,"rotated"),
        ("\"duration\":45","\"rotated\":0,\"duration\":45",11,"boolean"),
        ("\"w\":2","\"w\":1",15,"trimmed"),
        ("\"w\":4,\"h\":2","\"w\":3,\"h\":2",3,"PNG"),
        ("\"name\":\"tuck\"","\"name\":null",16,"text"),
        ("\"frame\":0","\"frame\":-1",17,"unsigned"),
        ("\"frame\":1","\"frame\":0",18,"duplicate frame"),
        ("lift","pivot",19,"duplicate slice"),
        ("filename","fname",20,"filename"),
        ("\"from\":0","\"from\":-1",22,"from"),
        ("\"to\":2","\"to\":null",23,"to"),
        ("\"forward\"","2",25,"direction"),
        ("forward","sideways",26,"invalid direction")
    ]{
        let s=SHEET.replacen(old,new,1);
        let mut data=vec![];
        let mut names=vec![];
        match read(s.as_bytes(),&png,Seeds::default()){
            Ok(sheet)=>{
                assert_eq!(code,0,"{old}");
                data.extend([sheet.frames.len()as u32,sheet.tags.len()as u32,
                    2*u32::from(sheet.hitbox.is_some())+4*u32::from(sheet.lift.is_some())]);
                for (i,f) in sheet.frames.iter().enumerate(){
                    names.extend(f.name.as_bytes());names.push(0);
                    data.push(f.duration);
                    data.extend(f.size);
                    data.extend(f.pivot.map(|v|v as u32));
                    data.extend(sheet.rects[i].1);
                    data.extend(sheet.rects[i].2.map(|v|v as u32));
                    data.extend(sheet.hitbox.as_ref().map(|v|v[i]).unwrap_or_default().map(|v|v as u32));
                    data.push(sheet.lift.as_ref().map_or(0,|v|v[i])as u32);
                }
                for tag in &sheet.tags{
                    names.extend(tag.name.as_bytes());names.push(0);
                    data.extend([tag.from as u32,tag.to as u32,tag.direction as u32]);
                }
            }
            Err(e)=>{
                assert!(code!=0 && e.contains(needle),"{old} {e}");
                names.extend_from_slice(e.as_bytes());
            },
        }
        println!("sprite {code} {} {} {}",hex(s.as_bytes()),words(&data),hex(&names));
    }
    let mut sheet=read(SHEET.as_bytes(),&png,Seeds::default()).unwrap();
    for i in 0..sheet.frames.len(){sheet.frames[i].cell=2-i as u32;}
    for (i,value) in [16777217,-16777217,i32::MAX].into_iter().enumerate(){
        let tag=Tag{name:"tag".into(),from:0,to:2,direction:Direction::Forward};
        let old=sheet.lift.as_mut().unwrap()[i];
        sheet.lift.as_mut().unwrap()[i]=value;
        let Err(why)=tag.clip("group",&sheet,60)else{panic!()};
        println!("tagerror 2 {} {} {}",hex(sheet.frames[i].name.as_bytes()),words(&[0,0,i as u32,6,value as u32]),hex(why.as_bytes()));
        sheet.lift.as_mut().unwrap()[i]=old;
    }
    for dir in [Direction::Forward,Direction::Reverse,Direction::PingPong,Direction::PingPongReverse]{
        for (to,hz) in [(0,60),(1,60),(2,60),(2,0),(2,1),(2,1000),(2,99999999)]{
            let tag=Tag{name:"tag".into(),from:0,to,direction:dir};
            let mut trace=vec![];
            match tag.boundaries(&sheet,hz){
                Ok((end,starts))=>{
                    trace.extend([0,end]);
                    let clip=tag.clip("group",&sheet,hz).unwrap();
                    let hit=sheet.hitbox.iter().flatten().flatten().map(|v|*v as u32).collect::<Vec<_>>();
                    let lift=sheet.lift.iter().flatten().map(|v|*v as u32).collect::<Vec<_>>();
                    println!("tagclip {} {to} {hz} {} {} {}",dir as u32,words(&hit),words(&lift),hex(&exact_game_core::data::encode(&clip)));
                    for (tick,i) in starts{trace.extend([tick,i as u32,sheet.frames[i].cell]);}
                }
                Err(e)=>{
                    let w=e.split_whitespace().collect::<Vec<_>>();
                    let index=w[3].parse().unwrap();
                    let rounded=w[8].parse::<u64>().unwrap();
                    let end=w[11].parse().unwrap();
                    trace.extend([1,end,index,rounded as u32,(rounded>>32)as u32]);
                    println!("tagerror 1 {} {} {}",hex(sheet.frames[index as usize].name.as_bytes()),words(&trace),hex(e.as_bytes()));
                }
            }
            println!("ticks {} {to} {hz} {}",dir as u32,words(&trace));
        }
    }
}

pub fn binding(){
    use exact_game_asset::record::{Cut,Rect,Sampling,write_picture};
    let png=crate::encode::rgba_png(4,2,&[0;32]);
    let mut sheet=read(SHEET.as_bytes(),&png,Seeds::default()).unwrap();
    let mut names=Vec::new();
    let mut offsets=vec![0u32];
    let mut rects=Vec::new();
    for f in &sheet.frames{
        names.extend(f.name.as_bytes());
        offsets.push(names.len()as u32);
        rects.push(Rect{name:exact_game_core::data::fnv1a(f.name.as_bytes()),x:0,y:0,w:1,h:1,pivot:[0,0]});
    }
    rects.reverse();
    let picture=|rs:&[Rect]|write_picture([4,2],Sampling::Nearest,0,Cut::Rects(rs),&[255;32]);
    for src in [picture(&rects),picture(&rects[..2]),vec![]]{
        let binding=sheet.bind_cells(&src);
        let why=binding.as_ref().err().cloned().unwrap_or_default();
        let (code,data)=match binding{
            Ok(())=>(0,sheet.frames.iter().map(|f|f.cell).collect::<Vec<_>>()),
            Err(e) if e=="invalid baked picture"=>(1,vec![]),
            Err(e) if e.contains("missing baked rectangle")=>(2,vec![e.split_whitespace().nth(1).unwrap().parse().unwrap()]),
            Err(e)=>panic!("{e}"),
        };
        println!("bind {} {} {} {code} {} {}",hex(&src),hex(&names),words(&offsets),words(&data),hex(why.as_bytes()));
    }
}

pub fn layers(){
    let png=crate::encode::rgba_png(4,2,&[0;32]);
    let get=||read(SHEET.as_bytes(),&png,Seeds::default()).unwrap();
    for variant in 0..17{
        let mut target=get();
        let mut next=get();
        match variant{
            1=>{target.frames.pop();},
            2=>{next.frames.pop();},
            3=>next.frames[1].duration+=1,
            4=>next.frames[2].cell+=1,
            5=>next.frames[0].pivot[0]+=1,
            6=>next.frames[2].size[1]+=1,
            7=>next.frames[2].name.push('!'),
            8=>next.tags[0].name.push('!'),
            9=>{target.tags.pop();},
            10=>{next.tags.pop();},
            11=>next.hitbox.as_mut().unwrap()[2][2]+=1,
            12=>next.lift.as_mut().unwrap()[1]+=1,
            13=>{target.hitbox=None;target.lift=None;},
            14=>{next.hitbox=None;next.lift=None;},
            15=>{target.hitbox=None;next.lift=None;},
            16=>{for sheet in [&mut target,&mut next]{
                sheet.frames.clear();sheet.tags.clear();sheet.hitbox=None;sheet.lift=None;
            }},
            _=>{}
        }
        let (x,xs)=layer_loan(&target);
        let (y,ys)=layer_loan(&next);
        let result=join(&mut target,next);
        let reason=result.as_ref().err().cloned().unwrap_or_default();
        let (code,index)=match result{
            Ok(())=>(0,0),
            Err(e)=>{
                let code=if e.contains("frame counts"){1}else if e.contains("must share"){2}
                         else if e.contains("playback"){3}else if e.contains("hitbox"){4}
                         else if e.contains("lift"){5}else{panic!("{e}")};
                let index=if code==3{
                    let name=e.split_whitespace().nth(1).unwrap();
                    get().tags.iter().position(|t|t.name==name).unwrap()
                }else{e.split_whitespace().nth(1).unwrap().trim_end_matches(':').parse().unwrap()};
                (code,index)
            }
        };
        let take=if code==0{(target.hitbox.is_some()as u32-x[2])+2*(target.lift.is_some()as u32-x[3])}else{0};
        println!("layers {code} {index} {take} {} {} {} {} {}",words(&x),words(&y),hex(&xs),hex(&ys),hex(reason.as_bytes()));
    }
}

pub fn timelines(){
    let png=crate::encode::rgba_png(4,2,&[0;32]);
    for sequence in ["","a","aba","bbabca","abcabc","edcba","aabbbbcccc"]{
        let mut names=String::new();
        let mut ranges=vec![];
        let mut loans=vec![];
        for (i,c) in sequence.chars().enumerate(){
            let name=c.to_string();
            let p=names.len();
            names.push_str(&name);
            ranges.extend([p as u32,names.len()as u32]);
            loans.push((i.to_string(),name,read(SHEET.as_bytes(),&png,Seeds::default()).unwrap()));
        }
        let groups=collect_sheets(loans.into_iter()).unwrap();
        let mut expected=groups.values().map(|(file,_)|file.parse::<u32>().unwrap()).collect::<Vec<_>>();
        let n=expected.len();
        for (i,c) in sequence.chars().enumerate(){
            let first=groups[&c.to_string()].0.parse::<u32>().unwrap();
            expected.push(if first==i as u32{u32::MAX}else{first});
        }
        println!("timeline {n} {} {} {}",hex(names.as_bytes()),words(&ranges),words(&expected));
    }
}

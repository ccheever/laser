use crate::hex;
use exact_game_asset_bake::{settings::{manifest, settings, PictureEncodings},Fault};

fn errors(errors:Vec<(u32,Fault)>)->(Vec<u32>,Vec<u8>){
    let mut words=vec![errors.len() as u32];
    let mut strings=Vec::new();
    for (line,f) in errors {
        words.extend([line,match f.id {"A-setting"=>2,"A-syntax"=>1,_=>unreachable!()}]);
        for s in [f.message, f.fix, f.nearest.unwrap_or_default()] {
            words.push(s.len() as u32);
            strings.extend_from_slice(s.as_bytes());
        }
    }
    (words,strings)
}

fn collect(text:&str, is_manifest:bool){
    let mut h=[0u32;19];
    let mut extra=Vec::new();
    let mut strings=Vec::new();
    let mut add=|s:String|{strings.extend(s.as_bytes());s.len() as u32};
    let filter=|s:String| match s.as_str() {"Nearest"=>1,"Linear"=>2,_=>unreachable!()};
    let faults=if is_manifest {
        manifest(text).map(|m|{
            h[0]=m.groups.len() as u32;
            h[2]=filter(format!("{:?}",m.filter));
            h[3]=m.layer;
            h[4]=m.pool.unwrap_or_default();
            h[14]=m.pool.is_some() as u32;
            h[5]=m.limit;
            h[6]=m.delivered.is_some() as u32;
            let amount=m.delivered.unwrap_or_default();
            h[7]=amount as u32;
            h[8]=(amount>>32) as u32;
            let tags=match m.model_pictures {
                PictureEncodings::Rgba8=>vec![0],
                PictureEncodings::Single(e)=>vec![e as u32],
                PictureEncodings::Variants(v)=>v.into_iter().map(|x|x as u32).collect(),
            };
            h[9]=tags.len() as u32;
            h[10..10+tags.len()].copy_from_slice(&tags);
            for (name,n) in m.groups {extra.extend([0,add(name),n as u32,(n>>32) as u32,0,0,0,0]);}
        })
    }else{
        settings(text).map(|s|{
            h[0]=s.rects.len() as u32;
            if let Some(f)=s.filter {h[2]=filter(format!("{f:?}"));}
            if let Some([w,v])=s.grid {h[3]=1;h[4]=w;h[5]=v;}
            h[6]=match s.whole {None=>0,Some("tiles")=>1,Some("glyphs")=>2,_=>unreachable!()};
            h[7]=s.keepers.unwrap_or(0);
            h[10]=s.pack_pcm.unwrap_or(0);
            if let Some(g)=s.group {h[11]=1;h[13]=add(g);}
            if let Some((file,group))=s.aseprite {h[14]=1;h[16]=add(file);h[18]=add(group);}
            for (name,r,p) in s.rects {
                extra.extend([0,add(name),r[0],r[1],r[2],r[3],p[0] as u32,p[1] as u32]);
            }
        })
    };
    let (words,strings)=match faults {
        Ok(())=>(std::iter::once(0).chain(h).chain(extra).collect(),strings),
        Err(e)=>errors(e),
    };
    let words=words.into_iter().flat_map(u32::to_le_bytes).collect::<Vec<_>>();
    let kind=if is_manifest {"manifest"} else {"settings"};
    println!("{kind} {} {} {}",hex(text.as_bytes()),hex(&words),hex(&strings));
}

pub fn harvest(){
    for s in [
        "grid 4 2\nfilter nearest\npack-pcm",
        "", "//nothing\r\n\t", "grid 1 pivot 2\ngrid 3 4", "rect \"idle\" 0 2 9 11",
        "tiles\nkeepers 8\nglyphs\nfilter linear", "keepers 1", "keepers 0", "keepers 9",
        "keepers -1", "keepers", "keepers 1\ntiles", "grid 1 2 3", "grid 4294967296 1",
        "grid -1 0", "rect name", "rect \"a\" 0 0 2 4 pivot 2147483648 -2147483649",
        "rect \"a\" 0 1 2", "rect \"a\" 0 1 2 3\nrect \"b\" 1 2 3 4 0 0",
        "group \"a\\\"b\\\\c\\d\" //hi", "group name", "group \"\"", "group \"ひらがな\"",
        "aseprite \"file\" timeline \"group\"", "aseprite \"\" timeline \"x\"",
        "aseprite \"x\" timeline \"y\"\naseprite \"a\" timeline \"b\"",
        "tiles x", "glyphs x", "grid \"x\" 2", "filter", "filter true", "pack-pcm\npack-pcm",
        "pack-pcm x", "group \"bad", "grdi 2 1", "unknown\nfilter oops\nkeepers 2",
        "\"x\"", "❤️", "猫", "garbage\n@", "grid 1 1\r\n/\n", "keepers 9223372036854775808"
    ] {collect(s,false)}
    for s in [
        "layer 16384\npool 0\nlimit 1\nfilter nearest\npictures bc7 astc4x4 bc7",
        "", "layer 0", "layer 16385", "layer 1", "layer -1", "layer 4 5", "layre 1",
        "pool 4294967295", "pool -5", "pool", "limit", "filter linear", "filter \"linear\"",
        "delivered -5\ndelivered \"x\" 9223372036854775807", "delivered 4294967296",
        "delivered", "delivered \"x\"", "pictures", "pictures rgba8", "pictures astc8x8",
        "pictures bc7 astc8x8 rgba8 astc4x4","pictures \"bc7\"", "pictures wrong", "unrecognized",
        "pool 4\nlayer 0\nfilter x", "delivered \"one\" -1\ndelivered \"two\" 400"
    ] {collect(s,true)}
}

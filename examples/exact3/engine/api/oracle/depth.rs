use super::*;

// A scratch hint one byte short used to turn valid input into invalid JSON.
pub fn check() {
    let mut comparisons=0;
    for depth in [65_536,65_535,600_000] {
        for (open,close) in [("[","]"),(r#"{"a":"#,"}")] {
            let value=format!("{}0{}",open.repeat(depth),close.repeat(depth));
            let bx=format!(r#"{{"x":1,"y":2,"width":3,"height":4,"u":{value}}}"#);
            let im=format!(r#"{{"u":{value},"session":1,"revision":2,"node":3,"generation":4,"source":"x","width":1,"height":2}}"#);
            let li=format!(r#"{{"lists":[[13]],"u":{value},"wants_frame":true}}"#);
            for hint in [65_536,0,depth+1] {
                let mut stack=vec![0;hint];
                let mut words=[0;4];
                let v=from_slice::<DrawBox>(bx.as_bytes()).unwrap();
                assert!(k::ea_box_read(bx.as_bytes(),&mut words,&mut stack).unwrap(),"box {open} depth={depth} hint={hint}");
                assert_eq!(words,[v.x,v.y,v.width,v.height].map(f32::to_bits));
                let mut bytes=[0;1];
                let mut row=[0;6];
                let image=from_slice::<ImageSize>(im.as_bytes()).unwrap();
                assert_eq!(k::ea_decode_image(im.as_bytes(),&mut row,&mut bytes,&mut stack).unwrap(),1,"image {open} depth={depth} hint={hint}");
                assert_eq!(bytes,image.source.as_bytes());
                assert_eq!(row,[image.session,image.revision,image.node.into(),image.generation.into(),1<<32,
                    image.width.to_bits() as u64 | (image.height.to_bits() as u64)<<32]);
                let list=from_slice::<DrawList>(li.as_bytes()).unwrap();
                let mut ends=[0;1];
                let r=k::ea_list_read(li.as_bytes(),&mut ends,&mut bytes,&mut stack).unwrap();
                assert_eq!(r,2*list.lists.len() as i64+i64::from(list.wants_frame),"list {open} depth={depth} hint={hint}");
                assert_eq!(&bytes[..ends[0] as usize],&list.lists[0]);
                comparisons+=3;
            }
        }
    }
    println!("nested {comparisons}");
}

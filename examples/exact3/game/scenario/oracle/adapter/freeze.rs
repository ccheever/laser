
fn frozen(tag:u32,stamp:u64,id:Identity,mut primary:Vec<u8>,encode:impl Fn()->Vec<u8>,
          source:Option<&exact_game_core::Content>)->Start{
    let mut meta=[0;6];
    let mut parts=Vec::new();
    let mut ends=Vec::new();
    let mut store=Vec::new();
    loop{
        let op=scenario_k::sc_freeze(&mut meta,tag,stamp,id.logic,id.content,parts.len().try_into().unwrap(),true).unwrap();
        match op{
            0=>break,
            1|2=>primary=encode(),
            3=>source.unwrap().each(|_,bytes|parts.push(bytes.to_vec())),
            4|5=>{
                let src=if op==4{&primary}else{&parts[meta[4] as usize]};
                let n=ends.len().try_into().unwrap();
                ends.push(0);
                let size=scenario_k::sc_blob(n,src,&mut ends,&mut store).unwrap();
                assert_ne!(size,u32::MAX);
                if size as usize>store.len(){
                    store.resize(size as usize,0);
                    assert_eq!(scenario_k::sc_blob(n,src,&mut ends,&mut store).unwrap(),size);
                }
            }
            _=>unreachable!()
        }
    }
    let identity=Identity{logic:meta[2],content:meta[3]};
    let bytes=store[..ends[0] as usize].to_vec();
    let origin=match meta[0]{
        0=>Origin::New{arguments:bytes,seed:meta[1],identity},
        1=>Origin::Save(bytes),
        2=>Origin::Capsule{bytes,tick:meta[1],identity},
        3=>Origin::SaveWith{bytes,content:ends.windows(2).map(|w|store[w[0] as usize..w[1] as usize].to_vec()).collect()},
        _=>unreachable!()
    };
    Start::from_origin(origin)
}
fn frozen_view(id:u32,width:f32,height:f32,scale:f32,safe:&[u32],anchors:Vec<Anchor>)->ViewStart{
    let mut v=[0;8];
    assert!(scenario_k::sc_view_data(&mut v,id,width.to_bits(),height.to_bits(),scale.to_bits(),safe).unwrap());
    ViewStart{id:v[0],size:[v[1],v[2]].map(f32::from_bits),scale:f32::from_bits(v[3]),
        safe_area:[v[4],v[5],v[6],v[7]].map(f32::from_bits),anchors}
}

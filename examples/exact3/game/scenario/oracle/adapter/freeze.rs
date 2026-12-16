
fn frozen(tag:u32,stamp:u64,id:Identity,mut primary:Vec<u8>,encode:impl Fn()->Vec<u8>,
          source:Option<&exact_game_core::Content>)->Start{
    let mut meta=[0;6];
    let mut rows=Vec::<scenario_k::ScSource>::new();
    let mut store=Vec::new();
    let mut append=|request,cursor,src:&[u8]|{
        let at=rows.len().try_into().unwrap();
        rows.push(Default::default());
        assert!(scenario_k::sc_stage_source(&mut rows,at,request,cursor,src.len() as u64).unwrap());
        let row=rows.last().unwrap();
        store.resize(usize::try_from(row.end).unwrap(),0);
        let out=&mut store[row.begin as usize..];
        for (part,dst) in src.chunks(65536).zip(out.chunks_mut(65536)){
            assert_eq!(scenario_k::sc_blob(0,part,&mut [0],dst).unwrap() as usize,part.len());
        }
    };
    let next=|st:&mut [u64],n|scenario_k::sc_freeze(st,tag,stamp,id.logic,id.content,n,true).unwrap();
    let mut sources=0;
    loop{
        let request=next(&mut meta,sources);
        match request{
            0=>break,
            1|2=>primary=encode(),
            3=>{
                let copy=next(&mut meta,0);
                append(copy,meta[4],&primary);
                source.unwrap().each(|_,bytes|{
                    sources+=1;
                    let copy=next(&mut meta,sources);
                    append(copy,meta[4],bytes);
                });
            }
            4=>append(request,meta[4],&primary),
            _=>unreachable!()
        }
    }
    let identity=Identity{logic:meta[2],content:meta[3]};
    let bytes=store[..rows[0].end as usize].to_vec();
    let origin=match meta[0]{
        0=>Origin::New{arguments:bytes,seed:meta[1],identity},
        1=>Origin::Save(bytes),
        2=>Origin::Capsule{bytes,tick:meta[1],identity},
        3=>Origin::SaveWith{bytes,content:rows[1..].iter().map(|w|store[w.begin as usize..w.end as usize].to_vec()).collect()},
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

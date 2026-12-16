fn draw_wires() {
    let missing=serde_json::from_str::<exact_engine_api::DrawBox>(r#"{"x":0}"#).err().unwrap();
    assert!(missing.to_string().starts_with("missing field `y`"));
    use exact_engine_api::{DrawFailure,DrawList,DrawBox};
    for (tag,v) in [
        DrawFailure::UnknownSurface("bad key".into()),DrawFailure::Drawer("🍎\n\t".into()),
        DrawFailure::Unavailable("".into()),DrawFailure::Full
    ].into_iter().enumerate() {
        let msg=match &v {
            DrawFailure::UnknownSurface(t)|DrawFailure::Drawer(t)|DrawFailure::Unavailable(t)=>t.as_bytes(),
            DrawFailure::Full=>&[][..]
        };
        let wire=serde_json::to_vec(&v).unwrap();
        assert_eq!(serde_json::from_slice::<DrawFailure>(&wire).unwrap(),v);
        println!("draw_wire 3 {tag} {} 0 0 x{}{}",msg.len(),hex(msg),hex(&wire));
    }
    for [x,y,width,height] in [[-0.0,1.,1.25,2.5],[f32::MAX,f32::MIN_POSITIVE,-2.,9.0]] {
        let v=DrawBox{x,y,width,height};
        let wire=serde_json::to_vec(&v).unwrap();
        assert_eq!(serde_json::from_slice::<DrawBox>(&wire).unwrap(),v);
        println!("draw_wire 1 {} {} {} {} x{}",x.to_bits(),y.to_bits(),width.to_bits(),height.to_bits(),hex(&wire));
    }
    for wants_frame in [false,true] {
        for lists in [vec![],vec![vec![]],vec![vec![1,2,255],vec![],vec![0,127,65]]] {
            let v=DrawList{lists,wants_frame};
            let wire=serde_json::to_vec(&v).unwrap();
            assert_eq!(serde_json::from_slice::<DrawList>(&wire).unwrap(),v);
            let data:Vec<u8>=v.lists.iter().flatten().copied().collect();
            let lengths:Vec<u8>=v.lists.iter().map(|l|u8::try_from(l.len()).unwrap()).collect();
            println!("draw_wire 2 {} {} {} 0 x{}{}{}",wants_frame as u8,v.lists.len(),data.len(),hex(&lengths),hex(&data),hex(&wire));
        }
    }
}

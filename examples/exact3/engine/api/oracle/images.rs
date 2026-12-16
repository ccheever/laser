fn image_reads() {
    let missing=serde_json::from_str::<exact_image_api::ImageSize>(r#"{"session":1}"#).err().unwrap();
    assert!(missing.to_string().starts_with("missing field `revision`"));
    let cases=[
        r#"{"width":1.25,"height":-0.0,"node":4,"generation":7,"session":5,"revision":2,"source":"\uD83C\uDF4E","extra":{"unknown":[{},4]}}"#,
        r#"[18446744073709551615,0,4294967295,0,"a\tb",0.0,-1.25]"#,
        r#"{"width":1,"height":2,"node":4,"generation":7,"session":5,"revision":2,"\u0073ource":"A"}"#,
        r#"{"width":1,"width":2,"height":2,"node":4,"generation":7,"session":5,"revision":2,"source":"A"}"#,
        r#"[0,0,0,0,"",0]"#,r#"[0,0,0,0,"",0,0,1]"#,r#"[0,0,0,0,"",null,0]"#,
        r#"[0,0,4294967296,0,"",0,0]"#,r#"[0,-1,0,0,"",0,0]"#,r#"[0,0,0,0,6,0,0]"#,
        r#"[0,0,0,0,"\ud800",0,0]"#,r#"{"width":1}"#,"", "null","{",r#"["1",2,3,4,"",1,2]"#,
    ];
    for s in cases {
        let answer=serde_json::from_str::<exact_image_api::ImageSize>(s);
        if let Ok(image)=&answer {
            let encoded=serde_json::to_vec(image).unwrap();
            assert_eq!(&serde_json::from_slice::<exact_image_api::ImageSize>(&encoded).unwrap(),image);
        }
        let payload=hex(s.as_bytes());
        match answer {
            Ok(i)=>println!("image_read {} 1 {} {} {} {} {} {} x{payload}{}",s.len(),i.session,i.revision,i.node,i.generation,i.width.to_bits(),i.height.to_bits(),hex(i.source.as_bytes())),
            Err(_)=>println!("image_read {} 0 0 0 0 0 0 0 x{payload}",s.len())
        }
    }
}

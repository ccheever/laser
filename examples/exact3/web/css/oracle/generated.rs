mod native {
    include!("webcss.rs");
}
mod file_map;
fn main() {
    let mut seed=0xd7e08acdu32;
    let mut next=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed>>8};
    let parts=["\r\"a\"\r","\r\"\\ud83d\\ude00\\\\\\r\" ","",r#""""#,r#""a""#,"null","\"\\n\"","\n\"a\"  ","\0","\"</script>\"",
        r#""\ud812\udf02""#,r#""\udfff""#,r#""\\""#,r#""\b\f""#,r#""\u2028""#,r#""-->""#,
        "λ","'hello'","\"\\u0000\"","\"x\\\"\"","\"\\u\"","[]","\" \"","\"\t\"","\"\\\\\\u003c\""];
    let markers=["\x1d","","\x1dH0\x1d","\x1dH+1\x1d","\x1dP02\x1d","\x1dQ0\x1d","\x1dJ1\x1d",
        "\x1dS\x1d","\x1dJ\x1d","hello","🦀","λ","'","<","\n","\x1dH4294967296\x1d","\x1dJ-0\x1d",
        "\x1dP+","Q01\x1d","\x1dH0001\x1d","H0","J0","\""];
    let mut sheet=Sheet::default();
    sheet.enabled=true;
    let mut s=[0u32;23];
    let mut data=[0u8;256];
    let mut dst=[0u8;2048];
    assert_eq!(native::web_css_init(0,b"",&mut s),Ok(0));
    for css in ["color:red;","color:blue;","content:'</style>λ';"] {
        for _ in 0..12 {
            let want=sheet.html_attr(css);
            let n=native::web_css_attr(&mut s,&mut data,b'H',css.as_bytes(),&mut [0],&mut dst).unwrap();
            assert_eq!(&dst[..n as usize],want.as_bytes());
        }
    }
    sheet.finalize();
    assert_eq!(native::web_css_finalize(&mut s,&data),Ok(3));
    let mut counts=[0u32;4];
    let mut stack=[0u32;12];
    for _ in 0..1_000_000 {
        let mut raw=String::new();
        let mut input=vec![];
        let mut ends=vec![];
        let mut text=String::new();
        for _ in 0..next()%10 {
            let part=parts[next() as usize%parts.len()];
            input.push(part.to_owned());
            raw.push_str(part);
            ends.push(raw.len() as u32);
            text.push_str(markers[next() as usize%markers.len()]);
        }
        let want=fold_js_style_parts(input);
        let n=native::web_css_fold(raw.as_bytes(),&ends,&mut stack,&mut dst).unwrap();
        assert_eq!(n,want.len() as i64,"parts {raw:?} {ends:?}");
        let mut start=0;
        for (j,value) in want.iter().enumerate(){
            let end=stack[j] as usize;
            assert_eq!(&dst[start..end],value.as_bytes(),"parts {raw:?} {ends:?}");
            start=end;
        }
        counts[0]+=1;
        let mask=next();
        let allowed=(0..3).filter(|&i| mask&(1<<i)!=0).collect();
        let mut used=BTreeSet::new();
        let resolved=sheet.resolve(&text,&allowed,&mut used);
        let mut flags=[mask&1,(mask>>1)&1,(mask>>2)&1];
        let n=native::web_css_resolve(&s,&data,text.as_bytes(),&mut flags,&mut dst).unwrap();
        assert!(n>=0,"{text:?}");
        assert_eq!(&dst[..n as usize],resolved.as_bytes(),"{text:?} {mask}");
        for (i,&flag) in flags.iter().enumerate() {assert_eq!(flag&2!=0,used.contains(&i),"{text:?}")}
        counts[1]+=1;
        let mut used=BTreeSet::new();
        let expected=sheet.install(sheet.resolve(&text,&sheet.doc_allowed(&text),&mut used),&used);
        let n=native::web_css_sheet_emit(&s,&data,text.as_bytes(),&[0;4],&mut [0;4],&mut flags,&mut dst).unwrap();
        assert!(n>=0,"{text:?}");
        assert_eq!(&dst[..n as usize],expected.as_bytes(),"{text:?}");
        counts[2]+=1;
        // Compare the entire publication and both metadata maps, including
        // a binary file with a marker and paths not in this publication.
        let mut bytes=text.into_bytes();
        if mask%7==0 {bytes.extend([0xff,29,mask as u8]);}
        let mut files=BTreeMap::from([("λ".into(),bytes),("a".into(),vec![29,255])]);
        let flat=file_map::flat(&files);
        let end=files["λ"].len();
        let mut activation=BTreeMap::from([("λ".into(),0..end)]);
        let mut docs=BTreeMap::new();
        let mut g=vec![0,0,0,0,2,4,1,0,0,end as u32];
        let mut names="λ";
        if mask&1!=0 {
            docs.insert("λ".to_string(),regions::Document{activation:0..end,shape_bytes:0,
                view:0..end,edits:vec![]});
            names="λλ";
            g.extend([4,6,2,0,0,end as u32,0,end as u32]);
        }
        sheet.finalize_files(&mut files,&mut docs,&mut activation);
        let mut updated=[0;18];
        let n=native::web_css_publish(&s,&data,&flat,names.as_bytes(),&g,&mut updated,&mut flags,&mut dst).unwrap();
        assert!(n>=0,"{flat:?} {g:?} {n}");
        assert_eq!(&dst[..n as usize],file_map::flat(&files),"{flat:?} {g:?}");
        let range=&activation["λ"];
        assert_eq!(&updated[8..10],&[range.start as u32,range.end as u32],"{flat:?} {g:?}");
        if let Some(doc)=docs.get("λ") {
            assert_eq!(&updated[14..],&[doc.activation.start as u32,doc.activation.end as u32,
                doc.view.start as u32, doc.view.end as u32],"{flat:?} {g:?}");
        }
        counts[3]+=1;
    }
    println!("{counts:?}");
}

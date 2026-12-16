// The wrapper injects a marker into an actual K result at the ABI. An
// adapter that calls K but returns the captured Rust answer loses it.
fn main(){
    let mut args=std::env::args().skip(1);
    let skip=args.next().map(|v|v.parse::<u32>().unwrap());
    for &(op,f,id,s,x,m,status,expected) in CASES {
        let result=if skip==Some(op){Ok(String::new())}else{emit(op,f,id,s,x,m)};
        let bytes=match &result {Ok(v)|Err(v)=>v};
        let want=if marked(op){format!("{expected}!")}else{expected.to_owned()};
        assert!(result.is_err()==status && *bytes==want,"writer result lost {op}");
    }
    assert_eq!(if skip==Some(NAME){-1}else{field("devicePixelRatio")},if marked(NAME){1}else{0},"name result lost");
    if MARK.is_none(){
        for &(op,f,id,s,x,m,status,expected) in WIDE {
            let got=segmented(op,f,id,s,x,m,&[],7);
            assert_eq!(got.is_err(),status,"status op {op}");
            assert_eq!(got.unwrap_or_else(|e|e),expected,"parts op {op}");
        }
        let text="\0\x01\x02λ😀--></script>\u{2028}".repeat(72000);
        for op in [9,10,11,12,13,14]{
            let meta=[0,4,1,0,text.len() as u32,1];
            let (s,x)=if op==13{("v[0]",text.as_str())}else{(text.as_str(),"")};
            assert_eq!(emit(op,1087,4,s,x,&meta),flat(op,1087,4,s,x,&meta),"large op {op}");
        }
        let max=u32::MAX as usize;
        assert_eq!(grow(max/2),Some(max-1));
        assert_eq!(grow(max/2+1),Some(max));
        assert_eq!(grow(max-1),Some(max));
        assert_eq!(grow(max),None);
        assert_eq!(field(&text),-1);
        println!("{} {}",CASES.len()+1,WIDE.len());
    }
}

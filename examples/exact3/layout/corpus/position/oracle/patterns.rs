pub(super) fn lc_patterns(){
    for mode in [WhiteSpace::Normal,WhiteSpace::Nowrap,WhiteSpace::Pre,WhiteSpace::PreWrap,WhiteSpace::PreLine,WhiteSpace::BreakSpaces] {
        for s in ["","X","PP","W D","E","X^XX^","P^E~|ב","D\u{200f}EPW","Wé☂\n\0","^^W~E","||~\tP","XXX XX |PXXX"]{
            let mut v=vec![];
            crate::ordered(&drawn(s,mode),0,&mut v);
            println!("{}",serde_json::json!(["pattern",s,mode as i32,v]));
        }
    }
}

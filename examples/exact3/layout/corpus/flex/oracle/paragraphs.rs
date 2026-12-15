pub(super) fn paragraphs(){
    std::panic::set_hook(Box::new(|_|{}));
    for code in ["", " ", "abc~[d]ef", "[@]!", "a(é% ב)!", "{X~\n}  @a!", "[{(a]b}c)", "[]a!!b", "a[b]cd~[e]fg", "⛄\0a", "}", "[", "[[["] {
        for mode in 0..=6 {
            let rtl=mode%2==1;
            let width=[0,1,9,31,257,65535,12][mode];
            let mut tape=vec![];
            let result=std::panic::catch_unwind(|| document(code,width,mode,rtl));
            let status=match result {
                Ok(n)=>{crate::ordered(&n,0,&mut tape);tape.len() as i64}
                Err(p)=>{
                    let text=p.downcast_ref::<String>().map(String::as_str)
                        .or_else(||p.downcast_ref::<&str>().copied()).unwrap();
                    if text.contains("Option::unwrap()"){-2}
                    else if text.contains("assertion"){-3}
                    else {assert!(text.contains("index out of bounds"));-4}
                }
            };
            println!("{}",serde_json::json!(["para",code,width,mode,rtl,status,tape]));
        }
    }
}

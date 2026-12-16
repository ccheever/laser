fn main() {
    let row = format!("//{}a\n", "🧭".repeat(16383));
    assert_eq!(row.len(),65536);
    let mut text = String::with_capacity((1usize<<32)+1);
    for _ in 0..65536 {text.push_str(&row);}
    text.push('x');
    let mut reference=vec![];
    let mut mixed=vec![];
    let a=lex::lex(&text,&mut reference,Seeds::default());
    assert!(reference.is_empty());
    println!("Rust {} bytes {} tokens {:?}",text.len(),a.len(),a);
    let b=lex_limits::adapted::lex(&text,&mut mixed,Seeds::default());
    println!("Adapter {} bytes {} tokens {:?}",text.len(),b.len(),b);
    assert!(mixed.is_empty());
    assert_eq!(a.len(),3);
    assert_eq!(a[0].span, (1usize<<32, (1usize<<32)+1));
    assert_eq!(b.len(),3);
    for (x,y) in a.into_iter().zip(b) {
        assert_eq!((x.tok,x.at,x.span),(y.tok,y.at,y.span));
    }
}

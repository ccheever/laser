fn run(skip:Option<u32>) {
    let mut total=0;
    for &(op,f,id,s,x,m,status,expected) in CASES {
        let result=if skip==Some(op){Ok(String::new())}else{emit(op,f,id,s,x,m)};
        let bytes=match &result {Ok(v)|Err(v)=>v};
        assert!(result.is_err()==status && bytes==expected,"skipped={skip:?} op={op}");
        total+=1;
    }
    assert_eq!(total,22);
}
fn main(){
    let skip=std::env::args().nth(1).map(|s|s.parse().unwrap());
    run(skip);
}

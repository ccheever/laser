use serde_json::json;
fn edge(a:&[u8],b:&[u8],wa:usize,wb:usize,fixed:bool){
    let edge=|v:&[u8],w:usize| if w>v.len() {json!([])} else {json!([&v[..w],&v[w..]])};
    let borders=json!([edge(a,wa),edge(b,wb)]);
    let expected=!(/* @first */);
    assert_eq!(k::at_admission_inset(a,b,wa as u32,wb as u32).unwrap(),expected,"{borders}");
    if fixed {println!("{}",json!(["edge",a,b,wa,wb,expected]));}
}
fn schema(count:u32,a:&str,b:&str,fixed:bool){
    let mut answers=vec![a,b,"other"];
    answers.truncate(count as usize);
    let tree=json!({"fixtureAccepted":answers});
    let expected=!(/* @second */);
    assert_eq!(k::at_admission_colour_revisions(count,a.as_bytes(),b.as_bytes()).unwrap(),expected,"{tree}");
    if fixed {println!("{}",json!(["schema",count,a,b,expected]));}
}
fn main(){
    let rgba=[0,255,130,255,0,23,0,0];
    for n in 0..=8 {
        for w in [3,4,5] {
            edge(&rgba[..n],&rgba[..n],w,w,true);
            edge(&rgba,&rgba[..n],4,w,true);
            edge(&rgba[..n],&rgba,w,4,true);
        }
    }
    for i in 0..8 {
        let mut changed=rgba;
        changed[i]^=255;
        edge(&rgba,&changed,4,4,true);
    }
    for n in 0..=3 {
        schema(n,"accepted","refused",true);
    }
    for wrong in ["","\0","accepted!","refused!","reFused","Accepted","拒否"]{
        schema(2,wrong,"refused",true);
        schema(2,"accepted",wrong,true);
    }
    let mut seed=1813u64;
    let mut compared=0;
    for _ in 0..limit(){
        let x=next(&mut seed);
        let a=x.to_le_bytes();
        let mut b=a;
        if x&4==0 {b[(x>>9) as usize%8]^=1}
        let w=if x&1==0{4}else{(x as usize>>12)%9};
        edge(&a,&b,w,4,false);
        let mut first=String::from("accepted");
        let mut second=String::from("refused");
        let s=if x&2==0 {&mut first} else {&mut second};
        let i=(x>>18) as usize%s.len();
        match (x>>11)%5 {
            0=>s.truncate(i),
            1=>s.push('λ'),
            2=>s.replace_range(i..i+1,&char::from((x>>24) as u8).to_string()),
            _=>{}
        }
        schema(((x>>5)%4) as u32,&first,&second,false);
        compared+=1;
    }
    for byte in 0..=255 {
        for i in 0..15 {
            let mut a=*b"acceptedrefused";
            a[i]=byte;
            let expected=a==*b"acceptedrefused";
            assert_eq!(k::at_admission_colour_revisions(2,&a[..8],&a[8..]).unwrap(),expected,"{a:?}");
        }
    }
    println!("compared {compared}");
}

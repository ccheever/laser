fn projection_length(l:&Length)->(u32,u64,String){
    match l{
        Length::Px(n)=>(2,n.to_bits(),String::new()),Length::Rem(n)=>(3,n.to_bits(),String::new()),
        Length::Em(n)=>(4,n.to_bits(),String::new()),Length::Named(s)=>(5,0,s.to_owned()),
        Length::Base(r)=>(6,0,r.css())
    }
}
fn projection(v:&Value,render:bool)->(u32,u32,u64,String){
    match v{
        Value::Inherited(k)=>(0,*k as u32,0,String::new()),
        Value::Color(f)=>(1,0,0,if render{f.css()}else{String::new()}),
        Value::Length(l)=>{let (kind,bits,s)=if render{projection_length(l)}else{(0,0,String::new())};(2,kind,bits,s)}
        Value::Number(n)=>(3,0,n.to_bits(),String::new()),
        Value::Shadow(s)=>(4,s.text as u32,0,if render{s.css()}else{String::new()}),
        Value::Duration(n)=>(5,0,n.to_bits(),String::new()),
        Value::Easing(s)=>(6,0,0,if render{s.clone()}else{String::new()}),
        Value::Type(t)=>(7,0,0,if render{t.css()}else{String::new()}),
        Value::Family(s)=>(8,0,0,if render{s.clone()}else{String::new()})
    }
}

// A lossless preorder view of Item. end is absolute, measured from the
// start of the slice. The two separator markers never occur in parsed items.
fn qnode(b:&mut Vec<u8>,tag:u32,n:u64,name:&str,text:&str)->usize{
    let start=b.len();
    b.extend(tag.to_le_bytes());b.extend(0u32.to_le_bytes());b.extend(n.to_le_bytes());
    b.extend((name.len() as u32).to_le_bytes());b.extend((text.len() as u32).to_le_bytes());
    b.extend(name.as_bytes());b.extend(text.as_bytes());
    let end=b.len() as u32;
    b[start+4..start+8].copy_from_slice(&end.to_le_bytes());start
}
fn qitems(b:&mut Vec<u8>,items:&[Item]){
    for item in items{
        match item{
            Item::Ident(s)=>qnode(b,0,0,s,""),
            Item::Hash(s)=>qnode(b,1,0,s,""),
            Item::Number(v)=>qnode(b,2,v.to_bits(),"",""),
            Item::Percent(v)=>qnode(b,3,v.to_bits(),"",""),
            Item::Dim(v,s)=>qnode(b,4,v.to_bits(),s,""),
            Item::Str(s)=>qnode(b,5,0,s,""),
            Item::Func(name,args,text)=>{
                let start=qnode(b,6,0,name,text);
                for (i,arg) in args.iter().enumerate(){
                    if i>0{qnode(b,9,0,"","");}
                    qitems(b,arg);
                }
                qnode(b,10,0,"","");
                let end=b.len() as u32;
                b[start+4..start+8].copy_from_slice(&end.to_le_bytes());
                start
            }
            Item::Slash=>qnode(b,7,0,"",""),
            Item::Op(c)=>qnode(b,8,*c as u64,"",""),
        };
    }
}
fn qlength(l:&Length)->(u32,Vec<u8>){
    match l{
        Length::Px(n)=>(2,n.to_le_bytes().to_vec()),Length::Rem(n)=>(3,n.to_le_bytes().to_vec()),
        Length::Em(n)=>(4,n.to_le_bytes().to_vec()),Length::Named(n)=>(5,n.as_bytes().to_vec()),
        Length::Base(r)=>(6,crate::residual::forma_packet(r))
    }
}
fn qanswer(n:&crate::fold::Named)->(u32,Vec<u8>){
    use crate::fold::Named as N;
    match n{
        N::Unknown=>(0,vec![]),N::Number(v)=>(1,v.to_le_bytes().to_vec()),N::Length(l)=>qlength(l),
        N::Family(_)|N::Type(_)=>(7,vec![]),N::Duration(_)|N::Easing(_)=>(8,vec![]),
        N::Shadow(_)=>(9,vec![]),N::Color(_)|N::Role(_)=>(10,vec![])
    }
}
fn qreply(x:&mut Vec<u8>,(tag,data):(u32,Vec<u8>)){
    x.extend(tag.to_le_bytes());x.extend((data.len() as u32).to_le_bytes());x.extend(data)
}

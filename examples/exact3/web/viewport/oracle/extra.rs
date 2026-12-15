fn hex(s:&str)->String {s.bytes().map(|x|format!("{x:02x}")).collect()}
fn record(op:u32,f:u32,id:u32,s:&str,x:&str,result:Result<String,String>){
    println!("{op}\t{f}\t{id}\t{}\t{}\t{}\t{}",hex(s),hex(x),result.is_err() as u8,hex(&result.unwrap_or_else(|s|s)));
}
fn main(){
    topology::vectors();
    let mut source=DOM_HOOKS.iter().map(|r|r.0).collect::<String>();
    source.push_str("cursor=cursor.nextElementSibling;cursor=cursor.nextElementSibling;");
    for extra in ["/*viewport.remove*/","/*viewport.copy*/","/*viewport.style*/","/*viewport.flatten*/"] {
        record(3,15,0,&source,extra,dom(source.clone(),extra));
    }
    for (op,v) in [(6,TOP),(7,STABLE_CURSOR)]{record(op,0,0,"","",Ok(v.to_owned()));}
    for flags in 0..8{
        for (id,source) in [(0,"...[]"),(4294967295,"...[row,other]"),(3,"..")]{
            let result=compute(source,flags&1!=0,flags&2!=0,id);
            record(1,flags,id,source,"",result.clone());
            if let Ok(body)=result{
                let inputs="[slot(0)]";
                let compute=if flags&4==0{body.as_str()}else{"flat"};
                let text=if flags&4==0{inline(id,inputs,compute)}else{flat(id,inputs,compute)};
                record(2,flags,id,compute,inputs,Ok(text));
            }
        }
    }
    for i in 0..8 {
        let mut sheet=Sheet::default();
        sheet.hide(u32::MAX,[i&1!=0,i&2!=0,i&4!=0]);
        record(20,i,u32::MAX,"","",Ok(sheet.css));
    }
    for a in ["", "<", "\\3c ","x<y","λ"]{
        for b in ["","<","\\3c ","y"]{
            let mut sheet=Sheet::default();
            sheet.style_rules(10,[a.into(),b.into(),b.into()]);
            record(21,b.len() as u32,10,a,&format!("{b}{b}"),Ok(sheet.css));
        }
    }
}

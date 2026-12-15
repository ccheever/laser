use std::cell::RefCell;
struct Trace<'a>{
    op:usize,
    src:&'a str,
    replies:RefCell<Vec<u8>>
}
impl Trace<'_>{
    fn called(&self,tag:usize,key:&str,answer:(u32,Vec<u8>)){
        let mut want=vec![];u(&mut want,tag);want.extend(key.as_bytes());
        row_bytes(self.op,self.src,&self.replies.borrow(),want);
        face_reply(&mut self.replies.borrow_mut(),answer);
    }
    fn finish(&self,r:Result<Vec<u8>,FoldError>){
        let mut want=vec![];
        match r{
            Ok(bytes)=>{u(&mut want,0);want.extend(bytes)}
            Err(e)=>{u(&mut want,match e.id{"forma-kind"=>1,"forma-unknown-token"=>2,_=>panic!()});want.extend(e.message.as_bytes())}
        }
        row_bytes(self.op,self.src,&self.replies.borrow(),want)
    }
}
struct Lookup<'a>(&'a Trace<'a>);
impl fold::Names for Lookup<'_>{
    fn named(&mut self,w:&str)->Result<fold::Named,FoldError>{
        use fold::Named as N;
        let val=match w {
            "baseface"=>N::Type(Type{style:None,weight:None,size:Length::Base(Residual::base("space.md")),leading:None,family:None}),
            "title"=>N::Type(Type{style:Some("italic".into()),weight:Some(900),size:Length::Rem(2.),leading:Some("normal".into()),family:Some("Georgia".into())}),
            "family.text"=>N::Family("System, serif".into()),"factor"=>N::Number(1.4),"neg"=>N::Number(-1.),
            "small"=>N::Length(Length::Px(10.)), "rel"=>N::Length(Length::Em(0.8)),"root"=>N::Length(Length::Rem(1.2)),
            "head"=>N::Length(Length::Named("-exact-title".into())),"line"=>N::Length(Length::Named("-exact-hairline".into())),
            "free"=>N::Length(Length::Base(Residual::base("x"))), "wait"=>N::Duration(3.),
            _=>N::Unknown
        };
        self.0.called(3,w,face_answer(&val));Ok(val)
    }
}
fn faces(){
    let cases=include!("../inputs/face_cases.rs");
    for s in cases{
        for op in 30..=32{
            let trace=Trace{op,src:&s,replies:Default::default()};
            let vocab=|word:&str|{
                let found=word.starts_with("-exact-");
                trace.called(4,word,(found as u32,vec![]));found
            };
            let mut lookup=Lookup(&trace);
            match op{
                30=>{
                    let ans=typeface::fold(&s,&mut lookup,&vocab);
                    if let Ok(t)=&ans{
                        let mut names=vec![];
                        for key in t.longhands(){string(&mut names,key)}
                        for (op,result) in [(33,t.css().into_bytes()),(34,names)]{
                            let packet=face_type(t);let mut raw=vec![];u(&mut raw,op);
                            u(&mut raw,packet.len());raw.extend(packet);u(&mut raw,0);u(&mut raw,result.len());raw.extend(result);
                            for b in raw{print!("{b:02x}")}println!()
                        }
                    }
                    trace.finish(ans.as_ref().map(face_type).map_err(Clone::clone))
                }
                31=>trace.finish(typeface::family(&s,&mut lookup).map(String::into_bytes)),
                _=>{
                    let k=typeface::inferred(&s,&vocab);
                    let mut out=vec![];u(&mut out,k.map_or(9,|v|v as usize));row_bytes(op,&s,&trace.replies.borrow(),out)
                }
            }
        }
    }
}

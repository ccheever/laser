struct Reply(usize,usize);
impl fold::Names for Reply {
    fn named(&mut self,_:&str)->Result<fold::Named,FoldError>{
        self.1+=1;
        Ok(match self.0{
            1=>fold::Named::Unknown,2=>fold::Named::Duration(-0.0),
            3=>fold::Named::Easing("my-easing".into()),_=>fold::Named::Number(3.0),
        })
    }
}
fn motions(){
    for s in ["", "1s","1px","-1ms","0ms","-0s","1.2MS","1e-300s","1e308s","2.3s","123.2s","0","-0","1","-1px","ease","EASE","Ease-In","ease-out","ease-in-out","linear","Step-End","step-start","foo","--v","a.b","1s 2s","#fff","steps(2)","steps(0)","steps(1,jump-none)","steps(2, end)","steps(2, bad)","linear(0,1)","linear(0 0%,1 100%)","linear()", "cubic-bezier(0,0,1,1)","cubic-bezier(-1,0,1,1)","CUBIC-BEZIER(1,2,3,4)","-exact-spring(200 20 1)","-exact-spring(200,20,1)","-exact-spring(0,0,0)","calc(1ms)","other()"] {
        let list=if s.is_empty(){vec![]}else{css::parse(s).unwrap()};
        let (t,n,w,raw)=match list.as_slice(){
            [Item::Dim(n,u)]=>(4,*n,u.as_str(),""),
            [Item::Number(n)]=>(2,*n,"",""),
            [Item::Ident(w)]=>(0,0.,w.as_str(),""),
            [Item::Func(f,_,raw)]=>(6,0.,f.as_str(),raw.as_str()),
            [_]=>(1,0.,"",""),_=>(9,0.,"","")
        };
        for mode in 0..4{
            for a in 1..=if mode>=2 && t==0 {4}else{1}{
                let mut answer=Reply(a,0);
                let mut out=vec![];
                if mode==0 {
                    if let Some(word)=motion::keyword(w){u(&mut out,0);out.extend(word.as_bytes())}else{u(&mut out,1)}
                }else if mode==1{
                    u(&mut out,motion::inferred(&list).map_or(9,|k|k as usize));
                }else{
                    match if mode==2{motion::duration(&list,&mut answer).map(|n|n.to_le_bytes().to_vec())}
                          else{motion::easing(&list,&mut answer).map(String::into_bytes)}{
                        Ok(value)=>{u(&mut out,0);out.extend(value)}
                        Err(e)=>{u(&mut out,match e.id{"forma-kind"=>1,"forma-unknown-token"=>2,_=>panic!()});out.extend(e.message.as_bytes())}
                    }
                }
                let mut data=vec![];
                u(&mut data,t);data.extend(n.to_le_bytes());u(&mut data,a);u(&mut data,answer.1);data.extend(raw.as_bytes());
                row_bytes(mode+4,w,&data,out);
            }
        }
    }
}

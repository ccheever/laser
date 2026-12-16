// Own the strings and pair list addressed by the K result for the entire
// transaction. Materialize a Rust view only for a typed consumer or Debug.
#[derive(Clone)]
pub(crate) struct ContractOp {
    ids:[u32;10],
    text:Vec<String>,
    param:Option<crate::forma_param_lines::ParamLine>,
}
impl ContractOp {
    fn read(r:&mut crate::fe_packet::Reader<'_>,kind:u8)->Result<Self,Value>{
        let mut text=vec![String::new()];
        let mut param=None;
        let mut id=|s:Option<String>|s.map_or(u32::MAX,|v|{text.push(v);(text.len()-1) as u32});
        let mut args=[u32::MAX;7];
        match kind {
            1|2|5=>{
                let n=match kind {1=>4,2=>3,_=>2};
                for a in &mut args[..n] {*a=id(Some(r.string()));}
            }
            3=>{
                args[0]=id(Some(r.string()));
                args[1]=id(r.opt());
                args[2]=id(Some(r.string()));
                args[3]=id(r.opt());
                if args[3]==u32::MAX {
                    args[4]=r.word();
                    args[5]=r.word();
                    args[6]=id(Some(r.string()));
                }
            }
            4=>{
                let line=crate::forma_param_lines::take_line(r);
                let mut fields=crate::fe_packet::Reader(&line.0);
                for a in &mut args[..4] {*a=id(Some(fields.string()));}
                param=Some(line);
                args[4]=0;
            }
            _=>unreachable!(),
        }
        let mut ids=[0;10];
        let (name,word)=if kind==4 {
            (text[args[1] as usize].as_bytes(),text[args[2] as usize].as_bytes())
        }else{(&[][..],&[][..])};
        if crate::fe::cli_fe_freeze(kind.into(),&args,name,word,&mut ids).unwrap()!=10 {
            return Err(serde_json::json!({"message":"invalid frozen edit"}))
        }
        Ok(Self{ids,text,param})
    }
    fn declared(&self)->(&'static str,&str){
        (["style","component"][self.ids[1] as usize],&self.text[self.ids[2] as usize])
    }
    fn style(&self)->&str{
        if self.ids[1]==0 {self.declared().1} else {""}
    }
    fn wire(&self)->WireOp {
        let a=&self.ids[4..];
        let s=|i:usize|self.text[a[i] as usize].clone();
        match self.ids[0] {
            0=>WireOp::SetState{style:s(0),state:s(1),row:s(2),value:s(3)},
            1=>WireOp::UnsetState{style:s(0),state:s(1),row:s(2)},
            2=>WireOp::SetRowAt(crate::forma_rows::AtRow{line:a[0],col:a[1],sha256:s(2),row:s(3),state:(a[4]!=u32::MAX).then(||s(4)),value:s(5)}),
            3=>WireOp::SetStyleRow{style:s(0),row:s(1),value:s(2)},
            4=>WireOp::AddParam([self.param.as_ref().unwrap()][a[4] as usize].clone()),
            5=>WireOp::RemoveParam{component:s(0),name:s(1)},
            _=>unreachable!(),
        }
    }
}
impl std::fmt::Debug for ContractOp {
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{
        std::fmt::Debug::fmt(&self.wire(),f)
    }
}

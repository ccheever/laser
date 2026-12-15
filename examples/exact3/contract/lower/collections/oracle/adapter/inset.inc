        let mut stack=vec![value];
        while let Some(leaf)=stack.pop(){
            let (kind,text)=match leaf{
                Expr::Ternary(_,yes,no,_)=>{stack.extend([no.as_ref(),yes.as_ref()]);continue},
                Expr::Str(s,_)=>(4,s.as_str()),
                Expr::Number(..)=>(3,""),
                other=>(match contract_types::infer(other,scope,&self.types.shapes){Ok(Ty::Number)=>5,Err(_)=>0,_=>6},"")
            };
            match k::cl_col_inset_value(kind,text.as_bytes()).unwrap(){
                0=>{},
                1=>return err("lower-collection-flow",message(33,false,&a.name,"","",0,0),a.span),
                2=>return err("lower-collection-flow",message(34,false,&a.name,"","",0,0),a.span),
                _=>unreachable!()
            }
        }
        Ok(())
    }

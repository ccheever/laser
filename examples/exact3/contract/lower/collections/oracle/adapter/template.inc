        let each=match children{
            [Node::Each{var,index,body,..}]=>Some((var,index,body)),
            _=>None,
        };
        let root=if let Some((_,_,body))=each{
            self.check_nested(body,false)?;
            match body.as_slice(){
                [Node::Element{tag,attrs,..}]=>Some((tag,attrs)),
                _=>None,
            }
        }else{None};
        match k::cl_col_template(each.is_some(),root.is_some(),root.is_some_and(|(tag,_)|tag=="dialog")).unwrap(){
            1=>return err("lower-collection-template",message(27,false,"","","",0,0),span),
            2=>return err("lower-collection-template",message(28,false,"","","",0,0),span),
            3=>return err("lower-collection-flow",message(29,false,"","","",0,0),span),
            0=>{},
            _=>unreachable!()
        }
        let (var,index,_)=each.unwrap();
        let (_,attrs)=root.unwrap();

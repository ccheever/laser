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
        let problem=k::cl_col_template(each.is_some(),root.is_some(),root.is_some_and(|(tag,_)|tag=="dialog")).unwrap();
        if problem!=0{
            return self.collection_report(1,problem.into(),row,0,0,attrs,span,span,tag,"")
        }
        let (var,index,_)=each.unwrap();
        let (_,attrs)=root.unwrap();

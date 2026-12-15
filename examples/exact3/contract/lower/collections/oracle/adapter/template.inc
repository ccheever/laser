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
            1=>return err("lower-collection-template","a virtualized list holds exactly one direct `for` and nothing beside it; a header, footer, loading or streaming row is a row of that `for`'s collection, appended by a derive (docs/recipes/long-lists.md)",span),
            2=>return err("lower-collection-template","a `for` in a virtualized list needs exactly one element flow root (wrap conditional or multiple roots in column)",span),
            3=>return err("lower-collection-flow","a virtual row root must participate in normal flow",span),
            0=>{},
            _=>unreachable!()
        }
        let (var,index,_)=each.unwrap();
        let (_,attrs)=root.unwrap();

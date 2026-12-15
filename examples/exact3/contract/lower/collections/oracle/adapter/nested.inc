    fn check_nested(&self,nodes:&[Node],inner:bool)->Result<(),LowerError>{
        let mut stack:Vec<_>=nodes.iter().rev().map(|n|(0u32,n)).collect();
        let mut refs=vec![];
        let mut rows=vec![];
        let mut flat=vec![];
        while let Some((depth,node))=stack.pop(){
            let mut active=false;
            if let Node::Element{attrs,..}=node{
                active=k::cl_col_virtual(true,&words(attrs)).unwrap();
                if active{
                    match self.class_rows(attrs).ok().flatten(){
                        Some((_,mut expanded))=>{
                            expanded.extend(attrs.iter().filter(|a|a.name!="class").cloned());
                            flat.extend(words(&expanded));
                        },
                        None=>flat.extend(words(attrs)),
                    }
                }
            }
            refs.push(node);
            rows.extend([depth,u32::try_from(flat.len()).unwrap(),u32::from(active)]);
            let first=stack.len();
            for children in node.child_lists(){
                stack.extend(children.iter().map(|child|(depth+1,child)));
            }
            stack[first..].reverse();
        }
        let result=k::cl_col_nesting(&rows,&flat,inner).unwrap();
        if result==0{return Ok(())}
        let Node::Element{attrs,span,..}=refs[(result>>32) as usize] else{unreachable!()};
        match result as u32 {
            1=>err("lower-collection-depth",message(30,false,"","","",0,0),literal(attrs,"virtualized").unwrap().span),
            2=>err("lower-collection-reorder",message(31,false,"","","",0,0),literal(attrs,"reorderdrop").unwrap().span),
            3=>err("lower-collection-unbounded",message(32,false,"","","",0,0),*span),
            _=>unreachable!(),
        }
    }

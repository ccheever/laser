        let mut data=words(attrs);
        let virtualized=k::cl_col_virtual(tag=="list",&data).unwrap();
        let row=k::cl_row_list(&data).unwrap();
        let shapes=&self.types.shapes;
        for (i,a) in attrs.iter().enumerate(){
            if !virtualized{break}
            if a.name=="flex" && super::values::flex_bounds(&a.value){data[4*i+3]|=8}
            if row && matches!(a.name.as_str(),"height"|"gap"|"row-gap"|"column-gap"){
                let mut stack=vec![&a.value];
                let mut kinds=Vec::new();
                let mut bits=Vec::new();
                while let Some(e)=stack.pop(){
                    if let Expr::Ternary(_,yes,no,_)=e{stack.extend([yes.as_ref(),no.as_ref()]);continue}
                    let n=numeric_literal(e);
                    let kind=if n.is_some(){3}else if matches!(e,Expr::Str(..)|Expr::Bool(..)){6}else{
                        match contract_types::infer(e,scope,shapes){Ok(Ty::Number)=>5,Err(_)=>0,_=>6}
                    };
                    kinds.push(kind);
                    bits.push(n.unwrap_or_default().to_bits());
                }
                data[i*4+3]|=k::cl_col_point_flags(&kinds,&bits).unwrap();
            }
        }
        let reach=literal(attrs,"reach-margin").map_or(0,|a|{
            let text=string(a);
            let bytes=text.unwrap_or_default().as_bytes();
            k::cl_col_reach(bytes,text.is_some(),virtualized,&mut vec![0;bytes.len()]).unwrap()
        });
        let mut key_ty=None;
        let mut key_span=span;
        let mut keep=0;
        if virtualized && (literal(attrs,"keep-mounted").is_some() || literal(attrs,"reorderdrop").is_some()){
            if let [Node::Each{var,index,list,key,..}]=children{
                let item=match contract_types::infer(list,scope,shapes){Ok(Ty::List(t)|Ty::BoundedList(t,_))=>*t,_=>Ty::Unknown};
                let mut inner=scope.clone();
                inner.push_each(var,index.as_deref(),item);
                key_ty=collection_row_key(self.collection_generation,key,&inner,shapes);
                key_span=key.span();
                if let Some(a)=literal(attrs,"keep-mounted"){
                    keep=contract_types::infer(&a.value,scope,shapes).ok().as_ref().map_or(0,|t|collection_key(self.collection_generation,t,true));
                }
            }
        }
        let keyed=key_ty.as_ref().map_or(0,|t|collection_key(self.collection_generation,t,false));
        let complete=key_ty.as_ref().is_some_and(Ty::is_complete);
        let result=k::cl_check_collection(tag=="list",&data,reach,keep,keyed,complete).unwrap();
        if virtualized {super::origin::trace("flow")}
        if result!=0{
            let code=result as u32;
            let a=attrs.get((result>>32) as usize);
            let name=a.map_or("",|a|&a.name);
            let at=a.map_or(span,|a|a.span);
            if code==17{return err("lower-collection-edge",super::vocab::collection_edge_refusal(name),at)}
            let ids=["",
                     "lower-collection-flow",
                     "lower-collection-flow",
                     "lower-collection-flow",
                     "lower-collection-estimate",
                     "lower-attr-value",
                     "lower-attr-value",
                     "lower-collection-reorder",
                     "lower-collection-flow",
                     "lower-collection-flow",
                     "lower-collection-cross",
                     "lower-collection-flow",
                     "lower-collection-flow",
                     "lower-collection-flow",
                     "lower-collection-unbounded",
                     "lower-collection-flow",
                     "lower-collection-flow",
                     "",
                     "lower-list-virtualized",
                     "lower-reach-margin",
                     "lower-list-virtualized",
                     "lower-attr-type",
                     "lower-reorder-collection",
                     "lower-reorder-group",
                     "lower-reorder-group",
                     "lower-reorder-key",
                     "lower-collection-opt-in"];
            let at=match code{10|14=>span,24|25=>key_span,_=>at};
            let ty=key_ty.filter(|_|matches!(code,24|25)).map(|t|t.to_string()).unwrap_or_default();
            return err(ids[code as usize],message(code,row,name,tag,&ty,keyed,keep),at)
        }
        if !virtualized{return Ok(())}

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
                key_ty=contract_types::infer(key,&inner,shapes).ok();
                key_span=key.span();
                if let Some(a)=literal(attrs,"keep-mounted"){
                    keep=contract_types::infer(&a.value,scope,shapes).ok().as_ref().map_or(0,list_kind);
                }
            }
        }
        let keyed=key_ty.as_ref().map_or(0,key_kind);
        let complete=key_ty.as_ref().is_some_and(Ty::is_complete);
        let result=k::cl_check_collection(tag=="list",&data,reach,keep,keyed,complete).unwrap();
        if virtualized {super::origin::trace("flow")}
        if result!=0{
            let code=result as u32;
            let a=attrs.get((result>>32) as usize);
            let name=a.map_or("",|a|&a.name);
            let at=a.map_or(span,|a|a.span);
            let types=["","string","number","bool"];
            match code{
                1=>return err("lower-collection-flow", "a virtualized list's `display` is a literal `block` (it scrolls vertically) or `flex` (a row that scrolls horizontally)",at),
                2=>return err("lower-collection-flow", "`flex-direction` needs `display=\"flex\"` on a virtualized list; CSS ignores it on a block, and the list would silently scroll vertically",at),
                3=>return err("lower-collection-flow", "a virtualized flex list is a `flex-direction: row`; a reversed row is an inverted list, and a column is `display: block`",at),
                4=>{
                    let (axis,own)=if row{("horizontally","estimated-item-width")}else{("vertically","estimated-item-height")};
                    return err("lower-collection-estimate",format!("`{name}` estimates the other axis; this list scrolls {axis}, so its estimate is `{own}`"),at)
                }
                5=>return err("lower-attr-value", "`scroll-restoration` is `auto` (a nested list keeps where its reader left it) or `manual` (the app does)",at),
                6=>return err("lower-attr-value", "`scroll-start` is `start` (the default) or `end` (the list opens at its last row)",at),
                7=>return err("lower-collection-reorder", "reordering is vertical; a virtualized row list refuses `reorderdrop` until a consumer needs it (LLP 1070 §4.7)",at),
                8=>return err("lower-collection-flow",format!("`{name}` on a vertical virtualized list: it is a block, where CSS lays out no gap; space rows with a `margin-bottom` on the row root"),at),
                9=>return err("lower-collection-flow",format!("`{name}` on a virtualized row list is a nonnegative number of points, a literal or a computed number, which the list counts between its items"),at),
                10=>return err("lower-collection-cross","a virtualized row list needs a `height` in points, a literal or a computed number: an auto height would be its tallest mounted item, which changes as items mount",span),
                11..=13=>{
                    let reason=["a wrapping virtualized list is a grid, which is not windowed","main-axis alignment would move the items' starts; space items with a margin on the row root","a right-to-left virtualized row list is not windowed yet; its `scrollLeft` counts from the right edge"][(code-11) as usize];
                    return err("lower-collection-flow",format!("`{name}` on a virtualized row list: {reason}"),at)
                }
                14=>return err("lower-collection-unbounded","a virtualized list needs height, max-height, or flex constraining its vertical scrollport",span),
                17=>return err("lower-collection-edge",super::vocab::collection_edge_refusal(name),at),
                18=>return err("lower-list-virtualized","`reach-margin` sets how far ahead of an edge a virtualized list's `reachstart` and `reachend` fire; it goes on `list virtualized=true`",at),
                19=>return err("lower-reach-margin","`reach-margin` takes a literal: one or two nonnegative px or % lengths, before and after, a % being of the list's port (for example \"200%\" or \"0px 800px\"); the default is one port, \"100%\"",at),
                20=>return err("lower-list-virtualized","`keep-mounted` names rows a virtualized list keeps mounted wherever its window is; it goes on `list virtualized=true`, whose rows are the only ones that unmount",at),
                21=>return err("lower-attr-type",format!("`keep-mounted` names rows by the `for`'s key, a {}; these keys are {}s and would name no row",types[keyed as usize],types[keep as usize]),at),
                22=>return err("lower-reorder-collection",format!("`reorderdrop` reorders a virtualized list's rows, and every host drags only those: write `list virtualized=true` with one `for`, and give each row a handle with `reorderFor` naming the list's `id`; on {} it would never fire",if tag=="list"{"a list that is not virtualized".to_string()}else{format!("`{tag}`")}),at),
                23=>return err("lower-reorder-group","`reorderGroup` joins lists that take a drop: give this `list virtualized=true` a `reorderdrop` and an `id`",at),
                24=>return err("lower-reorder-group",format!("a grouped list's rows move between lists by their keys, so its `for` is keyed by a string, not a {}: key it by the item's string id",key_ty.unwrap()),key_span),
                25=>return err("lower-reorder-key",format!("`reorderdrop` passes row keys as strings, so key this `for` by a string that identifies the item, not by a `{}`",key_ty.unwrap()),key_span),
                26=>return err("lower-collection-opt-in","`virtualized` requires a literal boolean on `list`",at),
                _=>unreachable!()
            }
        }
        if !virtualized{return Ok(())}

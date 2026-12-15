                let lookup = |found|cl_ffi::cl_styles_state_under(l.as_bytes(),&implicit,result as u32,found).unwrap();
                let mut source=lookup(u32::MAX);
                crate::tags::record("state_under");
                let mut supplied=None;
                if source==0 {
                    supplied=base_of(&base,&l)?;
                    source=lookup(supplied.as_ref().map_or(0,|(_,i)|u32::try_from(*i+1).unwrap()));
                }
                let index=source as u32 as usize;
                let (under,mut fold) = match source>>32 {
                    1=>{
                        let f=folded.remove(index-1);
                        (f.1,f.5)
                    }
                    2=>{
                        let a=&base[index-1];
                        let fold=Fold {
                            base:a.written.then(||(a.span,a.name.clone())),
                            parts:Vec::new(),
                            selection:choices.get(&a.name).cloned(),
                        };
                        (supplied.unwrap().0,fold)
                    }
                    3=>(implied[index-1].1.clone(),Fold::default()),
                    4=>(Expr::None(row.span),Fold::default()),
                    _=>panic!("invalid state base"),
                };
                let flags=u32::from(fold.base.is_some()) | u32::from(row.written)<<1
                    | u32::from(metric_in(&under))<<2 | u32::from(self.sites.is_some())<<3
                    | u32::from(fold.selection.is_some())<<4 | u32::from(*class)<<5;
                let mut label=vec![0;row.name.len()+16];
                let select=|reply,dst:&mut [u8]|cl_ffi::cl_styles_state_source(row.name.as_bytes(),step[1],flags,reply,dst).unwrap();
                let mut action=select(0,&mut label);
                crate::tags::record("state_source");
                let mut selected=None;
                if action>>32!=0 {
                    let key=std::str::from_utf8(&label[..(action>>32) as usize]).unwrap();
                    selected=choices.get(key).cloned();
                    action=select(if selected.is_some(){1}else{2},&mut label);
                }
                if action&1==0 {fold.base=None;}
                fold.parts.push((state,row.span));
                if action&28!=0 {
                    let base=match action&28 {
                        4=>fold.selection.take().unwrap(),
                        8=>crate::selection::Choice::row(&under,fold.base.as_ref().unwrap().0),
                        16=>crate::selection::Choice::unwritten(row.span),
                        _=>panic!("invalid state fallback"),
                    };
                    let selected=match action&96 {
                        32=>crate::selection::Choice::row(&v,row.span),
                        64=>selected.unwrap(),
                        _=>panic!("invalid state selection"),
                    };
                    fold.selection=Some(crate::selection::Choice::choose(condition.clone(),selected,base,Some(state),None)?);
                }
                let value=choose(condition.clone(),v,under,row.span)?;
                folded.push((l,value,row.span,action&2!=0,by_class,fold));
            }
        }

            let flags:Vec<_>=c.props.iter().zip(&ct.props).map(|(p,t)|{
                let kind=match t{
                    contract_types::Ty::Action(None)=>2,
                    contract_types::Ty::Action(Some(_))=>4,
                    _=>0
                };
                kind+u32::from(read.contains(p.name.as_str()))
            }).collect();
            let mut layout=vec![0;flags.len()+1];
            assert_eq!(cl_ffi::ffi::cl_components_declare(&flags,c.states.len() as u32,c.actions.len() as u32,
                crate::components_frames::has_children_slot(c),!crate::components_frames::direct_use_targets(c).is_empty(),&mut layout).unwrap(),0);
            let framed=layout[0]!=0;

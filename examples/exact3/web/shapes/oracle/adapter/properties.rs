            let role=match b.kind{
                BindingKind::Prop if b.id==PropId::Text as u16=>1,
                BindingKind::Prop if b.id==PropId::TestId as u16=>2,
                BindingKind::Style if b.id==StyleId::FlexDirection as u16=>3,
                BindingKind::Prop if b.id==PropId::Type as u16=>4,
                _=>0
            };
            let mut a=[level as u32,crate::projection::props::hatch(&b) as u32,role,b.written as u32,0];
            match crate::shapes_bridge::emit(9,&a,&[""]).as_str(){
                "-"=>continue,
                "T"=>{text_binding=Some(index); continue;},
                "?"=>(),
                _=>unreachable!()
            }
            let value=literal(plan,b.expr)?;
            a[4]=1+value.is_string() as u32;
            match crate::shapes_bridge::emit(9,&a,&[value.as_str().unwrap_or("")]).as_str(){
                "I"=>{test_id=value; properties.push((level,b.kind,b.id,None));continue;},
                "X"=>return None,
                "C"=>is_column=true,
                "c"=>is_column=false,
                "B"=>is_button=true,
                "b"=>is_button=false,
                "P"=>(),
                _=>unreachable!()
            }
            properties.push((level,b.kind,b.id,Some(value)));

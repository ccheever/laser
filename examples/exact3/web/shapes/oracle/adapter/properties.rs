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
            let string=value.starts_with('S');
            a[4]=1+string as u32;
            let word=if string {&value[2..value.len()-1]}else{""};
            properties.extend([level as u32,b.kind as u32,b.id as u32]);
            match crate::shapes_bridge::emit(9,&a,&[word]).as_str(){
                "I"=>{test_id=value[1..].to_owned(); values.push(String::new());continue;},
                "X"=>return None,
                "C"=>is_column=true,
                "c"=>is_column=false,
                "B"=>is_button=true,
                "b"=>is_button=false,
                "P"=>(),
                _=>unreachable!()
            }
            values.push(value[1..].to_owned());

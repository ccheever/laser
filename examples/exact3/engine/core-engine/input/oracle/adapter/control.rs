                let session=self.session.as_ref().expect("displayed document");
                if session.handler(id,event_kind).is_none(){return Verdict::Accepted}
                let node=self.view.sites.site(session.core(),id).map(|(k,_)|k);
                let toggle=matches!(node,Some(Kind::Checkbox|Kind::Switch));
                let range=node==Some(Kind::Range);
                let row=if range {session.reader().get(id)}else{None};
                use exact_core_plan::vocab::PropId;
                let props=row.as_ref().and_then(|r|r.properties.carried());
                let bound=|id:PropId|{
                    use exact_core::scene_delta::columns::Value as Column;
                    match props.as_ref().and_then(|s|s.get(id as u16)){
                        Some(Column::Str(s))=>(0,0,s.try_string().unwrap_or_default()),
                        Some(Column::Int(n))=>(2,*n as u64,String::new()),
                        Some(Column::Float(bits))=>(3,*bits,String::new()),
                        _=>(1,0,String::new())
                    }
                };
                let (l,a,low)=bound(PropId::Min);
                let (h,b,high)=bound(PropId::Max);
                let (s,c,step)=bound(PropId::Step);
                let mut result=[0;2];
                let mut bytes=[0;350];
                let tag=input_k::ce_input_control(toggle,range,row.is_some(),value.as_bytes(),
                    low.as_bytes(),high.as_bytes(),step.as_bytes(),l|(h<<2)|(s<<4)|fields_zero::range(),a,b,c,&mut result,&mut bytes).unwrap();
                let raw=||core::str::from_utf8(&bytes[..result[1] as usize]).unwrap().to_owned();
                let (payload,raw_str)=match tag{
                    0=>(Value::str(value),value.clone()),
                    1=>(Value::Bool(result[0]!=0),raw()),
                    2=>(Value::Number(f64::from_bits(result[0])),raw()),
                    code=>return Verdict::ALL[code as usize],
                };

        let entity;
        let (tag,a,b,bytes)=match self{
            Self::Entity(e)=>{entity={let mut buf=[0;32]; let n=scenario_k::sc_observe_value(3,e.index.into(),e.generation,&mut buf).unwrap(); buf[..n as usize].to_vec()};(0,e.index,e.generation,entity.as_slice())}
            Self::Instance{scope,key}=>(1,scope.0,scope.1,key.as_slice())
        };
        let mut dst=vec![0;64+2*bytes.len()];
        let n=scenario_k::sc_target(tag,a,b,0,u32::try_from(bytes.len()).expect("length exceeds field width"),bytes,&mut dst).unwrap();
        f.write_str(std::str::from_utf8(&dst[..n as usize]).unwrap())

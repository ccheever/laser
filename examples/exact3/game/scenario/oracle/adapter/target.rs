        let entity;
        let (tag,a,b,bytes)=match self{
            Self::Entity(e)=>{entity=e.to_string();(0,e.index,e.generation,entity.as_bytes())}
            Self::Instance{scope,key}=>(1,scope.0,scope.1,key.as_slice())
        };
        let mut dst=vec![0;64+2*bytes.len()];
        let n=scenario_k::sc_target(tag,a,b,0,bytes.len() as u32,bytes,&mut dst).unwrap();
        f.write_str(std::str::from_utf8(&dst[..n as usize]).unwrap())

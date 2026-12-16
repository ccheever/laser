        let reply=data.answer(&mut store,name,&[Value::Number(0.0)]);
        let tag=match &reply {
            Ok(Answer::Now(_))=>0,
            Ok(Answer::Later(_))=>1,
            Err(DataError::UnknownSource(_))=>2,
            Err(DataError::BadArguments(_))=>3,
            Err(DataError::Unavailable(_))=>4,
            Err(DataError::DeferredAtBake{..})=>5,
            Err(DataError::Interface(_))=>6,
            Err(DataError::Failed(..))=>7,
            Err(DataError::Overrun(_))=>8,
        };
        let continuation=match &reply {
            Ok(Answer::Later(r))=>r.continuation,
            _=>None,
        };
        let action=cli_k::cli_snapshot_refresh_action(tag,continuation.is_some()).unwrap();
        let why=match (action,reply) {
            (0,_)=>continue,
            (1,Ok(Answer::Now(value)))=>match mismatch(plan,signature.ty,&value,"result"){
                Some(s)=>s,
                None=>continue,
            },
            (2,_)=>{ data.discard(continuation.unwrap()); continue; }
            (3,_)=>String::new(),
            (4,Err(DataError::BadArguments(s)|DataError::Interface(s)|DataError::Failed(_,s,_)))=>s,
            _=>unreachable!("invalid snapshot completion"),
        };
        let mut dst=vec![0;kind.len()+name.len()+why.len()+256];
        let size=cli_k::cli_snapshot_refresh_error(action,kind.as_bytes(),name.as_bytes(),why.as_bytes(),&mut dst).unwrap();
        dst.truncate(usize::try_from(size).unwrap());
        return Err(String::from_utf8(dst).unwrap());

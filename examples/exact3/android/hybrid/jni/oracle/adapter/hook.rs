        let next=crate::ah_k::ah_app_reply(registration,boot.is_ok()).unwrap();
        let mut engine=boot?;
        assert_eq!(next,5);
        let request=crate::ah_k::ah_window_hook_begin(kind,is_primary,rooted).unwrap();
        let (status,hook_result)=match request&7 {
            1=>(1,Ok(())),
            2|3=>{
                let value=before_open(&mut engine);
                (if value.is_ok(){0}else{2},value)
            }
            _=>unreachable!()
        };
        let options=crate::ah_k::ah_window_hook_complete(request,status).unwrap();
        let ready=crate::ah_k::ah_app_reply(next,options!=0).unwrap();
        if ready!=6 {return Err(hook_result.err().expect("refused hook"));}
        let kept=kept.filter(|_|options&2!=0);

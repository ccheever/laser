        let route=match &msg {
            Ok(Msg::Call(seq,Ok(op),_))=>{
                let tag=match op {
                    Op::StartOpen{..}=>22,
                    Op::WaitHandle{..}=>23,
                    Op::Handles=>24,
                    Op::StartVerify{..}=>25,
                    Op::Wait{..}=>31,
                    _=>u32::MAX,
                };
                let call=k::SesMsg{tag:2,seq:*seq,payload:1,reply:1};
                k::ses_serve(&call,tag,handles.blocked(op).is_some()).unwrap()
            }
            _=>0,
        };

                let (kind,second,reason)=match &reply.body {
                    ReplyBody::DeviceLost{..}=>(1,false,""),
                    ReplyBody::Committed=>(2,false,""),
                    ReplyBody::Readback{id,..}=>(3,*id==2,""),
                    ReplyBody::Refused(r)=>(4,false,r.reason.as_str()),
                    ReplyBody::Fault{reason,..}=>(5,false,reason.as_str()),
                    _=>(0,false,"")
                };
                match gn::gn_reply(kind,reply.submission==id,second,reason.as_bytes()).unwrap(){
                    0=>{}
                    1=>return self.recover(),
                    2=>committed=true,
                    slot @ (3|4)=>{
                        let ReplyBody::Readback{bytes,format,..}=reply.body else{unreachable!()};
                        got[(slot-3)as usize]=Some((bytes,format));
                    }
                    5=>{
                        let ReplyBody::Refused(r)=&reply.body else{unreachable!()};
                        return Err(gn_gpu_message(5,r.command_index,reason))
                    }
                    6=>return Err(gn_gpu_message(6,0,reason)),
                    _=>unreachable!()
                }

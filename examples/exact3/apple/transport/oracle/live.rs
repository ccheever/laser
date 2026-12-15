// The inputs fixture supplies a real compiled launch plan and callbacks.
// Derive debug answers from the very same capability and generation.
#[path="../consumer/inputs/suspension_reply_fixture_tests.rs"]
mod fixture;
fn main(){
    use exact_apple_session::*;
    use exact_engine_api::{Acknowledgement,Answered,Engine,Question,Work};
    use std::{collections::BTreeMap,ffi::c_void,slice};
    use carrier::*;
    extern "C" fn start(context:*mut c_void,raw:*mut c_void) {
        unsafe {
            let w=&*raw.cast::<Work<exact_loader::Exchange>>();
            let mut n=0;
            let debug=carrier::checks::exact_carrier_request_debug(raw,&mut n);
            let expected=serde_json::json!({
                "capability":w.capability.info(),"target":w.target,"method":w.method,
                "url":w.url,"headers":w.headers,"body":w.body,"forced":w.forced
            }).to_string();
            assert_eq!(slice::from_raw_parts(debug,n),expected.as_bytes());
            carrier::checks::exact_carrier_debug_free(debug.cast_mut(),n);
            assert_eq!(exact_carrier_ticket(raw),w.capability.info().ticket);
            assert_eq!(exact_carrier_header_count(raw),w.headers.len());
            let url=exact_carrier_url(raw,&mut n);
            assert_eq!(slice::from_raw_parts(url,n),w.url.as_bytes());
            let method=exact_carrier_method(raw,&mut n);
            assert_eq!(slice::from_raw_parts(method,n),w.method.as_bytes());
            let data=exact_carrier_request_body(raw,&mut n);
            assert_eq!(slice::from_raw_parts(data,n),w.body);
            for (i,(name,value)) in w.headers.iter().enumerate(){
                let p=exact_carrier_header_name(raw,i,&mut n);
                assert_eq!(slice::from_raw_parts(p,n),name.as_bytes());
                let p=exact_carrier_header_value(raw,i,&mut n);
                assert_eq!(slice::from_raw_parts(p,n),value.as_bytes());
            }
            *context.cast::<*mut c_void>()=raw;
        }
    }
    extern "C" fn abort(_: *mut c_void,_:u64){}
    let plan=fixture::request(false);
    unsafe {
        let make=|id| {
            let raw=exact_session_create(plan.as_ptr(),plan.len(),id,100.,100.,17.,Some(fixture::measure),fixture::raw_links(&plan));
            let rev=exact_session_take(raw);
            assert!(!rev.is_null());
            let h=*exact_revision_header(rev);
            exact_revision_release(rev);
            assert!(exact_session_acknowledge(raw,&Acknowledgement::new(h.session,h.revision,h.generation)));
            raw
        };
        let owner=make(7);
        let other=make(8);
        fixture::foreign_reply(owner,other,exact_carrier_poll,exact_carrier_deliver,exact_carrier_response,exact_carrier_body,exact_carrier_release);
        exact_session_free(owner);
        exact_session_free(other);
        let raw=make(9);
        let mut req: *mut c_void=std::ptr::null_mut();
        exact_carrier_poll(raw,(&mut req as *mut *mut c_void).cast(),start,abort);
        assert!(!req.is_null());
        exact_carrier_release(req);
        let session=&mut *raw.cast::<Session>();
        let e=session.engine().unwrap();
        let mut texts=BTreeMap::new();
        for id in ["list","row-1","row-2","title","save","error"]{
            if let Ok(Answered::Node(Some(node)))=e.sync(Question::Find{test_id:id.into()}){
                if let Ok(Answered::Texts(t))=e.sync(Question::Text{node}){texts.insert(id,t);}
            }
        }
        let expected=serde_json::json!({"url":e.url(),"turns":e.turns(0),"texts":texts}).to_string();
        let mut n=0;
        let p=carrier::checks::exact_carrier_state(raw,&mut n);
        assert_eq!(slice::from_raw_parts(p,n),expected.as_bytes());
        assert!(!exact_carrier_open_kept(raw,b"\xff".as_ptr(),1,std::ptr::null(),0));
        let p=exact_carrier_take_kept(raw,&mut n);
        exact_carrier_free_bytes(p.cast_mut(),n);
        exact_session_free(raw);
    }
    println!("foreign reply, duplicate, request loans, debug bytes, state bytes and invalid URL passed")
}

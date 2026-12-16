    use crate::ah_k as k;
    let mut op=k::ah_waker_begin(!wake_obj.is_null()).unwrap();
    let mut vm=std::ptr::null();
    let mut cls=ptr::null_mut();
    let mut method:JMethodId=ptr::null_mut();
    let mut global_ref=ptr::null_mut();
    loop {
        let yes=match op&255 {
            0=>return None,
            1=>{
                let get:extern "C" fn(JNIEnv,*mut JavaVM)->JInt=std::mem::transmute(env_fn(env,FN_GET_JAVA_VM));
                get(env,&mut vm)==JNI_OK && !vm.is_null()
            }
            2=>{cls=get_object_class(env,wake_obj);!cls.is_null()}
            3|4=>exception_pending(env),
            5=>{clear_exception(env);true}
            6|8=>{delete_local_ref(env,cls);!method.is_null()}
            7=>{method=get_method_id(env,cls,b"onAuthFenceWake\0",b"()V\0");true}
            9=>{global_ref=new_global_ref(env,wake_obj);!global_ref.is_null()}
            10=>return Some(Self{vm,global_ref,method}),
            _=>unreachable!()
        };
        op=k::ah_waker_next(op,yes).unwrap();
    }

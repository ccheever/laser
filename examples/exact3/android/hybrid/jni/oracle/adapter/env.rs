    use crate::ah_k as k;
    let mut env:*mut c_void=ptr::null_mut();
    let mut op=k::ah_vm_query(!vm.is_null()).unwrap();
    loop {
        let status=match op {
            0=>return None,
            1=>{
                let get:extern "C" fn(JavaVM,*mut *mut c_void,JInt)->JInt=std::mem::transmute(vm_fn(vm,VM_GET_ENV));
                get(vm,&mut env,JNI_VERSION_1_6)
            }
            2=>{
                let attach:extern "C" fn(JavaVM,*mut *mut c_void,*mut c_void)->JInt=std::mem::transmute(vm_fn(vm,VM_ATTACH_CURRENT_THREAD));
                attach(vm,&mut env,ptr::null_mut())
            }
            3|4=>return Some(Self{vm,env:env.cast(),lease:op}),
            _=>unreachable!()
        };
        op=k::ah_vm_complete(op,status,!env.is_null()).unwrap();
    }

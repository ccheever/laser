    use crate::ah_k as k;
    let inline=cfg!(feature="inline-text");
    let mut op=k::ah_jm_begin(1,inline,false).unwrap();
    let mut vm=ptr::null();
    let mut cls=ptr::null_mut();
    let mut method=ptr::null_mut();
    let mut arr=ptr::null_mut();
    let mut global=ptr::null_mut();
    let mut out_arr=ptr::null_mut();
    loop {
        let ok=match op {
            0=>return None,
            1=>{
                let get:extern "C" fn(JNIEnv,*mut JavaVM)->JInt=std::mem::transmute(env_fn(env,FN_GET_JAVA_VM));
                k::ah_jm_admit(get(env,&mut vm),!vm.is_null(),!measurer.is_null()).unwrap()
            }
            2=>{cls=get_object_class(env,measurer);true}
            3|4=>{
                method=if op==3 {
                    get_method_id(env,cls,b"measureRuns\0",b"(Ljava/lang/String;FIIZFZF[F[B)V\0")
                }else{get_method_id(env,cls,b"measure\0",b"(Ljava/lang/String;FIIZFZF[F)V\0")};
                !method.is_null()
            }
            5|6=>{delete_local_ref(env,cls);true}
            7=>{
                let mk:extern "C" fn(JNIEnv,JSize)->JFloatArray=std::mem::transmute(env_fn(env,FN_NEW_FLOAT_ARRAY));
                arr=mk(env,3);
                !arr.is_null()
            }
            8=>{global=new_global_ref(env,measurer);true}
            9=>{out_arr=new_global_ref(env,arr);true}
            10=>{delete_local_ref(env,arr);true}
            11=>return Some(Self{vm,measurer:global,method,out_arr}),
            _=>unreachable!()
        };
        op=k::ah_jm_complete(op,inline,ok).unwrap();
    }

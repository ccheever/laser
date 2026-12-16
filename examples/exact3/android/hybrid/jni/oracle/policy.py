"""Verify interface projections at the Rust expression and region-call boundaries."""
import re

def tests(src, capture):
    j,g,w,l=[(src/name).read_text() for name in ("jni.rs","jni/gestures.rs","jni/window.rs","jni/layout.rs")]
    if capture:
        def one(pattern,s):
            return re.search(pattern,s)[1]
        boot=one(r"(if require_ibc && ibc.is_empty\(\) \{)",w)+"""8}else{
            let kept="""+one(r"let kept = (.*?then_some.*?);",w)+""";
            let ibc="""+one(r"let ibc = (.*?then_some.*?);",w)+""";
            let nav="""+one(r"(\(!nav.is_empty\(\)\).then_some\(nav.as_slice\(\)\))",w)+""";
            kept.is_some() as u32+2*ibc.is_some() as u32+4*nav.is_some() as u32
        }"""
        route="match op {1=>("+one(r"if (expected_visit < 0)",j)+""") as u32,
            2=>(!("""+one(r"if (len_fn\(env, out_arr\) < 2)",j)+""")) as u32,
            3=>("""+one(r"(status as u16)",j)+""") as u32,
            4=>"""+one(r"(kind.max\(0\) as u32)",j)+""",
            5=>("""+one(r"if (height_handle != 0)",g)+""") as u32,_=>unreachable!()}"""
        region="match (kind,index){"
        for i,name in enumerate(["out6","out2","out3","out_nodes4","out"],1):
            size=one(r"set(?:_l)?\(env, "+name+r", 0, (\d+),",l if i==5 else g)
            region+=f"({i},0)=>{size},"
        region+="(4,1)=>"+one(r"set_d\(env, out_vals9, 0, (\d+),",g)+",_=>0}"
    else:
        boot="crate::ah_k::ah_jni_boot(require_ibc,kept.len() as u64,ibc.len() as u64,nav.len() as u64).unwrap()"
        route="crate::ah_k::ah_jni_route(op,x as u64).unwrap()"
        region="crate::ah_k::ah_jni_region(kind,index).unwrap()"
    return """
    #[test] fn ah_vm_routes(){
        for mask in 0..16 {
            let require_ibc=mask&8!=0;
            let (kept,ibc,nav)=(vec![1;mask&1],vec![2;mask&2],vec![3;mask&4]);
            let fields="""+boot+""";
            observe(31,&[mask as u8],&[fields as u8]);
        }
        for op in 1..=5u32 {
            for x in [i64::MIN,i32::MIN as i64,-1,0,1,2,3,255,65535,65536,i32::MAX as i64,i64::MAX] {
                if op!=1 && i32::try_from(x).is_err(){continue;}
                if op==5 && u8::try_from(x).is_err(){continue;}
                let (expected_visit,status,kind,height_handle)=(x,x as i32,x as i32,x as u8);
                let (env,out_arr)=((),());
                let len_fn=|_:(),_:()|x as i32;
                let value="""+route+""";
                let mut data=vec![op as u8];
                data.extend(x.to_le_bytes());
                observe(32,&data,&value.to_le_bytes());
            }
        }
        for kind in 1..=5 {
            for index in 0..=2{
                let n="""+region+""";
                observe(33,&[kind as u8,index as u8],&[n as u8]);
            }
        }
    }
    """

def patch(src):
    for name in ("jni.rs","jni/window.rs","jni/layout.rs","jni/gestures.rs"):
        p=src/name
        s=p.read_text()
        if "if require_ibc && ibc.is_empty()" in s:
            nav="nav.len() as u64" if "window" in name else "0"
            s=s.replace("if require_ibc && ibc.is_empty() {",
                f"let flags=crate::ah_k::ah_jni_boot(require_ibc,kept.len() as u64,ibc.len() as u64,{nav}).unwrap();\n    if flags==8 {{")
            for bit,field in enumerate(("kept","ibc","nav")):
                s=s.replace(f"(!{field}.is_empty()).then_some",f"(flags&{1<<bit}!=0).then_some")
        for op,pred,arg,suffix in [
            (1,"expected_visit < 0","expected_visit","!=0"),
            (2,"len_fn(env, out_arr) < 2","len_fn(env,out_arr)","==0"),
            (3,"status as u16","status"," as u16"),
            (4,"kind.max(0) as u32","kind",""),
            (5,"height_handle != 0","height_handle","!=0")]:
            s=s.replace(pred,f"crate::ah_k::ah_jni_route({op},{arg} as u64).unwrap(){suffix}")
        for i,arr in enumerate(["out6","out2","out3","out_nodes4","out","out_vals9"],1):
            kind,index=(4,1) if i==6 else (i,0)
            s=re.sub(r"(set(?:_[ld])?\(env, "+arr+r", 0, )\d+,",rf"\g<1>crate::ah_k::ah_jni_region({kind},{index}).unwrap() as i32,",s)
        p.write_text(s)

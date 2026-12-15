src="kernel_override.rs"
rust="""
use std::sync::atomic::{AtomicU32,AtomicBool,AtomicU64,Ordering};
type Vm=();
#[derive(Debug,Clone,Copy)]
struct JsValue(Option<f64>);
impl JsValue{
    const UNDEFINED: Self=Self(None);
    fn as_f64(self)->Option<f64>{self.0}
    fn from_f64(x:f64)->Self{Self(Some(x))}
}
fn range_err(_: &mut Vm, s:&str)->JsValue{
    let code=if s.ends_with("non-finite number"){1}
    else if s.contains("i32 out of range"){2}
    else if s.contains("u32 out of range"){3}
    else if s.contains("i53 out of range"){4}
    else if s.ends_with("out of range"){5}
    else if s.contains("division by zero"){6}
    else{panic!("{s}")};
    JsValue(Some(code as f64))
}
""" + part(src,"const SLOW_FRAME_US","fn range_err(") + part(src,"fn arg_f64(","fn install_ibx_prelude(") + """
fn buffer(needed:usize,cap:usize,live:bool)->(u32,usize){
""" + part(src,"        let cap_needed =", "        let reusable =") + """
    let cap=&cap;
    let reusable=""" + part(src,"*cap >= cap_needed","\n                && let Some(val)") + """ && live;
    if reusable{return(1,*cap)}
""" + part(src,"        let alloc_cap =","        let ab_ptr =") + """
    (0,alloc_cap)
}
struct Metrics;
impl Metrics{fn set_fault(&self,_:String){}}
struct Actor{tripped:AtomicBool,slow_streak:AtomicU32,fault_pending:AtomicBool,metrics:Metrics,wake:Box<dyn Fn()>}
impl Actor {
""" + part(src,"    fn trip(", "\n}\n\nimpl PixelRasterOverride") + """
fn finish(&self,elapsed_us:u64,res:Result<i32,String>)->Result<i32,String>{
""" + part(src,"        if self.tripped.load(Ordering::Acquire) {\n            return Err(\"kernel circuit breaker tripped", "        let t0 =") + part(src,"        match res {\n            Ok(written) => {\n                if elapsed_us >")
faults=[
    ("t>2147483647","t>=2147483647"),
    ("a>65535", "a>=65535"),
    ("i64_to_f64(a%b)", "i64_to_f64(a/b)"),
    ("if size<64: size=64","if size<64: size=63"),
    ("elapsed<=80000","elapsed<80000"),
    ("s[0]<5","s[0]<6"),
]

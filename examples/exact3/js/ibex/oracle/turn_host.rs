use super::*;
use std::io::Write;
#[test]
fn vectors() {
    let mut f = std::fs::File::create(std::env::var("IBX_TURN_HOST").unwrap()).unwrap();
    for (i,(source,answers)) in [
        ("export function run(){return 1;}",&[0,0,0][..]),
        ("export function run(){return new Promise(()=>{});}",&[0,0,1,0,0]),
        ("export function run(){return new Promise(()=>{});} export function pump(){return false;}",&[0,0,1,0,1,0]),
        ("export function run(){return new Promise(()=>{});} export function pump(){throw 1;}",&[0,0,1,0,1,2]),
        ("let n=0; export function run(){return new Promise(()=>{});} export function pump(){return ++n<2;}",&[0,0,1,0,1,1,0,1,0,1,0]),
    ].into_iter().enumerate(){
        let mut vm=Vm::new(ibex_vm::VmConfig::default()).unwrap();
        let opts=ibex_compile::CompileOptions{return_module_namespace:true,..Default::default()};
        let module=ibex_compile::compile_module_with_exports(source,&opts).unwrap();
        let exports=vm.run_module(module).unwrap();
        let e=vm.push_root(exports);
        let atom=vm.roots.atoms.intern("run");
        let run=get_prop_result(&mut vm,exports,atom,None).unwrap();
        let ret=vm.call_value(run,JsValue::UNDEFINED,&[]).unwrap();
        let r=vm.push_root(ret);
        let (out,count)=pump_turns(&mut vm,e,r,"pump");
        let end=match out{Ok(_)=>0,Err(PumpStop::Thrown(_)) if count==0=>8,Err(PumpStop::Thrown(_))=>7,Err(PumpStop::Vm(_))=>6};
        writeln!(f,"@export_abi\npub fn test_ibx_pump_{i}() -> bool:\n\tfacets no_gc, fuel\n\tvar steps: FixedArray[u64, 2]=fixed_new()").unwrap();
        for (j,a) in answers.iter().enumerate(){
            let next=if j+1==answers.len(){end}else{j%5+1};
            writeln!(f,"\tif ibx_pump(edit steps: steps.as_mut_slice(), answer: {a})!={next}: return false").unwrap();
        }
        writeln!(f,"\treturn steps[1]=={count}").unwrap();
    }
}

use super::*;
use std::io::Write;
#[test]
fn vectors() {
    let mut f = std::fs::File::create(std::env::var("IBX_TURN_HOST").unwrap()).unwrap();
    callback_cases(&mut f);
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
struct Echo;
impl TurnHost for Echo {
    fn request(&mut self, op: &str, text: &str) -> Result<String, String> {
        if op == "err" {
            Err("host refused".into())
        } else {
            Ok(text.into())
        }
    }
}
fn callback_cases(f: &mut std::fs::File) {
    for (i, (code, expr, detail)) in [
        (
            6,
            "'ok','x'",
            "this call has no turn host; make it with call_with_turn_host",
        ),
        (
            7,
            "'ok',42",
            "__exact_turn_host takes an operation and a text",
        ),
        (
            8,
            "'ok','x'",
            "the turn host is borrowed by its caller; release it before the call",
        ),
        (9, "'err','x'", "host refused"),
        (5, "'ok','x'", "x"),
    ]
    .into_iter()
    .enumerate()
    {
        let mut vm = Vm::new(ibex_vm::VmConfig::default()).unwrap();
        let binding = HostBinding::default();
        let host = Rc::new(RefCell::new(Echo));
        let guard = (code != 6).then(|| binding.bind(host.clone()));
        let borrowed = (code == 8).then(|| host.borrow_mut());
        let baseline = vm.roots.handles.len();
        install(&mut vm, binding.cap()).unwrap();
        assert_eq!(vm.roots.handles.len(), baseline);
        let src = format!("export function run(){{return __exact_turn_host({expr});}}");
        let options = ibex_compile::CompileOptions {
            return_module_namespace: true,
            ..Default::default()
        };
        let module = ibex_compile::compile_module_with_exports(&src, &options).unwrap();
        let exports = vm.run_module(module).unwrap();
        let key = vm.roots.atoms.intern("run");
        let fun = get_prop_result(&mut vm, exports, key, None).unwrap();
        match vm.call_value(fun, JsValue::UNDEFINED, &[]) {
            Ok(result) => {
                assert_eq!(code, 5);
                assert_eq!(string_arg(&vm, &[result], 0).as_deref(), Some(detail));
            }
            Err(e) => {
                let (message, _, _) = crate::exc_facts(&mut vm, e);
                assert!(message.contains(detail), "{message}");
            }
        }
        drop(borrowed);
        drop(guard);
        assert_eq!(Rc::strong_count(&host), 1);
        writeln!(f,"@export_abi\npub fn test_ibx_callback_{i}() -> bool:\n\tfacets no_gc, fuel\n\tlet slot=ibx_binding(slot: 0,event: {})\n\tif ibx_binding(slot:,event: 2)!=0: return false",if code==6{0}else{1}).unwrap();
        for stage in 0..5 {
            let refused = code == stage + 6;
            let want = if refused { code } else { stage + 1 };
            let ok = if stage == 0 {
                "ibx_binding(slot:,event: 0)==1".into()
            } else {
                (!refused).to_string()
            };
            writeln!(
                f,
                "\tif ibx_callback(stage: {stage},ok: {ok})!={want}: return false"
            )
            .unwrap();
            if refused {
                break;
            }
        }
        if (6..=8).contains(&code) {
            writeln!(f,"\tvar msg: FixedArray[u8,96]=fixed_new()\n\tif ibx_turn_text(key: {code},edit dst: msg.as_mut_slice())!={}: return false",detail.len()).unwrap();
            for (p, x) in detail.bytes().enumerate() {
                writeln!(f, "\tif msg[{p}]!={x}: return false").unwrap();
            }
        }
        writeln!(f, "\treturn ibx_pump_charge()=={PUMP_FUEL}").unwrap();
    }
}

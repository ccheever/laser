"""Small private Rust oracles. Only the pristine build sees the reference code."""
def reference(src):
    def section(name,left,right=None):
        s=(src/(name+'.rs')).read_text()
        i=s.index(left)
        return s[i:s.index(right,i) if right else None]
    return '''
use contract_syntax::IdCarrier;
use exact_plan::{asm::Asm,Stdlib};
''' + section('error','pub const OPERAND_LIMIT','/// One more local') + section('stmts','fn arguments(count') + section('expr','pub(crate) fn field_operand') + section('tagged_enums','pub(crate) fn coerce_id','/// Emit `formatId') + section('expr','const MAX_FN_DEPTH','// A shared read') + '''
fn controls(){
    let mut asm=Asm::new();
    coerce_id(&mut asm,&Ty::Id("T".into(),IdCarrier::Number),&Ty::Id("T".into(),IdCarrier::String));
    let converted=asm.position()!=0;
    let mut word=13u64;
    let pc=&mut word;
    let action=exact_plan::ActionsId(7);
''' + section('stmts','                *pc |=','\n') + '''
    let args=arguments(65535,Span::default()).unwrap();
    let field=field_operand(65535,"x",Span::default()).unwrap();
    let steps=MAX_FN_STEPS;
    let width=exact_plan::collection::ROW_FIELDS;
    println!("guards\\t{args}\\t{field}\\t{steps}\\t{converted}\\t{word}\\t{width}");
}
'''

adapted='''
fn controls(){
    assert_eq!(cl_ffi::cl_compiler_identity().unwrap(),contract_lower::compiler_identity());
    let names=["a","aa","ab"];
    for call in ["a","aa","ab","ba",""] {
        assert_eq!(cl_ffi::cl_expr_eval_named(b"aaaab",&[1,3,5],call.as_bytes()).unwrap(),names.contains(&call));
    }
    let args=cl_ffi::cl_expressions_arguments(65535).unwrap();
    let field=cl_ffi::cl_expr_field_operand(65535).unwrap();
    assert_eq!(cl_ffi::cl_expr_format_id(1,1).unwrap(),1);
    assert_eq!(cl_ffi::cl_expr_format_id(0,2).unwrap(),u32::MAX);
    let converted=cl_ffi::cl_expr_coerce_id(1,2,true).unwrap();
    let word=cl_ffi::cl_expressions_write_pc(7,13).unwrap();
    let mut budget=[1,0,32767];
    assert_eq!(cl_ffi::cl_expr_budget(&mut budget,0).unwrap(),0);
    let steps=budget[2];
    assert_eq!(cl_ffi::cl_expr_budget(&mut budget,0).unwrap(),1);
    let width=exact_plan::collection::ROW_FIELDS as u32;
    let mut message=[0;256];
    let check=|n|[0,1,n,1,0,0,0,0];
    assert_eq!(cl_ffi::ct_collections_shape(&check(width),b"rows",b"R",b"",b"",&mut message).unwrap(),0);
    assert_eq!(cl_ffi::ct_collections_shape(&check(width+1),b"rows",b"R",b"",b"",&mut message).unwrap()>>32,2);
    println!("guards\\t{args}\\t{field}\\t{steps}\\t{converted}\\t{word}\\t{width}");
}
'''

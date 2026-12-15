"""Small private Rust oracles. Only the pristine build sees the reference code."""
def reference(src):
    def section(name,left,right=None):
        s=(src/(name+'.rs')).read_text()
        i=s.index(left)
        return s[i:s.index(right,i) if right else None]
    return '''
use contract_syntax::IdCarrier;
use exact_plan::{asm::Asm,Stdlib};
''' + section('error','pub(crate) fn err<T>', 'use std::collections::HashSet;') + section('stmts','fn arguments(count') + section('expr','pub(crate) fn field_operand') + section('tagged_enums','pub(crate) fn coerce_id','/// Emit `formatId') + section('expr','const MAX_FN_DEPTH','// A shared read') + '''
fn sort_direction(rest:&[Expr],callback:&Expr)->Result<bool,LowerError>{
''' + section('expr','    let descending = match rest {','    let listed = compile(l, asm, list') + '''
    Ok(descending)
}
fn controls(){
    let at=Span::default();
    let callback=Expr::None(at);
    let invalid=Expr::Str("ascending".into(),at);
    let mut locals=65535;
    for (kind,count,field,e) in [
        (0,65536,"x",field_operand(65536,"x",at).unwrap_err()),
        (0,usize::MAX,"α",field_operand(usize::MAX,"α",at).unwrap_err()),
        (1,4294967296,"",members(4294967296,at).unwrap_err()),
        (1,usize::MAX,"",members(usize::MAX,at).unwrap_err()),
        (2,65536,"",arguments(65536,at).unwrap_err()),
        (2,usize::MAX,"",arguments(usize::MAX,at).unwrap_err()),
        (3,65535,"",next_local(&mut locals,at).unwrap_err()),
        (4,1,"",sort_direction(&[invalid],&callback).unwrap_err()),
    ] {
        assert_eq!(e.span,at);
        println!("limit\\t{kind}\\t{count}\\t{field}\\t{}\\t{}",e.id,e.message);
    }
    assert_eq!(locals,65535);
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
    for (kind,count,field) in [(0,65536,"x"),(0,u64::MAX,"α"),(1,4294967296,""),(1,u64::MAX,""),
                               (2,65536,""),(2,u64::MAX,""),(3,65535,""),(4,1,"")] {
        let mut dst=[0;256];
        let n=cl_ffi::cl_expr_limit_message(kind,count,field.as_bytes(),&mut dst).unwrap();
        let id=if kind==4 {"lower-sort-direction"} else {"lower-operand-limit"};
        let text=std::str::from_utf8(&dst[..n as usize]).unwrap();
        println!("limit\\t{kind}\\t{count}\\t{field}\\t{id}\\t{text}");
    }
    for kind in 1..=4 {
        assert_eq!(cl_ffi::cl_expr_checked_target(kind,1,2).unwrap(),1);
        assert_eq!(cl_ffi::cl_expr_checked_target(kind,u64::MAX,2).unwrap(),u64::from(kind)<<32);
    }
    assert_eq!(cl_ffi::cl_compiler_identity().unwrap(),contract_lower::compiler_identity());
    let names=["a","aa","ab"];
    for call in ["a","aa","ab","ba",""] {
        assert_eq!(cl_ffi::cl_expr_eval_named(b"aaaab",&[1,3,5],call.as_bytes()).unwrap(),names.contains(&call));
    }
    assert_eq!(cl_ffi::cl_expr_visit(false,true,1).unwrap(),3);
    assert_eq!(cl_ffi::cl_expr_visit(true,false,0).unwrap(),0);
    assert_eq!(cl_ffi::cl_expr_template_part(1,false).unwrap(),3);
    assert_eq!(cl_ffi::cl_expr_ternary_step(6,true,true,false).unwrap(),8);
    assert_eq!(cl_ffi::cl_expr_ternary_step(2,false,false,true).unwrap(),11);
    assert_eq!(cl_ffi::cl_expr_call_result(6,2,1,true).unwrap(),2);
    assert_eq!(cl_ffi::cl_expr_call_kind(b"path",1,true,false,false,0).unwrap(),6);
    assert_eq!(cl_ffi::cl_expr_sort_direction(1,b"desc").unwrap(),1);
    assert!(cl_ffi::cl_expr_activity(b"startActivity").unwrap());
    let mut events=[0;9];
    assert_eq!(cl_ffi::cl_expr_send_plan(2,1,true,&mut events).unwrap(),8);
    assert_eq!(events[7],0x600000003);
    let mut descriptor=[0;32];
    let length=cl_ffi::cl_expr_activity_descriptor(&[4,21,3],&mut descriptor).unwrap();
    assert_eq!(&descriptor[..length as usize],b"4,21,3");
    assert_eq!(cl_ffi::cl_expr_observe_record(b"observe").unwrap(),1);
    assert_eq!(cl_ffi::cl_expr_command_target(b"setLocale",b"").unwrap(),3);
    assert_eq!(cl_ffi::cl_expr_receiver(2,0).unwrap(),7);
    assert_eq!(cl_ffi::cl_expressions_local_write(b"local/x",&[9,0,7],&[9],u32::MAX).unwrap(),1);
    assert_eq!(cl_ffi::cl_expressions_slot_named(&[19],&[14],true,0).unwrap(),14);
    let mut targets=[0;1];
    assert_eq!(cl_ffi::cl_expressions_canvas_targets(&[1,1,7,23],1,1,&mut targets).unwrap(),1);
    assert_eq!(targets,[23]);
    assert!(cl_ffi::cl_expr_reads_write(&[1,2,3,4],&[1,2,3,4]).unwrap());
    assert_eq!(cl_ffi::cl_expr_write_scan(&[1,2,3,4],&[0,1,4,0],&[1,2,3,4],1).unwrap(),1);
    assert_eq!(cl_ffi::cl_expr_assign_step(1,false,true).unwrap(),3);
    assert_eq!(cl_ffi::cl_expr_branch(true,1).unwrap(),3);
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

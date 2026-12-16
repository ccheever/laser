use exact_plan::{BindingKind,Opcode,bytecode::instructions};
use exact_kernel_style::PropId;
pub fn cases(){
    let property=PropId::NativeViewModuleName as u16;
    use exact_plan::{builder::PlanBuilder,asm::Asm,BindingsRow};
    let mut builder=PlanBuilder::new(0,1);
    let mut asm=Asm::new();
    let tag=builder.str("book-card");
    asm.str(tag);
    let expr=builder.code(asm);
    let root=builder.node(exact_kernel_style::NodeType::View as u8,None,None,0,
        &[BindingsRow{kind:BindingKind::Prop,id:property,expr,written:true}],&[],None);
    let plan=builder.finish().unwrap();
    let found=super::views::placed(&plan);
    assert_eq!(found.into_iter().collect::<Vec<_>>(),["book-card"]);
    let binding=plan.binding(plan.node(root).bindings.iter().next().unwrap());
    println!("{}",serde_json::json!([binding.kind as u8,binding.id,plan.code(binding.expr),tag.0]));
    for kind in [BindingKind::Prop,BindingKind::Style] {
        for id in [property,property-1,property+1] {
            for body in [
                vec![],vec![2,0,0,0,0,40],vec![2,1,2,3,4,40],vec![2,255,255,255,255,40],
                vec![2,1,2,3,4],vec![2,1,2,3,4,39],vec![1,1,2,3,4,40],
                vec![2,1,2,3,4,40,40],vec![2,1,2,3,4,40,255],
            ] {
                let found=if kind!=BindingKind::Prop || id!=property { -1 }
                    else { match instructions(&body).collect::<Result<Vec<_>,_>>().as_deref() {
                        Ok([value,end]) if value.op==Opcode::Str && end.op==Opcode::Return=>value.args[0] as i64,
                        _=> -1,
                    }};
                println!("{}",serde_json::json!([kind as u8,id,body,found]));
            }
        }
    }
}

// Call the installed functions themselves. An adapter that invokes K
// for its trace but returns the Rust answer fails the second call.
#[test]
fn installed_answers(){
    let mut discarded=Vec::new();
    let mut check=|op,f:&dyn Fn()->bool|{
        let normal=f();
        cl_ffi::change_answer(Some(op));
        let changed=f();
        assert!(cl_ffi::changed_calls()>0,"missing installed operation {op}");
        cl_ffi::change_answer(None);
        if normal==changed{discarded.push(op)}
    };
    let node=leaf("input");
    let attr=a("box-shadow",text("none"));
    check(0,&||accessory("").is_some());
    check(1,&||crate::cells::sectioned(&[leaf("section")]));
    check(2,&||crate::cells::rows("list",&[],&[],false));
    check(3,&||crate::cells::rows("list",&[],&[],true));
    check(4,&||crate::row_look::look(&attr));
    check(5,&||crate::row_look::yielded(&el("row",vec![a("-exact-row-look",text("platform"))],vec![])).is_some());
    check(6,&||crate::disabled_look::styled(&[a("disabled",ident("x")),a("color",ident("x"))]));
    check(8,&||column_row("column",&[]));
    check(9,&||inputs::input_type(&node).is_some());
    check(10,&||switch(&node));
    check(11,&||hidden(&node));
    check(12,&||text_field(&node));
    check(15,&||margins_said(&[]));
    check(22,&||actions::said(&[]).is_some());
    check(23,&||action_cell(None,&[]));
    check(29,&||cell_lines(&[]));
    check(30,&||text_stack(None,&[]));
    check(31,&||standard(None,&[]));
    check(32,&||one_line(&node));
    check(33,&||stacks(&node));
    check(36,&||sized(&node));
    check(37,&||grows(&node));
    check(42,&||row_separator(&[]));
    check(44,&||covers_viewport(&[]));
    check(45,&||split(&[a("ua:color",text("red"))]).1.is_some());
    check(46,&||unsheet(&[el("row",vec![a("ua:color",text("red"))],vec![])]).is_some());
    check(49,&||declaration_arms(&Expanded{owners:vec![Owner::Arm{tag:5,arm:1}],..Expanded::default()}).contains(&(5,1)));
    check(56,&||messages::text_label(&[]));
    check(57,&||folds(&node,&HashSet::new()));
    check(62,&||shadow::keeps(&attr,false));
    check(63,&||shadow::keeps(&attr,true));
    check(64,&||shadow::is_shadow(&attr));
    check(65,&||shadow::moves_to_card(&attr));
    assert!(discarded.is_empty(),"discarded K replies {discarded:?}");
    crate::group_bridge::check_replies();
}

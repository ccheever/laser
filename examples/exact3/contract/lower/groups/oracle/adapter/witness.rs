// Compile the same calls inside the original and the installed grouped
// modules. Observe materialized values (including in-place edits).
use crate::{cells,disabled_look,row_look};

pub(crate) fn answer(op:u32)->String {
    macro_rules! show { ($e:expr) => {format!("{:?}",$e)}; }
    let t=leaf("text");
    let node=leaf("input");
    let attr=a("box-shadow",text("none"));
    let list=[a("listStyle",text("inset-grouped"))];
    let face=el("button",vec![],vec![t.clone()]);
    let col=el("column",vec![],vec![t.clone(),t.clone()]);
    let class=ClassRows{rows:&|_|Ok(None),without_inherited:&|_|None,cx:None};
    match op {
        0=>show!(accessory("")),
        1=>show!(cells::sectioned(&[leaf("section")])),
        2|3=>show!(cells::rows("list",&[],&[],op==3)),
        4=>show!(row_look::look(&attr)),
        5=>show!(row_look::yielded(&el("row",vec![a(row_look::ROW_LOOK,text("platform")),attr],vec![]))),
        6=>show!(disabled_look::styled(&[a("disabled",ident("x")),a("color",ident("x"))])),
        7=>{
            let mut names=vec![];
            disabled_look::free_reads(&ident("x"),&mut vec![],&mut names);
            show!(names)
        }
        8=>show!(column_row("column",&[])),
        9=>show!(inputs::input_type(&el("input",vec![a("type",text("ZIP"))],vec![]))),
        10=>show!(switch(&node)),
        11=>show!(hidden(&node)),
        12=>show!(text_field(&node)),
        13=>show!(field_kind(&node)),
        14=>show!(field_beside_label(&[t,node])),
        15=>show!(margins_said(&[])),
        16|17=>show!(native_row(at(),op==17)),
        18|19=>{
            let mut rows=vec![a("margin-left",text("1px"))];
            native_rows(&mut rows,op==19);
            show!(rows)
        }
        20=>show!(title_button(None,&[face])),
        21=>show!(title_face(&face)),
        22=>show!(actions::said(&[a(actions::ACTION_MARK,Expr::Bool(true,at()))])),
        23=>show!(action_cell(None,&[])),
        24=>show!(disclosure(None,&icon("sf/chevron.right"))),
        25..=28=>show!(actions::mark(op>=27,(op-25)%2!=0,at())),
        29=>show!(cell_lines(&[])),
        30=>show!(text_stack(None,&[])),
        31=>show!(standard(None,&[])),
        32=>show!(one_line(&node)),
        33=>show!(stacks(&node)),
        34=>show!(stray_label(&leaf("header")).map(|s|(s.tag,s.span,s.flow))),
        35=>show!(cell::text_lines(&[t])),
        36=>show!(sized(&node)),
        37=>show!(grows(&node)),
        38..=41=>{
            let nodes=vec![col,t];
            let counts=[(Count::Known(0),Count::Known(1)),(Count::Known(1),Count::Known(2))];
            show!(value::boxed(&nodes,nodes.clone(),&counts,op>=40,op%2!=0,ident("grow"),at()))
        }
        42=>show!(row_separator(&[])),
        43=>show!(button_context(&[a(BUTTON_CONTEXT,text("primary"))])),
        44=>show!(covers_viewport(&[])),
        45=>show!(split(&[a("ua:color",text("blue"))])),
        46=>show!(unsheet(&[el("row",vec![a("ua:color",text("blue"))],vec![])])),
        47=>show!(style("list",&list)),
        48=>show!(grouped_choice(&list,&[],&[])),
        49=>{
            let ex=Expanded{owners:vec![Owner::Arm{tag:7,arm:1}],..Expanded::default()};
            show!(declaration_arms(&ex))
        }
        50=>show!(stack_lines(&[t.clone(),t],&[])),
        51=>show!(stack_of_lines(&col,vec![attr])),
        52=>show!(lines::subtitle(&col,ident("pad"))),
        54=>show!(messages::label("header",&[])),
        55=>show!(messages::stray_message(&Stray{tag:"footer".into(),span:at(),flow:Some("if")})),
        56=>show!(messages::text_label(&[])),
        57=>show!(folds(&node,&HashSet::new())),
        58=>{
            let word=|s:&str|{
                let mut n=leaf("text");
                if let Node::Element{positional,..}=&mut n{positional.push(text(s))}
                n
            };
            let label=el("header",vec![],vec![branch(vec![word("yes")],vec![word("no")])]);
            show!(messages::fold_label(&label,&HashSet::new()))
        }
        59=>show!(shadow::part(&[a("$grouped-shadow-card",text(""))])),
        60|61=>show!(shadow::mark(op==61,at())),
        62|63=>show!(shadow::keeps(&attr,op==63)),
        64=>show!(shadow::is_shadow(&attr)),
        65=>show!(shadow::moves_to_card(&attr)),
        66|67=>{
            let mut rows=vec![attr,a("color",text("blue"))];
            shadow::class_rows(&mut rows,op==67);
            show!(rows)
        }
        68=>show!(shadow::card(&[attr],&[])),
        69|70=>show!(shadow::transition(&a("transition",text("opacity 2s, box-shadow 1s")),op==70)),
        71=>{
            let frames=std::collections::BTreeMap::from([("shade".into(),vec![exact_motion::Property::BoxShadow])]);
            show!(shadow::check_animations(&[a("animation",text("shade 1s"))],&frames))
        }
        72=>show!(over(&node,&mut |_|Ok(leaf("changed")))),
        73=>show!(cell::column(&col,&[],class)),
        74|75=>show!(list_rows("plain",at(),op==75,&[])),
        76=>show!(side_rows(&[],&[],at())),
        77=>show!(crate::asserts::probe_sides(&[a("color",text("red"))],at(),REFERENCE)),
        78..=81=>show!(row(&el("row",vec![],vec![t]),op>=80,op%2!=0,class)),
        82..=85=>{
            let n=el("section",vec![],vec![el("row",vec![],vec![t])]);
            show!(sections("inset-grouped",&[n],class,&HashSet::new()))
        }
        86=>show!(symbol(None,&icon("info"))),
        _=>unreachable!("missing operation {op}"),
    }
}

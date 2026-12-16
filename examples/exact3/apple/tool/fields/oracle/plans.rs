use exact_apple_tool::{root,selection::{native,literal_string}};
use exact_schema::{NodeType,PropId};
use serde_json::json;
mod views;
include!("private.inc");
include!("plan_tests.inc");

fn observe(plan: &exact_plan::Plan)->bool {
    let v=views::project(plan);
    let tabs:Vec<_>=plan.routes.iter().map(|r|u8::from(r.tab)).collect();
    let hints=exact_apple_tool::selection::native_hints(plan);
    let kinds=["Range","Image","Svg"].map(|k| native(plan,k));
    let blur=exact_core_link::plan_uses_foreground_blur(plan);
    let press=press_haptics(plan);
    println!("{}",json!(["plan",v.nodes,v.bindings,v.derives,&*plan.code,v.spans,v.text,tabs,
        v.events,blur,press,hints,kinds,field_submit(plan),field_completion(plan)]));
    hints
}
fn main() {
    assert_eq!(views::checked_len(u32::MAX as usize),u32::MAX);
    assert!(std::panic::catch_unwind(||views::checked_len(u32::MAX as usize+1)).is_err());
    field_fixture_compiles_and_selects_hints();
    focus_plans();
    let old=std::panic::take_hook();
    std::panic::set_hook(Box::new(|_|{}));
    for plist in ["<plist/>","ExactFieldSubmit","ExactTestIdentifiers","ExactDialogFeatures","ExactAuthoredInert"] {
        let ok=std::panic::catch_unwind(||check_plist(plist)).is_ok();
        println!("{}",json!(["queue","plist",plist,ok]));
    }
    for symbols in ["","exact_clock_shown_field_edit_queued","exact_images_clock_shown_field_edit_queued",
                    "exact_clock_shown_field_edit_queued\nexact_images_clock_shown_field_edit_queued"] {
        let ok=std::panic::catch_unwind(||check_links(symbols)).is_ok();
        println!("{}",json!(["queue","links",symbols,ok]));
    }
    std::panic::set_hook(old);
    text_content_edges_select_the_native_catalogue_only_on_the_text();
    padding_alone_selects_the_native_field_insets();
    the_queue_question_immediately_follows_the_take_entry();
    for (submit,clock,two) in [(false,false,false),(true,true,false),(true,false,true),(true,false,false)] {
        for labels in [1,8] {
            let fixture=completion_source(labels,submit,clock,two);
            observe(&contract::compile(&fixture).unwrap());
        }
    }
    observe(&contract::compile(include_str!("completed.contract")).unwrap());
    observe(&contract::compile(include_str!("field_submit.contract")).unwrap());
    let fixture=include_str!("field_lifetime.contract").replacen(
        "    submitted = value","    submitted = submitted + \"[\" + value + \"]\"",1);
    for text in [fixture.clone(),fixture.replacen(" submit=submit","",1)] {
        observe(&contract::compile(&text).unwrap());
    }
    for (name,control,selected) in SLIDERS {
        let source=format!("component App:\n  state level = 4\n  view:\n    {control}\n");
        let plan=contract::compile(&source).unwrap();
        observe(&plan);
        let range=slider(&plan,false,false);
        assert_eq!(range,*selected);
        let select=select_control(&plan,false,false);
        let (rows,pool)=views::display(&plan);
        let mut swift=String::new();
        hooks::emit(select,&mut swift);
        println!("{}",json!(["slider",name,rows,pool,select,swift]));
    }
}

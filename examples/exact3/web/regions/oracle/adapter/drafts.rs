let exact=!url.contains('?') && plan.str(plan.routes[index].pattern)==url;
let kind=match &cold {None=>0,Some(js) if js.is_empty()=>1,_=>2};
let decision=regions_k::web_region_draft(!stack_views.is_empty(),dynamic_url,!plan.query_params.is_empty(),
    needs_entry,literal_build,document.own_selection,press,exact,kind).unwrap();
let script=match decision {
    0=>continue,
    1|4=>None,
    2=>Some(super::scalar_cold_script(&selected_plan,timers,document,press,cold.as_deref().unwrap())),
    3=>Some(emit_dynamic(dynamic_url)?),
    5=>return Err(format!("{file} was projected for its route alone, but keeps its activation")),
    6=>return Err("The document needs the full route entry".into()),
    7=>return Err(format!("A cold activation must keep the navigation door on route {name}")),
    _=>unreachable!()
};
if decision==4 {

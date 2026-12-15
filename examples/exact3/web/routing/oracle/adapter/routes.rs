pub(crate) fn select_template(rest: &str, choice: &str, selected: bool) -> String {
    k::write("select",rest.len(),|dst| k::web_routing_select(rest.as_bytes(),choice.as_bytes(),selected as u8,dst)).unwrap()
}

fn checked_route_hooks(script: String, hooks: &[(&str,&str)]) -> Result<String,String> {
    hooks.iter().try_fold(script, |s,&(key,value)|
        k::write("hook",s.len()+value.len(),|dst| k::web_routing_hook(s.as_bytes(),key.as_bytes(),value.as_bytes(),dst))
            .map_err(|_|format!("event attachment needs exactly one {key:?} hook; restore the DOM attachment seam")))
}

pub(crate) fn session_template() -> Result<String,String> {
    k::write("template",22000,k::web_routing_template).map_err(|_|"session template".to_owned())
}

pub(crate) fn development(plan:&Plan)->String {
    k::write("development",2048,|dst| k::web_routing_dev(expanded(plan) as u8,dst)).unwrap()
}

pub(crate) fn pane_attr(plan:&Plan,site:usize,covered:&str)->String {
    let inert=crate::projection::props::has_prop(plan,site,exact_kernel_style::PropId::Inert);
    k::write("pane",covered.len()+64,|dst| k::web_routing_pane(inert as u8,covered.as_bytes(),dst)).unwrap()
}

pub(crate) fn call(plan:&Plan,f:exact_plan::Stdlib,stack:&mut Vec<String>)->Result<String,String>{
    use exact_plan::Stdlib::*;
    let op=match f {
        EncodeRouteSegment=>{plan.facts.route_encode.set(true);0},
        Select=>1,Back=>2,Stack=>3,Top=>4,SearchParam=>5,
        Push=>6,Replace=>7,Go=>8,Open=>9,Reset=>10,Fragment=>11,
        _=>return Err(format!("route {f:?} standard function"))
    };
    let mut pop=||stack.pop().ok_or_else(||"route argument".to_owned());
    let last=pop()?;
    let (a,b)=if matches!(op,1|5..=10){(pop()?,last)}else{(last,String::new())};
    Ok(k::write("call",a.len()+b.len()+512,|dst|k::web_routing_call(op,a.as_bytes(),b.as_bytes(),dst)).unwrap())
}

fn parameter_prelude(plan:&Plan,#[cfg(test)] comparisons:&std::cell::Cell<usize>)->String {
    let mut text=String::new();
    let mut ends=Vec::new();
    for item in &plan.routes {
        text.push_str(plan.str(item.pattern));
        ends.push(text.len() as u32);
    }
    let mut rows=vec![0;3*text.len()];
    let mut checks=[0];
    let n=k::web_routing_names(text.as_bytes(),&ends,u32::MAX,&mut rows,&mut checks).unwrap();
    #[cfg(test)]
    comparisons.set(comparisons.get()+checks[0] as usize);
    let names=rows[..3*usize::try_from(n).unwrap()].chunks_exact(3)
        .map(|r| &text[r[0] as usize..][..r[1] as usize]).collect::<Vec<_>>();
    let routes=plan.routes.iter().map(|r|url_row(plan,&r)).collect();
    emit_url_rows(plan,routes,&names,plan.routes.iter().any(|r|r.notfound))
}

pub(crate) fn is_path_href(raw:&str)->bool {
    k::web_routing_path(raw.as_bytes()).unwrap()==1
}
pub(crate) fn href(plan:&Plan,raw:&str)->Result<String,String>{
    let mut meta=[0;2];
    let base=k::write("href",raw.len(),|dst| k::web_routing_href(raw.as_bytes(),plan.router.is_some() as u8,&mut meta,dst))
        .map_err(|_| "Unsafe href".to_owned())?;
    let mut result=match meta[0] {
        0=>base,1=>exact_location::url::canonical(&base),2=>address(plan,&base)?,_=>unreachable!()
    };
    result.push_str(&raw[meta[1] as usize..]);
    Ok(result)
}

fn navigation_helpers(plan:&Plan,scroll:bool,deferred:bool,startup:bool,fragments:bool,literal_regions:bool)->Result<String,String>{
    let authored=plan.handlers.iter().any(|h|h.event==exact_plan::EventKind::Navigate);
    let bound=plan.bindings.iter().any(|b|b.kind==exact_plan::BindingKind::Prop&&b.id==exact_kernel_style::PropId::Href as u16);
    let needs=plan.facts.route_href.get();
    let flags=[scroll,deferred,startup,fragments,literal_regions,authored,
        authored&&crate::active::events::hover(plan),plan.facts.tx_split,deferred&&crate::regions::redirects(plan),
        needs,bound].into_iter().rev().fold(0,|n,b|n*2+b as u32);
    let href=if needs||plan.facts.tx_split&&bound {href_helper(plan)?}else{String::new()};
    k::write("navigation",href.len()+2048,|dst| k::web_routing_navigation(flags,href.as_bytes(),crate::tx_opt::TX_NAV_HANDLER.as_bytes(),dst))
        .map_err(|_|"route link templates".into())
}

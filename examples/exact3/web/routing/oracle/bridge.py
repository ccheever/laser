"""Replace just the routing-owned portions of the page and location drivers."""
from pathlib import Path

def script(body):
    start=body.index("    if plan.route_params.is_empty()")
    end=body.index("        location_table(plan",start)
    body=body[:start]+'''    if k::web_routing_address(plan.route_params.len() as u32,plan.redirects.len() as u32,
        plan.routes.iter().any(|r|r.tab) as u32).unwrap()==0 {
'''+body[end:]
    start=body.index('            let end = "})();</script>";',body.index('pub(crate) fn script('))
    end=body.index('        if input(plan)',start)
    body=body[:start]+'''            script=k::write("modal",script.len()+split::MODAL_ESCAPE_JS.len(),|dst|
                k::web_routing_splice(script.as_bytes(),split::MODAL_ESCAPE_JS.as_bytes(),0,dst)).unwrap();
        }
'''+body[end:]
    start=body.index('            script = format!("{body}{helpers}{end}");')
    end=body.index('        }\n        page.activation',start)
    body=body[:start]+'''            script=k::write("splice",script.len()+helpers.len(),|dst|
                k::web_routing_splice(script.as_bytes(),helpers.as_bytes(),1,dst)).map_err(|_|"route script wrapper")?;
'''+body[end:]
    start=body.index('    let mut js = format!(',body.index('pub(crate) fn script('))
    end=body.index('    let runtime = crate::head::simple_patch',start)
    body=body[:start]+Path('oracle/adapter/script.rs').read_text()+body[end:]
    start=body.index('    js.push_str("const view=()=>");')
    end=body.index('    page.activation = crate::expr::script',start)
    return body[:start]+'''    let js=k::write("view",js.len()+view.len()+160,|dst|
        k::web_routing_view(js.as_bytes(),view.as_bytes(),dst)).unwrap();
'''+body[end:]

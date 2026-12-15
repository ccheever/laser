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

def tables(body):
    start=body.index('                if raw.is_empty()')
    end=body.index('\n            })',start)
    body=body[:start]+'''                route_fields(0,raw).into_iter().map(|[a,b,_]|&raw[a..b]).collect()'''+body[end:]
    start=body.index('                plan.str(rd.param_map)')
    end=body.index('\n            })',start)
    body=body[:start]+'''                let raw=plan.str(rd.param_map);
                route_fields(1,raw).into_iter().map(|[a,b,i]|(&raw[a..i],&raw[i+1..b])).collect()'''+body[end:]
    start=body.index('    let parts: Vec<_> = if r.notfound')
    end=body.index('    let mut row = json!',start)
    body=body[:start]+'''    let spans=route_fields(2+r.notfound as u32,pattern);
    let parts:Vec<_>=spans.iter().map(|&[a,b,_]|&pattern[a..b]).collect();
    let spell:Vec<String>=spans.iter().map(|&[a,b,literal]|{
        let p=&pattern[a..b];
        if literal==0 {p.to_owned()}else{exact_location::url::canonical(&format!("/{p}"))[1..].into()}
    }).collect();
'''+body[end:]
    start=body.index('    let parameters = |r: &RoutesRow|')
    end=body.index('    let kinds = scroll_kinds(plan);',start)
    return body[:start]+'''    let (table,index)=route_table_facts(plan);
    let parameterized=table&1!=0;
    let fallback=table&2!=0;
    let redo=table&128!=0;
    let ops=route_operations(plan);
    let [back,replace,select,reset,authored_shorten,saved_router,router_store]=
        [1,2,4,8,16,32,64].map(|bit|ops&bit!=0);
'''+body[end:]+Path('oracle/adapter/tables.rs').read_text()

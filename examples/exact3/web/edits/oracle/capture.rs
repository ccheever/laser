// Additional test module in a scratch copy. All production bodies stay verbatim.
use super::*;
use serde_json::json;

#[test]
fn web_edits_capture() {
    let plan = contract::compile("component App\n  view\n    text \"A\" opacity=1\n").unwrap();
    let wp = WebPlan::new(&plan);
    let binding = plan.bindings.iter().next().unwrap();
    let mut rows = Vec::new();
    for &(_,key,prop) in contract_lower::dataset::PAINT_PARTS {
        let name = format!("data-{key}");
        let values: &[&str] = match prop {
            "transition" => &["box-shadow 1s ease","opacity 1s","", "<"],
            "box-shadow" => &["0 2px 3px #333","none","bad","0 1px red\n"],
            "background-color" => &["#12abEF","#FF0022ff","#eeee","#12345z","a123456"],
            "backdrop-filter" => &["blur(0px)","blur(.25px)","blur(64px)","blur(65px)","blur(1.px)","blur(.px)","blur(2%)","blur(axpx)"],
            _ => &["0","001px","65535","65536","px","1.2","-1",""],
        };
        for value in values {
            wp.facts.part_rules.borrow_mut().clear();
            let result=crate::projection::props::part_rule(&wp,&name,value);
            let rules=wp.facts.part_rules.borrow();
            let parsed=match prop {
                "transition" => exact_motion::Transitions::parse(value).is_ok_and(|t| matches!(t.0.as_slice(),[item] if item.property==exact_motion::TransitionProperty::Property(exact_motion::Property::BoxShadow) && matches!(item.timing,exact_motion::TimingFunction::Easing(_)))),
                "box-shadow" => exact_kernel_style::style::BoxShadows::check(value).is_ok(),
                _=>false,
            };
            rows.push(json!(["rule",name,value,parsed,result.err(),&*rules]));
        }
    }
    for (prop,text) in [("scrollbar-color","auto"),("scrollbar-color","  auto  "),("scrollbar-color","red blue"),("scrollbar-color","rgb(1, 2, 3) #111"),("scrollbar-color","red"),("scrollbar-color","red blue green"),("color","#abcdef"),("background-color","light-dark(red,blue)")] {
        let mut census=Census::default();
        let result=crate::projection::props::surface_paint(&wp,&mut census,0,binding,prop,text);
        let mut leaves=Vec::new();
        let color=BindingsRow{kind:BindingKind::Style,id:StyleId::TextColor as u16,..binding};
        for part in contract_lower::part_colors::components(prop,text).unwrap_or_default() {
            let (decl,_)=crate::mode::leaf(&wp,&color,&Value::str(part),&crate::mode::control_tuples(&wp,exact_plan::NodesId(0)),&mut Census::default()).unwrap();
            leaves.push(json!([part,decl.text,decl.paired]));
        }
        rows.push(json!(["surface",prop,text,leaves,result.err(),census.control_paint.get(&0),census.paired_paint]));
    }
    for text in ["","#","red","transparent","#abc","#eefff0","rgb(1,2,3)","hsl(50 20% 50%)","redblue","light-dark(red,#333)","light-dark(rgb(1,2,3),blue)","light-dark(red,unknown)","light-dark(red)","light-dark(,)","currentColor","lab(50 20 30)","  light-dark(red,blue)  "] {
        rows.push(json!(["literal",text,literal_color(text)]));
    }
    let mut ids=Vec::new();
    for id in 0..=256 {
        let row=BindingsRow{kind:BindingKind::Style,id,written:true,..binding};
        if eligible(&row) {ids.push(id);}
    }
    rows.push(json!(["eligible",ids]));
    for change in 0..=12 {
        let mut site=json!({"file":"app.contract","site":{"source":{"start":4,"end":12}},
            "origins":{"omitted":{"text_color":{"record":{
                "applying":{"file":"app.contract","start":4,"end":12},
                "declaration":{"file":"app.forma"},"alias":{"file":"app.forma"},
                "dial":"accent","token":"t"
            }}}}});
        let record=&mut site["origins"]["omitted"]["text_color"]["record"];
        match change {
            1=>record["applying"]["start"]=3.into(),
            2=>record["applying"]["end"]=13.into(),
            3=>record["applying"]["file"]="another".into(),
            4=>record["declaration"]["file"]="other".into(),
            5=>record["alias"]["file"]="other".into(),
            6=>record["token"]=Json::Null,
            7=>record["dial"]=Json::Null,
            8=>record["applying"]["start"]=Json::Null,
            9=>site["file"]="else".into(),
            10=>site["selections"]=Json::Null,
            11=>site["site"]["source"]["end"]=Json::Null,
            12=>site["origins"]=Json::Null,
            _=>{}
        }
        rows.push(json!(["direct",site,direct_omitted_color(&site)]));
    }
    let path=std::env::var("WEB_CAPTURE").unwrap();
    std::fs::write(path,serde_json::to_string(&rows).unwrap()).unwrap();
}

fn sample_persist() {
    use crate::web_persist as persist;
    use serde_json::json;
    let test=include_str!("../tests/static_data_pages.rs");
    let source=test.split_once("&persist_app,\n        \"app.contract\",\n        r#\"").unwrap().1.split_once("\"#,").unwrap().0;
    let bounded=source.replace("string[]","string[7]");
    let variants=source.replace("  action toggle:", r#"  state mode: enum<"idle", "busy"> = "idle" persist
  action toggle:"#);
    for source in [source,&bounded,&variants] {
    let raw=contract::compile(source).unwrap();
    let plan=Plan::new(&raw);
    let census=crate::census::Census::default();
    let reached:Vec<u32>=(0..plan.slots.len() as u32).rev().collect();
    let slots=persist::eligible_slots(&plan,&census,&reached);
    let mut flags=vec![persist::has_persisted_slots(&plan) as u8];
    flags.extend(reached.iter().enumerate().map(|(i,id)|slots.contains(&(i,*id)) as u8));
    Input::persisted(&plan,&census,&reached).record("persist_slots",&flags);
    for settings in [None,Some(json!({"darkMode":{}})),Some(json!({"tags":{"from":[{"key":"old<","path":["a","b"]},{"key":"legacy"}]}}))] {
        let manifest=settings.map_or(json!({}),|s|json!({"app":{"id":"abc.def"},"web_settings":{"version":12,"slots":s}}));
        let read=persist::Settings::read(&manifest,&plan).unwrap();
        let mut expected=vec![0];
        expected.extend(persist::runtime(&plan,&slots,read.as_ref()).unwrap().as_bytes());
        Input::persist(&plan,&slots,read.as_ref()).record("persist_emit",&expected);
    }
    for (ns,name,key) in [("","tags","good"),("x/","tags",""),("a","bad",""),("A_1-z","tags",""),("ok","tags","exact:settings:"),("b","darkMode","key"),("b","","")] {
        let mut input=Input::default();
        input.text(ns);
        input.m.push(plan.slots.len() as u32);
        for s in &plan.slots {
            input.m.push(s.persist as u32|((s.owner.is_some() as u32)<<1));
            input.text(plan.str(s.name));
        }
        let mut map=json!({});
        if !name.is_empty() {
            map[name]=json!({"from":[{"key":key}]});
            input.text(name);input.m.push(1);input.text(key);
        }
        let manifest=json!({"web_settings":{"namespace":ns,"version":1,"slots":map}});
        input.record("settings_read",persist::Settings::read(&manifest,&plan).err().unwrap_or_default().as_bytes());
    }
}
}

#[test]
fn measure_host_style() {
    use serde_json::json;
    let mut rows = Vec::new();
    for (case, read) in [Read::Site, Read::Unsupported, Read::Closed, Read::Recovery,
                         Read::MissingNumber, Read::MissingKeys].into_iter().enumerate() {
        let app = App::new("measure");
        let mut running = staged(&app.0, read);
        let prior = running.held["test"].journal.len();
        let sent = running.sent;
        let response = change_held_style(&mut running);
        let reply = match response {
            Said::Edited { diff, .. } => json!(["ok",diff]),
            other => {
                let d = diagnostic(other);
                json!([d.id,d.message,d.fixes[0].title])
            }
        };
        rows.push(json!(["staged",case,running.held["test"].journal.len()-prior,
            running.sent-sent,reply,app.source()]));
    }
    for refuse in [false,true] {
        let app = App::new("measure-plain");
        let mut running = plain_save(&app,refuse);
        running.record("test",serde_json::to_value(Record::Open("/kept".into())).unwrap()).unwrap();
        let prior = running.held["test"].journal.len();
        let error = running.edit_style("test",Some("sample".into()),"padding".into(),
            "16".into(),None,None).unwrap_err();
        let held = &running.held["test"];
        rows.push(json!(["plain",refuse,held.journal.len()-prior,held.unrestored.is_some(),
            error.message.replace(app.0.canonicalize().unwrap().to_str().unwrap(),"<app>").replace(app.0.to_str().unwrap(),"<app>"),app.source()]));
    }
    fs::write(std::env::var("SES_STYLE_OUT").unwrap(),serde_json::to_vec_pretty(&rows).unwrap()).unwrap();
}

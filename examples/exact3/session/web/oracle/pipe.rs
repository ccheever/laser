fn drive(root: &Path) {
    use std::fs;
    let app = root.join("app");
    fs::create_dir_all(&app).unwrap();
    fs::write(
        app.join("app.json"),
        r#"{"name":"Edit","app":{"id":"test.edit","name":"Edit"}}"#,
    )
    .unwrap();
    fs::write(
        app.join("app.contract"),
        "component App\n  view\n    text \"A\" testId=\"edit\" opacity=1 color=\"note.ink\"\n",
    )
    .unwrap();
    fs::copy(
        Path::new(env!("RUST_TREE")).join("apps/notes/app.forma"),
        app.join("app.forma"),
    )
    .unwrap();
    let helper = Path::new(env!("SW_ORACLE")).join("pipe.mjs");
    let at = json!({"applied":1,"presented":1});
    let answer = |body: serde_json::Value| json!({"at":at,"result":{"Ok":body}});
    let mut replies = vec![
        json!({"port":65535}),
        answer(json!({"opened":{"Ok":"/"}})),
        answer(json!({"opened":{"Ok":"/"}})),
    ];
    for port in [65534,65534,65534] {
        replies.push(json!({"replayReady":true,"candidate_port":port}));
        replies.push(json!({"replaySettled":true}));
    }
    replies.extend([
        json!({"recoverEdit":true}),
        json!({"at":at,"result":{"Ok":"revisions"},"recoveryPending":true}),
        json!({"error":"retry pending"}),
        json!({"editReloaded":at,"port":65534}),
        json!({"at":at,"url":"/","work":[]}),
    ]);
    let mut captures = vec![];
    for secure in [0, 1, 2] {
        for accepted in [0, 1, 2] {
            for failed in [false, true] {
                let mut msg = answer(json!("revisions"));
                let opt = |n| if n == 0 { json!(null) } else { json!(n == 2) };
                msg["typeCapture"] = json!({"secure":opt(secure),"accepted":opt(accepted)});
                if failed {
                    msg["error"] = json!("late");
                }
                captures.push((secure, accepted, failed));
                replies.push(msg);
            }
        }
    }
    replies.extend([
        answer(json!("revisions")),
        json!({"inputRefusal":"missing","missingInput":true}),
        json!({"inputRefusal":"hidden"}),
        json!({"staleSelection":true}),
        answer(json!("closed")),
        answer(json!("relaunched")),
    ]);
    for i in 0..8 {
        let mut msg = answer(json!({"token_set":"kept"}));
        msg["offer"] = json!(if i == 0 { 9 } else { i + 1 });
        if i != 1 {
            msg["offer_url"] = json!("/");
        }
        if i == 2 {
            msg["result"] = json!({"Ok":"revisions"});
        }
        replies.push(msg);
        replies.push(json!({"editAcknowledged":i!=2,"editAbsent":i==2}));
    }
    replies.push(json!({"at":at,"result":{"Ok":{"style_set":"kept"}},"offer":9,"offer_url":"/"}));
    replies.push(json!({"editAcknowledged":true}));
    replies.push(answer(json!("closed")));
    fs::write(root.join("replies.json"), json!(replies).to_string()).unwrap();
    let mut web = Web::start(&app, root, "web#1", &helper).unwrap();
    let do_record = |host: &mut Web, record: Record| {
        let r = host.send_journaled(record.clone());
        let result = serde_json::to_value(&r.answer).unwrap();
        println!(
            "{}",
            json!(["record", record, result, format!("{:?}", r.disposition)])
        );
    };
    for _ in 0..2 {
        do_record(&mut web, Record::Open("/".into()));
        do_record(&mut web, Record::Build);
    }
    do_record(&mut web, Record::Clock { by_ms: Some(1.0) });
    for case in ["cancel","rollback","adopt"] {
        let replay=web.replay_checkpoint(&mut |_|{
            if case=="adopt"{Ok(())}else{Err(case.to_owned())}
        });
        assert_eq!(replay.is_ok(),case=="adopt","{replay:?}");
        println!("{}",json!(["checkpoint",case,replay,web.build,web.at]));
    }
    do_record(&mut web,Record::Revisions);
    let first=web.ready();
    let second=web.ready();
    let frame=web.position(false).map(|p|(p.at,p.url));
    println!("{}",json!(["recovery",first,second,frame]));
    for (secure, accepted, failed) in captures {
        let mut record = Record::Type {
            test_id: "pin".into(),
            text: "0731".into(),
        };
        if secure == 1 {
            record = Record::Type {
                test_id: "plain".into(),
                text: "meeting notes".into(),
            };
        }
        let r = web.send_journaled(record.clone());
        println!(
            "{}",
            json!([
                "capture",
                secure,
                accepted,
                failed,
                record,
                r.answer,
                format!("{:?}", r.disposition)
            ])
        );
    }
    for record in [
        Record::Type {
            test_id: "missing".into(),
            text: "".into(),
        },
        Record::Press("missing".into()),
        Record::Press("hidden-button".into()),
        Record::Press("stale".into()),
        Record::Revisions,
        Record::Relaunch,
        Record::Build,
    ] {
        do_record(&mut web, record);
    }
    for i in 0..8 {
        let record = Record::SetToken {
            name: "note.ink".into(),
            value: format!("#b91c1{i}"),
            range: None,
        };
        do_record(&mut web, record);
        do_record(&mut web, Record::Build);
    }
    inverses(&mut web,&app);
    let missing = Record::SetStyle {
        test_id:"absent-node".into(),property:"opacity".into(),value:"0.8".to_owned().into(),
    };
    let no_target=web.offer_style(missing,None);
    assert!(no_target.result.is_err());
    println!("{}",json!(["locate",no_target]));
    for stage_ok in [false,true] {
        let mut staged=false;
        let claimed=std::cell::Cell::new(false);
        let checked=exact_session_host::CheckedToken {
            stage:&mut |_,_|{staged=true; if stage_ok {Ok(())} else {Err("stage refused".into())}},
            claim:&||{claimed.set(true);false},
        };
        let answer=web.send_token(Record::SetToken {
            name:"note.ink".into(),value:"#881122".into(),range:None,
        },checked);
        assert!(answer.result.is_err());
        assert!(staged);
        assert_eq!(claimed.get(),stage_ok);
        println!("{}",json!(["superseded",stage_ok,claimed.get(),answer]));
    }
    do_record(&mut web, Record::Close);
    do_record(&mut web, Record::Build);
    assert!(!root.join("web#1").exists());
    // A clean EOF during reload forces exactly one fresh helper.
    let retry = [
        json!({"port":65530}),
        json!({"at":at,"result":{"Ok":"revisions"},"recoveryPending":true}),
        json!({"disconnect":true}),
        json!({"port":65531}),
        json!({"editReloaded":{"applied":4,"presented":2},"port":65532}),
        answer(json!("closed")),
    ];
    fs::write(root.join("replies.json"), json!(retry).to_string()).unwrap();
    let mut restart = Web::start(&app, root, "web#2", &helper).unwrap();
    do_record(&mut restart,Record::Revisions);
    let restored=restart.ready();
    assert!(restored.is_ok(),"{restored:?}");
    println!("{}",json!(["restart",restored,restart.at,restart.leases.last().unwrap().resource()]));
    do_record(&mut restart,Record::Close);
    assert!(!root.join("web#2").exists());
    for line in fs::read_to_string(root.join("requests.jsonl"))
        .unwrap()
        .lines()
    {
        let wire: serde_json::Value = serde_json::from_str(line).unwrap();
        if ["position","edit_decision","begin_replay","finish_replay","recover_edit","error","reload_edit"].iter().any(|k|wire.get(k).is_some()){
            println!("{}", json!(["command",wire,format!("{line}\n")]));
        }
        println!("{}", json!(["wire", wire]));
    }
}

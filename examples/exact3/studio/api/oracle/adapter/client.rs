use exact_session_api as session;
use exact_studio_api::*;
fn main() {
    assert_eq!(
        serde_json::to_string(&Bounds::DECLARED).unwrap(),
        r#"{"live":4,"refreshes":2}"#,
        "K document projection"
    );
    println!("document passed");
    assert_eq!(serde_json::to_string_pretty(&Bounds::DECLARED).unwrap(), "{\n  \"live\": 4,\n  \"refreshes\": 2\n}", "pretty projection");
    println!("document passed");
    let bounds: Bounds = serde_json::from_str(r#"{"refreshes":2,"extra":false,"live":4}"#).unwrap();
    assert_eq!(bounds, Bounds::DECLARED);
    println!("document passed");
    let request = session::Request {
        seq: 1,
        op: session::Op::Studio {
            op: Op::Input {
                scenario: "λ".into(),
                input: Input::Type {
                    test_id: "x".into(),
                    text: "\n".into(),
                },
            },
            bounds: Some(Bounds::DECLARED),
        },
    };
    let mut data = vec![];
    session::send(&mut data, &request).unwrap();
    assert_eq!(
        session::receive::<session::Request>(&mut &data[..]).unwrap(),
        Some(request)
    );
    println!("roundtrip passed");
    let err = Refused::new(Code::NoHost, "no host", "add host");
    let response = session::Answer::Studio(Err(err.clone()));
    data.clear();
    session::send(&mut data, &response).unwrap();
    assert!(
        matches!(session::receive::<session::Answer>(&mut &data[..]).unwrap(),Some(session::Answer::Studio(Err(e))) if e==err)
    );
    println!("roundtrip passed");
    assert_eq!(
        session::Input::Studio(Op::Read).to_string(),
        "studio \"read\""
    );
    println!("roundtrip passed");
}

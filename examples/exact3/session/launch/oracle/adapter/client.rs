pub fn close(dir: &Path) -> Result<api::Ended, Refused> {
    let client = client::Client::connect(dir);
    let client = match k::ses_close(0, client.is_err(), false).unwrap() {
        1 => client.unwrap(),
        2 => {
            return Err(Refused::new(
                Code::Closed,
                client.err().unwrap().to_string(),
            ))
        }
        _ => unreachable!(),
    };
    let answer = client.call(Op::Close);
    match k::ses_close(
        1,
        answer.is_err(),
        matches!(&answer, Ok(api::Answer::Unsaved { .. })),
    )
    .unwrap()
    {
        3 => Err(answer.err().unwrap()),
        4 => {
            let api::Answer::Unsaved { ended, .. } = answer.unwrap() else {
                unreachable!()
            };
            Ok(ended)
        }
        5 => Ok(api::Ended::default()),
        _ => unreachable!(),
    }
}

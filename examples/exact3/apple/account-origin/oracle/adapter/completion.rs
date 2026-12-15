// Shared between the Apple ABI and the portable result-dependence check.
fn sheet(end: i32) -> SheetEnd {
    match crate::k::ao_sheet(end).unwrap() {
        0 => SheetEnd::Callback,
        1 => SheetEnd::Cancelled,
        _ => SheetEnd::Failed,
    }
}

fn answer_for_host(status: i32, headers: Option<Vec<(String, String)>>, body: Vec<u8>) -> Answer {
    match crate::k::ao_response(status, headers.is_some()).unwrap() {
        0 => Answer::Response {
            status: status as u16,
            headers: headers.unwrap(),
            body,
        },
        1 => Answer::Failed {
            kind: FailureKind::Refused,
            message: header_failure(),
        },
        tag => Answer::Failed {
            kind: match tag {
                2 => FailureKind::Timeout,
                3 => FailureKind::Refused,
                _ => FailureKind::Network,
            },
            message: lossy(&body),
        },
    }
}

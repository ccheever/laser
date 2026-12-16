use crate::ffi::T262Answer;

fn accept(
    rows: &mut [T262Answer],
    index: usize,
    event: u32,
    path: &str,
    text: &str,
    payload: &mut Vec<u8>,
) -> u32 {
    let index = index.try_into().unwrap();
    loop {
        let action = crate::ffi::t262_accept(
            rows,
            index,
            event,
            path.as_bytes(),
            text.as_bytes(),
            payload,
        )
        .unwrap();
        match action {
            4 => {
                let old = payload.len().try_into().unwrap();
                let next = crate::ffi::t262_capacity(old, 1).unwrap() as usize;
                assert!(next > payload.len());
                payload.resize(next, 0);
            }
            5 => unreachable!("invalid worker completion"),
            _ => return action,
        }
    }
}

fn project(r: T262Answer, mut bytes: Vec<u8>) -> State {
    bytes.truncate(r.used as usize);
    let second = bytes.split_off(r.split as usize);
    let first = String::from_utf8(bytes).unwrap();
    match r.state {
        1 => State::Passed,
        2 => State::PassedStrict,
        3 => State::Failed(first),
        4 => State::Refused(first, String::from_utf8(second).unwrap()),
        5 => State::Trapped(first),
        6 => State::TimedOut,
        7 => State::Unsupported(first),
        _ => unreachable!(),
    }
}

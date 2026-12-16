use exact_engine_api::{
    Acknowledgement, Answered, CapabilityInfo, Engine, Event, Kind, Question, Reply as Completion,
    Verdict, Viewport,
};
use exact_session::{
    api::{self, Answer, Code, Op, Refused, Reply, Request},
    client::Client,
};
use serde_json::json;
use std::io::BufReader;
use std::os::unix::net::UnixStream;

fn main() {
    let (a, b) = UnixStream::pair().unwrap();
    let mut client = Client::over(a).unwrap();
    let mut peer = BufReader::new(b);
    let mut sequence = 0;
    let mut emit = |op: u32, answer: u32, actual: u64, checkpoint: &str| {
        sequence += 1;
        let result = match answer {
            13 => Ok(Answer::Verdict(Verdict::Accepted)),
            16 => Ok(Answer::Answered(Answered::Node(None))),
            17 => Ok(Answer::Work(vec![])),
            18 => Ok(Answer::Tickets(vec![42])),
            19 => Ok(Answer::Revision(Ok(None))),
            20 => Ok(Answer::Opened(Ok("/notes/1".into()))),
            21 => Ok(Answer::Url("/".into())),
            23 => Ok(Answer::Turns(vec![])),
            24 => Ok(Answer::Held("Ideas".into())),
            _ => Err(Refused::new(Code::Missed, "not within the bound")),
        };
        let seq = if actual == 1 { sequence } else { actual };
        api::send(
            peer.get_mut(),
            &Reply {
                seq,
                checkpoint: checkpoint.into(),
                result,
            },
        )
        .unwrap();
        let ack = Acknowledgement::new(1, 2, 3);
        let info = CapabilityInfo {
            session: 3,
            generation: 5,
            owner: 11,
            ticket: 1,
            kind: Kind::OneShot,
        };
        let before = client.refusals().len();
        let mut direct = None;
        let outcome = match op {
            6 => format!("{:?}", client.post(Event::Back)),
            7 => format!("{:?}", client.run()),
            8 => format!(
                "{:?}",
                client.sync(Question::Find {
                    test_id: "reference".into()
                })
            ),
            13 => format!(
                "{:?}",
                client.deliver(
                    &info,
                    Completion::Response {
                        status: 200,
                        body: vec![],
                        headers: vec![]
                    }
                )
            ),
            15 => format!("{:?}", client.take_work()),
            16 => format!("{:?}", client.take_cancelled()),
            17 => format!("{:?}", client.take_revision()),
            18 => format!(
                "{:?}",
                client.resize(Viewport {
                    width: 320.,
                    height: 568.,
                    font: 17.
                })
            ),
            19 => format!("{:?}", client.acknowledge(ack)),
            20 => format!("{:?}", client.refuse(ack)),
            21 => format!("{:?}", client.open("/notes/1")),
            26 => format!("{:?}", client.url()),
            27 => format!("{:?}", client.turns(0)),
            30 => format!("{:?}", client.outstanding()),
            _ => {
                let r = client.call(Op::Url);
                let out = format!("{r:?}");
                direct = r.err();
                out
            }
        };
        let r: Request = api::receive(&mut peer).unwrap().unwrap();
        let errors = client.refusals();
        let err = errors.get(before).or(direct.as_ref());
        println!(
            "{}",
            json!({"op":op,"sent":r,"seq":seq,"answer":answer,"named":checkpoint,
            "saved":client.checkpoint(),"errors":errors.len(),"result":outcome,
            "code":err.map(|e|e.code as u32),"detail":err.map(|e|e.message.as_str())})
        );
    };
    emit(99, 21, 1, "first");
    emit(99, 21, u64::MAX, "discarded");
    emit(99, 255, 0, "kept");
    emit(99, 21, 1, "");
    emit(26, 21, 0, "discarded");
    for (op, answer) in [
        (6, 13),
        (7, 13),
        (8, 13),
        (8, 16),
        (13, 13),
        (15, 17),
        (16, 18),
        (17, 19),
        (18, 13),
        (19, 13),
        (20, 13),
        (21, 20),
        (26, 21),
        (27, 23),
        (30, 17),
    ] {
        emit(op, answer, 1, "µ");
        emit(op, 24, 1, "");
        emit(op, 255, 1, "refused");
    }
    peer.get_mut().shutdown(std::net::Shutdown::Write).unwrap();
    let e = client.call(Op::Url).unwrap_err();
    println!(
        "{}",
        json!({"eof":e.message,"code":e.code as u32,"saved":client.checkpoint()})
    );
}

use crate::api::{self, Answer, Code, Op, Refused, Request};
use exact_engine_api::{
    Acknowledgement, Answered, CapabilityInfo, Engine, Event, Kind, Question, Recovery, Refusal,
    Reply, Revision, Ticket, Turn, Verdict, Viewport, Work,
};
use ses_bindings as k;
use std::cell::RefCell;
use std::io::{self, BufReader};
use std::os::unix::net::UnixStream;
use std::path::Path;

pub struct Client(RefCell<Line>);
struct Line {
    from: Option<BufReader<UnixStream>>,
    to: Option<UnixStream>,
    state: k::SesClient,
    q: k::SesRequest,
    checkpoint: Vec<u8>,
    rows: Vec<u32>,
    messages: Vec<u8>,
}

fn message(kind: u32, actual: u64, expected: u64, detail: &str) -> String {
    let mut dst = vec![0; detail.len() + 80];
    let n = k::ses_client_message(kind, actual, expected, detail.as_bytes(), &mut dst).unwrap();
    dst.truncate(n.try_into().unwrap());
    String::from_utf8(dst).unwrap()
}

fn closed(e: io::Error) -> Refused {
    Refused::new(Code::Closed, message(0, 0, 0, &e.to_string()))
}

impl Line {
    fn completion(&self, status: u32) -> k::SesCompletion {
        k::SesCompletion {
            session: self.q.session,
            epoch: self.q.epoch,
            serial: self.q.serial,
            resource: self.q.resource,
            status,
            payload: 0,
            count: 0,
        }
    }

    fn done(&mut self, failed: bool) -> u32 {
        let c = self.completion(failed as u32);
        k::ses_client_done(&mut self.q, &mut self.state, &c).unwrap()
    }

    fn release(&mut self) {
        while self.q.op != 0 {
            match self.q.op {
                14 => drop(self.from.take()),
                15 => drop(self.to.take()),
                _ => unreachable!(),
            }
            self.done(false);
        }
    }

    fn record(&mut self, r: Refused) {
        loop {
            match k::ses_client_record(
                &mut self.state,
                r.code as u32,
                r.message.as_bytes(),
                &mut self.rows,
                &mut self.messages,
            )
            .unwrap()
            {
                0 => return,
                1 => {
                    self.rows.resize(self.rows.len() * 2 + 3, 0);
                    self.messages
                        .resize(self.messages.len() * 2 + r.message.len(), 0);
                }
                _ => unreachable!(),
            }
        }
    }
}

impl Drop for Line {
    fn drop(&mut self) {
        if k::ses_client_detach(&mut self.q, &self.state).unwrap() {
            self.release();
        } else if !std::thread::panicking() {
            assert!(self.from.is_none() && self.to.is_none());
        }
    }
}

impl Client {
    pub fn connect(dir: &Path) -> io::Result<Client> {
        Self::attach(Some(dir), None)
    }
    pub fn over(stream: UnixStream) -> io::Result<Client> {
        Self::attach(None, Some(stream))
    }

    fn attach(dir: Option<&Path>, stream: Option<UnixStream>) -> io::Result<Client> {
        let mut line = Line {
            q: k::ses_client_attach(1, 1, stream.is_some()).unwrap(),
            state: k::ses_client_new().unwrap(),
            from: stream.map(BufReader::new),
            to: None,
            checkpoint: vec![],
            rows: vec![],
            messages: vec![],
        };
        loop {
            let result = match line.q.op {
                10 => UnixStream::connect(crate::socket(dir.unwrap()))
                    .map(|s| line.from = Some(BufReader::new(s))),
                11 => line
                    .from
                    .as_ref()
                    .unwrap()
                    .get_ref()
                    .try_clone()
                    .map(|s| line.to = Some(s)),
                _ => unreachable!(),
            };
            let next = line.done(result.is_err());
            if let Err(e) = result {
                line.release();
                return Err(e);
            }
            if next == 0 {
                return Ok(Client(RefCell::new(line)));
            }
        }
    }

    pub fn call(&self, op: Op) -> Result<Answer, Refused> {
        let line = &mut *self.0.borrow_mut();
        assert!(k::ses_client_call(&mut line.q, &mut line.state, op_tag(&op)).unwrap());
        assert_eq!(line.q.op, 12);
        let seq = line.state.seq;
        let sent = api::send(line.to.as_mut().unwrap(), &Request { seq, op });
        if line.done(sent.is_err()) == 2 {
            return Err(closed(sent.unwrap_err()));
        }
        assert_eq!(line.q.op, 13);
        let received: io::Result<Option<api::Reply>> = api::receive(line.from.as_mut().unwrap());
        let (status, actual, text) = match &received {
            Ok(Some(reply)) => (
                reply.result.is_err() as u32,
                reply.seq,
                reply.checkpoint.as_bytes(),
            ),
            _ => (2, 0, &[][..]),
        };
        let c = line.completion(status);
        loop {
            match k::ses_client_reply(
                &mut line.q,
                &mut line.state,
                &c,
                actual,
                text,
                &mut line.checkpoint,
            )
            .unwrap()
            {
                0 | 1 => return received.unwrap().unwrap().result,
                2 => {
                    return Err(closed(
                        received
                            .err()
                            .unwrap_or_else(|| io::ErrorKind::UnexpectedEof.into()),
                    ))
                }
                3 => return Err(Refused::new(Code::OutOfOrder, message(1, actual, seq, ""))),
                5 => line.checkpoint.resize(text.len(), 0),
                _ => unreachable!(),
            }
        }
    }

    pub fn checkpoint(&self) -> String {
        let l = self.0.borrow();
        let mut buf = vec![0; l.checkpoint.len()];
        let n = k::ses_client_checkpoint(&l.state, &l.checkpoint, &mut buf).unwrap();
        buf.truncate(n.try_into().unwrap());
        String::from_utf8(buf).unwrap()
    }

    pub fn refusals(&self) -> Vec<Refused> {
        use Code::*;
        let codes = [
            Closed,
            OutOfOrder,
            Malformed,
            UnknownCheckpoint,
            NotReproduced,
            Missed,
            NoHost,
            Busy,
            EditRefused,
        ];
        let l = self.0.borrow();
        let mut buf = vec![0; l.messages.len()];
        (0..l.state.refusals)
            .map(|i| {
                let n = k::ses_client_refusal(&l.state, i, &l.rows, &l.messages, &mut buf).unwrap();
                let text = std::str::from_utf8(&buf[..(n as u32) as usize]).unwrap();
                Refused::new(codes[(n >> 32) as usize], text)
            })
            .collect()
    }

    fn ask(&self, op: Op) -> Result<Answer, u32> {
        let tag = op_tag(&op);
        let result = self.call(op);
        let action =
            k::ses_client_pick(tag, result.as_ref().map(answer_tag).unwrap_or(u32::MAX)).unwrap();
        if action == 0 {
            return Ok(result.unwrap());
        }
        let r = match result {
            Ok(a) => Refused::new(Code::Malformed, message(2, 0, 0, &format!("{a:?}"))),
            Err(r) => r,
        };
        self.0.borrow_mut().record(r);
        Err(action)
    }

    fn verdict(&self, op: Op) -> Verdict {
        match self.ask(op) {
            Ok(Answer::Verdict(v)) => v,
            Err(1) => Verdict::Ended,
            Err(2) => Verdict::Idle,
            _ => unreachable!(),
        }
    }

    fn work(&self, op: Op) -> Vec<Work<CapabilityInfo>> {
        match self.ask(op) {
            Ok(Answer::Work(w)) => w,
            Err(3) => vec![],
            _ => unreachable!(),
        }
    }

    pub fn outstanding(&self) -> Vec<Work<CapabilityInfo>> {
        self.work(Op::Outstanding)
    }
}

impl Engine for Client {
    type Capability = CapabilityInfo;
    fn info(c: &CapabilityInfo) -> CapabilityInfo {
        let kinds = [
            Kind::OneShot,
            Kind::Subscription,
            Kind::Durable(Recovery::Idempotent),
            Kind::Durable(Recovery::Unknown),
        ];
        let k = k::ses_client_info(&k::SesCapability {
            ticket: c.ticket,
            session: c.session,
            generation: c.generation,
            owner: c.owner,
            kind: kinds.iter().position(|v| *v == c.kind).unwrap() as u32,
        })
        .unwrap();
        CapabilityInfo {
            ticket: k.ticket,
            session: k.session,
            generation: k.generation,
            owner: k.owner,
            kind: kinds[k.kind as usize],
        }
    }
    fn post(&mut self, e: Event) -> Verdict {
        self.verdict(Op::Post(e))
    }
    fn run(&mut self) -> Verdict {
        self.verdict(Op::Run)
    }
    fn sync(&mut self, q: Question) -> Result<Answered, Verdict> {
        match self.ask(Op::Sync(q)) {
            Ok(Answer::Answered(a)) => Ok(a),
            Ok(Answer::Verdict(v)) => Err(v),
            Err(1) => Err(Verdict::Ended),
            _ => unreachable!(),
        }
    }
    fn deliver(&mut self, c: &CapabilityInfo, reply: Reply) -> Verdict {
        self.verdict(Op::Answer {
            capability: Self::info(c),
            reply,
        })
    }
    fn take_work(&mut self) -> Vec<Work<CapabilityInfo>> {
        self.work(Op::TakeWork)
    }
    fn take_cancelled(&mut self) -> Vec<Ticket> {
        match self.ask(Op::TakeCancelled) {
            Ok(Answer::Tickets(t)) => t,
            Err(3) => vec![],
            _ => unreachable!(),
        }
    }
    fn resize(&mut self, v: Viewport) -> Verdict {
        self.verdict(Op::Resize(v))
    }
    fn refuse(&mut self, a: Acknowledgement) -> Verdict {
        self.verdict(Op::Refuse(a))
    }
    fn acknowledge(&mut self, a: Acknowledgement) -> Verdict {
        self.verdict(Op::Acknowledge(a))
    }
    fn take_revision(&mut self) -> Result<Option<Revision>, String> {
        match self.ask(Op::TakeRevision) {
            Ok(Answer::Revision(r)) => r.map(|r| r.map(|v| *v)),
            Err(4) => Err(message(3, 0, 0, "")),
            _ => unreachable!(),
        }
    }
    fn open(&mut self, url: &str) -> Result<String, Refusal> {
        match self.ask(Op::Open(url.into())) {
            Ok(Answer::Opened(r)) => r.map_err(api::Unrouted::refusal),
            Err(5) => {
                const FIX: &str = "Start the session again with `exact open`.";
                assert_eq!(message(4, 0, 0, ""), FIX);
                Err(Refusal {
                    reason: exact_location::Reason::Table,
                    detail: message(3, 0, 0, ""),
                    fix: FIX,
                })
            }
            _ => unreachable!(),
        }
    }
    fn url(&self) -> String {
        match self.ask(Op::Url) {
            Ok(Answer::Url(u)) => u,
            Err(3) => String::new(),
            _ => unreachable!(),
        }
    }
    fn turns(&self, from: u64) -> Vec<Turn> {
        match self.ask(Op::Turns(from)) {
            Ok(Answer::Turns(t)) => t,
            Err(3) => vec![],
            _ => unreachable!(),
        }
    }
}
fn op_tag(x: &Op) -> u32 {
    match x {
        Op::Selection { .. } => 0,
        Op::StyleTrace { .. } => 1,
        Op::Design => 2,
        Op::PublishedSite(..) => 3,
        Op::Selected { .. } => 4,
        Op::Studio { .. } => 5,
        Op::Post(..) => 6,
        Op::Run => 7,
        Op::Sync(..) => 8,
        Op::State(..) => 9,
        Op::Screen => 10,
        Op::Layout(..) => 11,
        Op::Show(..) => 12,
        Op::Answer { .. } => 13,
        Op::AnswerReport { .. } => 14,
        Op::TakeWork => 15,
        Op::TakeCancelled => 16,
        Op::TakeRevision => 17,
        Op::Resize(..) => 18,
        Op::Acknowledge(..) => 19,
        Op::Refuse(..) => 20,
        Op::Open(..) => 21,
        Op::StartOpen { .. } => 22,
        Op::WaitHandle { .. } => 23,
        Op::Handles => 24,
        Op::StartVerify { .. } => 25,
        Op::Url => 26,
        Op::Turns(..) => 27,
        Op::Input(..) => 28,
        Op::Type { .. } => 29,
        Op::Outstanding => 30,
        Op::Wait { .. } => 31,
        Op::Reopen(..) => 32,
        Op::Style { .. } => 33,
        Op::SetStyle { .. } => 34,
        Op::EditStyle { .. } => 35,
        Op::EditToken { .. } => 36,
        Op::EditHostToken { .. } => 37,
        Op::UndoHost { .. } => 38,
        Op::Host { .. } => 39,
        Op::ReopenHost { .. } => 40,
        Op::Close => 41,
        Op::Record(..) => 42,
        Op::Why(..) => 43,
        Op::Calls => 44,
        Op::Mounted(..) => 45,
        Op::MountedAt(..) => 46,
        Op::MountedAtRevision { .. } => 47,
    }
}
fn answer_tag(x: &Answer) -> u32 {
    match x {
        Answer::Selection(..) => 0,
        Answer::Studio(..) => 1,
        Answer::StyleTrace(..) => 2,
        Answer::Design(..) => 3,
        Answer::Selected(..) => 4,
        Answer::PublishedSite(..) => 5,
        Answer::State(..) => 6,
        Answer::Screen(..) => 7,
        Answer::Layout(..) => 8,
        Answer::Shown(..) => 9,
        Answer::Handle(..) => 10,
        Answer::Handles(..) => 11,
        Answer::OpenDone(..) => 12,
        Answer::Verdict(..) => 13,
        Answer::DeliveryReport(..) => 14,
        Answer::Typed(..) => 15,
        Answer::Answered(..) => 16,
        Answer::Work(..) => 17,
        Answer::Tickets(..) => 18,
        Answer::Revision(..) => 19,
        Answer::Opened(..) => 20,
        Answer::Url(..) => 21,
        Answer::ReopenedHost { .. } => 22,
        Answer::Turns(..) => 23,
        Answer::Held(..) => 24,
        Answer::Host(..) => 25,
        Answer::Edited { .. } => 26,
        Answer::StyleSet(..) => 27,
        Answer::StyleEdited(..) => 28,
        Answer::TokenEdited { .. } => 29,
        Answer::Style(..) => 30,
        Answer::Closed(..) => 31,
        Answer::Unsaved { .. } => 32,
        Answer::Record(..) => 33,
        Answer::Why(..) => 34,
        Answer::Calls(..) => 35,
        Answer::Mounted(..) => 36,
        Answer::Located(..) => 37,
    }
}

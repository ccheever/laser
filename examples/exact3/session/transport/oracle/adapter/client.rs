use crate::api::{self, Answer, Code, Op, Refused, Request};
use exact_engine_api::{
    Acknowledgement, Answered, CapabilityInfo, Engine, Event, Kind, Question, Recovery, Refusal,
    Reply, Revision, Ticket, Turn, Verdict, Viewport, Work,
};
use ses_bindings as k;
use std::cell::RefCell;
use std::io::{self, BufRead, BufReader};
use std::os::unix::net::UnixStream;
use std::path::Path;

pub struct Client(RefCell<Line>);
struct Line {
    from: Option<BufReader<UnixStream>>,
    to: Option<UnixStream>,
    state: k::host::Session,
    log: k::SesClientLog,
    directory: Vec<k::SesClientPage>,
    stores: Vec<k::host::Session>,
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

// Only fill and consume touch the reader. K chooses the chunk boundary,
// checks the aggregate limit before copying, and asks for more space.
pub(super) fn read_frame(from: &mut impl BufRead, line: &mut Vec<u8>) -> io::Result<()> {
    loop {
        let (chunk, status, error) = match from.fill_buf() {
            Ok(bytes) => (bytes, 0, None),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => (&[][..], 1, Some(e)),
            Err(e) => (&[][..], 2, Some(e)),
        };
        let start = line.len();
        let mut action = k::host_receive(start as u64, status, chunk, &mut []).unwrap();
        if action >> 32 == 5 {
            line.resize(start + action as u32 as usize, 0);
            action = k::host_receive(start as u64, status, chunk, &mut line[start..]).unwrap();
        }
        let count = action as u32 as usize;
        assert_eq!(line.len() - start, count);
        match action >> 32 {
            0 => {
                assert_ne!(count, 0);
                from.consume(count);
            }
            1 => {
                from.consume(count);
                return Ok(());
            }
            2 => {
                let mut buf = [0; 128];
                let n = k::host_problem(false, &mut buf).unwrap();
                let text = std::str::from_utf8(&buf[..n as usize]).unwrap();
                return Err(io::Error::new(io::ErrorKind::InvalidData, text.to_owned()));
            }
            3 => continue,
            4 => return Err(error.unwrap()),
            _ => unreachable!(),
        }
    }
}

fn receive(from: &mut impl BufRead) -> io::Result<Option<api::Reply>> {
    let mut line = Vec::new();
    read_frame(from, &mut line)?;
    if line.is_empty() {
        return Ok(None);
    }
    Ok(Some(serde_json::from_slice(&line)?))
}

impl Line {
    fn record(&mut self, r: &Refused) {
        let size = r.message.len().try_into().unwrap();
        let mut plan = k::ses_transport_reserve(self.log, &mut self.directory, size).unwrap();
        if plan.grow != 0 {
            self.directory
                .resize(plan.grow as usize, Default::default());
            plan = k::ses_transport_reserve(self.log, &mut self.directory, size).unwrap();
        }
        let index = plan.page.checked_sub(1).unwrap() as usize;
        if plan.create {
            let mut slot = k::host::Session::new(1).unwrap();
            slot.create(0).unwrap();
            assert!(slot.init_page(0).unwrap());
            self.stores.push(slot);
        }
        let page = &mut self.stores[index];
        assert!(page
            .record_error(0, r.code as u32, r.message.as_bytes())
            .unwrap());
        let written = page.error_count(0).unwrap();
        assert!(
            k::ses_transport_commit(&mut self.log, &mut self.directory, &plan, written).unwrap()
        );
    }

    fn release(&mut self, mut op: u32) {
        while op != 0 {
            match op {
                14 => drop(self.from.take()),
                15 => drop(self.to.take()),
                _ => unreachable!(),
            }
            op = self.state.completed(0, 0).unwrap();
        }
    }
}

impl Drop for Line {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            let op = self.state.detach(0).unwrap();
            self.release(op);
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
        let mut state = k::host::Session::new(1).unwrap();
        state.create(0).unwrap();
        let mut op = state.attach(0, stream.is_some()).unwrap();
        let mut line = Line {
            state,
            log: k::ses_transport_log().unwrap(),
            directory: Vec::new(),
            stores: Vec::new(),
            from: stream.map(BufReader::new),
            to: None,
        };
        loop {
            let result = match op {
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
            op = line.state.completed(0, result.is_err() as u32).unwrap();
            if let Err(e) = result {
                line.release(op);
                return Err(e);
            }
            if op == 0 {
                assert!(line.from.is_some() && line.to.is_some());
                return Ok(Client(RefCell::new(line)));
            }
        }
    }

    pub fn call(&self, op: Op) -> Result<Answer, Refused> {
        let line = &mut *self.0.borrow_mut();
        let seq = line.state.begin_call(0, op_tag(&op)).unwrap();
        assert_ne!(seq, 0);
        let sent = api::send(line.to.as_mut().unwrap(), &Request { seq, op });
        match line.state.completed(0, sent.is_err() as u32).unwrap() {
            0 => return Err(closed(sent.unwrap_err())),
            13 => (),
            _ => unreachable!(),
        }
        let received: io::Result<Option<api::Reply>> = receive(line.from.as_mut().unwrap());
        let (status, actual, text) = match &received {
            Ok(Some(reply)) => (
                reply.result.is_err() as u32,
                reply.seq,
                reply.checkpoint.as_bytes(),
            ),
            _ => (2, 0, &[][..]),
        };
        match line.state.receive(0, status, actual, text).unwrap() {
            0 | 1 => received.unwrap().unwrap().result,
            2 => Err(closed(
                received
                    .err()
                    .unwrap_or_else(|| io::ErrorKind::UnexpectedEof.into()),
            )),
            3 => Err(Refused::new(Code::OutOfOrder, message(1, actual, seq, ""))),
            _ => unreachable!(),
        }
    }

    pub fn checkpoint(&self) -> String {
        let state = &mut self.0.borrow_mut().state;
        let mut buf = vec![0; state.checkpoint_size(0).unwrap() as usize];
        let n = state.checkpoint(0, &mut buf).unwrap();
        assert_eq!(n, buf.len() as i64);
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
        let line = &mut *self.0.borrow_mut();
        let prefix = line.log;
        (0..prefix.count)
            .map(|ordinal| {
                let position = k::ses_transport_find(prefix, &line.directory, ordinal).unwrap();
                let index = (position >> 32).checked_sub(1).unwrap() as usize;
                let state = &mut line.stores[index];
                let i = position as u32;
                let mut buf = vec![0; state.error_size(0, i).unwrap() as usize];
                let n = state.error_copy(0, i, &mut buf).unwrap();
                assert_eq!(n as u32 as usize, buf.len());
                Refused::new(codes[(n >> 32) as usize], String::from_utf8(buf).unwrap())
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
        self.0.borrow_mut().record(&r);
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

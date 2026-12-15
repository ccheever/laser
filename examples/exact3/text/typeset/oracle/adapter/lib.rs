//! Exact3 object loans for the K request/response interface.
#![forbid(unsafe_code)]
use exact_layout::{
    Budget, Direction, LayoutRefusal, LayoutUnit, LengthValue, Shaper, TextIndent, TextStyle,
};
use exact_text::{
    items::{Flow, Items},
    lines::{Exclusions, Line, LineJob, Prepared, Settings},
};
use laser_typeset as k;
use std::{cell::RefCell, rc::Rc, task::Poll};
mod pack;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refusal(pub &'static str);
fn refusal(tag: u32, solver: &'static str) -> Refusal {
    Refusal(match tag {
        1 => "text-indent",
        2 => "paragraph preparation",
        3 => solver,
        _ => panic!("invalid refusal"),
    })
}
pub trait ParagraphLines {
    fn next_line(&mut self, e: Option<&Exclusions<'_>>) -> Result<Option<Line>, Refusal>;
    fn rewind(&mut self, s: &Settings);
}
pub trait Typesetter {
    fn paragraph(
        &mut self,
        i: &Items,
        t: &[TextStyle],
        s: &Settings,
    ) -> Result<Box<dyn ParagraphLines>, Refusal>;
}

pub struct EngineTypesetter<S>(pub Rc<RefCell<S>>);
impl<S> EngineTypesetter<S> {
    pub fn new(shaper: S) -> Self {
        Self(Rc::new(RefCell::new(shaper)))
    }
}

// The handle namespace is local to a reader. Slot 1 in each class is
// its unique prepared object, current settings, job or callback result.
struct Loans<S> {
    state: k::TypesetParagraph,
    prepared: Prepared,
    job: Option<LineJob>,
    shaper: Rc<RefCell<S>>,
}
impl<S: Shaper + 'static> Typesetter for EngineTypesetter<S> {
    fn paragraph(
        &mut self,
        i: &Items,
        t: &[TextStyle],
        s: &Settings,
    ) -> Result<Box<dyn ParagraphLines>, Refusal> {
        let owner = k::typeset_new(1).unwrap();
        let req = k::typeset_paragraph(&owner, 1, s.width.raw(), s.indent.raw()).unwrap();
        assert_eq!(req.action, 1);
        let reply = Prepared::new(i, t, s.clone(), &mut *self.0.borrow_mut());
        let (failure, name) = match &reply {
            Ok(_) => (0, ""),
            Err(LayoutRefusal::UnlinkedSolver(n)) => (1, *n),
            Err(LayoutRefusal::InvalidLength(_)) => (2, ""),
            Err(_) => (3, ""),
        };
        let indent = reply.as_ref().map_or(0, |p| p.settings.indent.raw());
        let state = k::typeset_prepared(&req, 1, failure, 3, indent).unwrap();
        if state.action == 6 {
            return Err(refusal(state.reason, name));
        }
        let mut loans = Loans {
            state,
            prepared: reply.unwrap(),
            job: None,
            shaper: self.0.clone(),
        };
        loans.service_job();
        Ok(Box::new(loans))
    }
}
impl<S> Loans<S> {
    fn service_job(&mut self) {
        match self.state.action {
            2 => {
                self.prepared.settings.indent = LayoutUnit::from_raw(self.state.indent);
                self.job = Some(self.prepared.job());
                self.state = k::typeset_started(&self.state, 1).unwrap();
            }
            6 => self.job = None,
            _ => panic!("unexpected job request"),
        }
    }
}
impl<S> Drop for Loans<S> {
    fn drop(&mut self) {
        self.state = k::typeset_close(&self.state).unwrap();
    }
}
impl<S: Shaper> ParagraphLines for Loans<S> {
    fn next_line(&mut self, e: Option<&Exclusions<'_>>) -> Result<Option<Line>, Refusal> {
        self.state = k::typeset_next_line(&self.state, e.is_some() as u32).unwrap();
        if self.state.action == 6 {
            return Err(refusal(self.state.reason, ""));
        }
        let mut shaper = self.shaper.borrow_mut();
        let mut value = None;
        while self.state.action == 3 {
            let mut budget = Budget::new(self.state.budget);
            let answer =
                self.job
                    .as_mut()
                    .unwrap()
                    .next(&self.prepared, &mut *shaper, e, &mut budget);
            let pending = answer.is_pending();
            if let Poll::Ready(v) = answer {
                value = v;
            }
            self.state = k::typeset_reply(&self.state, pending, value.is_some() as u32).unwrap();
        }
        match self.state.action {
            4 => Ok(Some(value.unwrap())),
            5 => Ok(None),
            _ => panic!("invalid read"),
        }
    }
    fn rewind(&mut self, s: &Settings) {
        self.prepared.settings = s.clone();
        let props = self
            .prepared
            .styles
            .first()
            .and_then(|t| t.properties.as_ref());
        let (kind, bits) = match props.map(|p| p.indent) {
            None => (0, 0),
            Some(i) if i == TextIndent::default() => (0, 0),
            Some(i) => match i.amount {
                LengthValue::Px(x) => (1, x.to_bits()),
                LengthValue::Percent(x) => (2, x.to_bits()),
                LengthValue::AuthoredPercent(_) => (3, 0),
                _ => (4, 0),
            },
        };
        self.state =
            k::typeset_rewind(&self.state, 1, s.width.raw(), s.indent.raw(), kind, bits).unwrap();
        if self.state.action == 8 {
            let v = props.unwrap().resolve_indent(Some(s.width), None);
            self.state =
                k::typeset_resolved(&self.state, v.is_ok(), v.map_or(0, |u| u.raw())).unwrap();
        }
        self.service_job();
    }
}
pub fn lines(
    t: &mut dyn Typesetter,
    i: &Items,
    styles: &[TextStyle],
    s: &Settings,
    e: Option<&Exclusions<'_>>,
) -> Result<Vec<Line>, Refusal> {
    let open = k::typeset_lines().unwrap();
    assert_eq!(open.action, 1);
    match t.paragraph(i, styles, s) {
        Ok(mut p) => rest(&mut *p, e),
        Err(err) => Err(refusal(k::typeset_rest(3).unwrap().reason, err.0)),
    }
}
pub fn rest(p: &mut dyn ParagraphLines, e: Option<&Exclusions<'_>>) -> Result<Vec<Line>, Refusal> {
    let mut c = k::typeset_rest(0).unwrap();
    let mut slots = Vec::new();
    let mut bank: Vec<Option<Line>> = Vec::new();
    let mut name = "";
    loop {
        let (id, err) = match c.action {
            2 => match p.next_line(e) {
                Ok(Some(line)) => {
                    bank.push(Some(line));
                    (u32::try_from(bank.len()).unwrap(), 0)
                }
                Ok(None) => (0, 0),
                Err(why) => {
                    name = why.0;
                    (0, 3)
                }
            },
            3 => {
                return Ok(slots[..c.count as usize]
                    .iter()
                    .map(|&i: &u32| bank[i as usize - 1].take().unwrap())
                    .collect())
            }
            4 => return Err(refusal(c.reason, name)),
            5 => {
                slots.resize((slots.len() * 2).max(4), 0);
                (0, 0)
            }
            _ => panic!("invalid collection request"),
        };
        c = k::typeset_collect(c, id, err, &mut slots).unwrap();
    }
}
pub fn law(lines: &[Line], f: &Flow, t: &[TextStyle], direction: Direction) -> Result<(), String> {
    let v = pack::pack(lines, f, t, direction)?;
    let mut work = vec![0; v.len()];
    let mut dst = vec![0; 128];
    loop {
        let n = k::typeset_law(f.text.as_bytes(), &v, &mut work, &mut dst).unwrap();
        match n {
            0 => return Ok(()),
            0xfffffffd => {
                // Reproduce the indexing panic at the cell K actually queried.
                let _ = &t[f.style(work[0] as usize)];
                unreachable!("K reported a missing style that exists")
            }
            0xfffffffe..=0xffffffff => return Err("invalid flow or storage".into()),
            _ if n as usize > dst.len() => dst.resize(n as usize, 0),
            _ => {
                dst.truncate(n as usize);
                return Err(String::from_utf8(dst).unwrap());
            }
        }
    }
}

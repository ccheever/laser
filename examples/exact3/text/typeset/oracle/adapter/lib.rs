//! Exact3 object loans for the K request/response interface.
#![forbid(unsafe_code)]
use exact_layout::{Budget, Direction, LayoutRefusal, LayoutUnit, LengthValue, Shaper, TextStyle};
use exact_text::{
    items::{Flow, Items},
    lines::{Exclusions, Line, LineJob, Prepared, Settings},
};
use laser_typeset as k;
use std::{
    cell::RefCell,
    ops::ControlFlow::{self, Break, Continue},
    rc::Rc,
    task::Poll,
};

// The only loop over foreign effects. The request and its continuation
// belong to K. A host call may borrow a trait object for just this turn.
fn service<T>(mut effect: impl FnMut() -> ControlFlow<T>) -> T {
    loop {
        if let Break(value) = effect() {
            return value;
        }
    }
}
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
        let mut value = None;
        service(|| match self.state.action {
            3 => {
                let mut budget = Budget::new(self.state.budget);
                let answer = self.job.as_mut().unwrap().next(
                    &self.prepared,
                    &mut *self.shaper.borrow_mut(),
                    e,
                    &mut budget,
                );
                let pending = answer.is_pending();
                if let Poll::Ready(v) = answer {
                    value = v;
                }
                self.state =
                    k::typeset_reply(&self.state, pending, value.is_some() as u32).unwrap();
                Continue(())
            }
            4 => Break(Ok(Some(value.take().unwrap()))),
            5 => Break(Ok(None)),
            6 => Break(Err(refusal(self.state.reason, ""))),
            _ => panic!("invalid read"),
        })
    }
    fn rewind(&mut self, s: &Settings) {
        self.prepared.settings = s.clone();
        let props = self
            .prepared
            .styles
            .first()
            .and_then(|t| t.properties.as_ref());
        let style = props
            .map(|p| {
                let (kind, bits) = match p.indent.amount {
                    LengthValue::Px(x) => (1, x.to_bits()),
                    LengthValue::Percent(x) => (2, x.to_bits()),
                    LengthValue::AuthoredPercent(_) => (3, 0),
                    _ => (4, 0),
                };
                k::TypesetIndent {
                    kind,
                    bits,
                    hanging: p.indent.hanging,
                    each_line: p.indent.each_line,
                }
            })
            .unwrap_or_default();
        self.state =
            k::typeset_offer(&self.state, 1, s.width.raw(), s.indent.raw(), style).unwrap();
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
    let mut response = t.paragraph(i, styles, s);
    let (failure, name) = response.as_ref().err().map_or((0, ""), |err| (3, err.0));
    let cursor = k::typeset_opened(open, failure).unwrap();
    collect(cursor, name, || response.as_mut().unwrap().next_line(e))
}
pub fn rest(p: &mut dyn ParagraphLines, e: Option<&Exclusions<'_>>) -> Result<Vec<Line>, Refusal> {
    collect(k::typeset_rest(0).unwrap(), "", || p.next_line(e))
}
fn collect(
    mut c: k::TypesetCollection,
    mut name: &'static str,
    mut read: impl FnMut() -> Result<Option<Line>, Refusal>,
) -> Result<Vec<Line>, Refusal> {
    let mut out = Vec::new();
    let mut object = None;
    service(|| {
        match c.action {
            2 => {
                let (id, err) = match read() {
                    Ok(line) => {
                        object = line;
                        (object.is_some() as u32, 0)
                    }
                    Err(why) => {
                        name = why.0;
                        (0, 3)
                    }
                };
                c = k::typeset_receive(c, id, err, u32::MAX).unwrap();
            }
            3 => return Break(Ok(std::mem::take(&mut out))),
            4 => return Break(Err(refusal(c.reason, name))),
            6 => {
                assert_eq!((c.count as usize, c.pending), (out.len(), 1));
                out.push(object.take().unwrap());
                c = k::typeset_stored(c).unwrap();
            }
            _ => panic!("invalid collection request"),
        }
        Continue(())
    })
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

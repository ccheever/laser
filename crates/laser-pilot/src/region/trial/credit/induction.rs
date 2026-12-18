//! @ref LLP 0046.044.003#revision — increasing indices and paid resets.
//! The same logical step can be an ADD or a SUB. Neither a nonzero
//! ascending index nor an aggregate reservation witnesses local space.
use super::{Clock, Logic, Op, Region, Source, Test, Width, Z, flow};
use std::fmt;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Form {
    Down,
    Masked(usize, usize),
    Up,
    Widened(usize),
    Wide,
    Child(usize),
    Window(usize, usize),
}

impl fmt::Display for Form {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Down => f.write_str(".down"),
            Self::Masked(source, apply) => write!(f, ".masked {source} {apply}"),
            Self::Up => f.write_str(".up"),
            Self::Widened(n) => write!(f, ".widened {n}"),
            Self::Wide => f.write_str(".wide"),
            Self::Window(p, pc) => write!(f, ".window {p} {pc}"),
            Self::Child(n) => write!(f, ".child {n}"),
        }
    }
}

impl Clock {
    pub(super) fn up(&self) -> bool {
        matches!(
            self.form,
            Form::Up | Form::Widened(_) | Form::Wide | Form::Window(..)
        )
    }

    pub(super) fn window(&self) -> bool {
        matches!(self.form, Form::Window(..))
    }

    pub(super) fn live(&self, pc: usize) -> bool {
        (self.born..self.stop).contains(&pc)
    }

    pub(super) fn observes(&self, pc: usize, prev: Option<Op>, r: usize, width: Width) -> bool {
        if self.window() {
            return false;
        }
        if !self.up() {
            return (self.dest == r && self.live(pc))
                || (self.form == Form::Down
                    && width == Width::W
                    && self.input == r
                    && self.mask == 0
                    && self.init.is_some_and(|i| pc < i));
        }
        if self.form == Form::Wide
            && self.born < pc
            && self.live(pc)
            && matches!(prev, Some(Op::Bits(Logic::Xor, Width::X, t, a, b))
                if t == r && a == self.dest && b == self.input)
        {
            return width == Width::X;
        }
        r == self.input
            && pc < self.stop
            && match self.form {
                Form::Wide => width == Width::X,
                Form::Widened(n) => width == Width::W || pc > n,
                _ => width == Width::W,
            }
    }
}

// Include an out-of-line branch that rejoins the live interval.
pub(super) fn extend(g: &Region, mut stop: usize) -> usize {
    while let Some(i) = g.code[stop..]
        .iter()
        .rposition(|s| matches!(s.op, Op::Branch(_,to) if to<stop))
    {
        stop += i + 1;
    }
    stop
}

fn rising(g: &Region, pc: usize, dest: usize, input: usize, wide: bool) -> Option<Clock> {
    let source = g.bindings.iter().find(|b| b.0 == input)?.1;
    let native = match source {
        Source::Value(i) => g.params[i].bytes == 8,
        Source::Length(..) => false,
        _ => return None,
    };
    if dest == input || native != wide {
        return None;
    }
    let mut stride = None;
    for i in (0..pc).rev() {
        let op = g.code[i].op;
        match op {
            Op::AddImm(d, a, k) if d == dest && a == d && matches!(k, 1 | 2 | 4) => {
                if stride.is_some_and(|s| s != k) {
                    return None;
                }
                stride = Some(k);
            }
            Op::Move(d, 0) if d == dest => {
                let stride = stride?;
                let form = if wide {
                    if stride != 1 {
                        return None;
                    }
                    Form::Wide
                } else {
                    (0..pc)
                        .find(|&n| matches!(g.code[n].op,Op::Lsr(d,a,0) if d==input && a==input))
                        .map_or(Form::Up, Form::Widened)
                };
                let maximum = if wide {
                    u64::MAX
                } else {
                    u64::from(u32::MAX / stride)
                };
                return Some(Clock {
                    slot: dest,
                    input,
                    dest,
                    stride,
                    init: Some(i),
                    mask: 0,
                    maximum,
                    born: i + 1,
                    stop: extend(g, pc + 2),
                    form,
                });
            }
            _ if flow::effects(op, 0).1 & (1 << dest) != 0 => return None,
            _ => (),
        }
    }
    None
}

pub(super) fn discover(g: &Region, cs: &mut Vec<Clock>) {
    for (pc, pair) in g.code.windows(2).enumerate() {
        let (d, input, wide) = match (pair[0].op, pair[1].op) {
            (Op::Cmp(a, b), Op::Branch(Test::Bit(Z, _), _)) => (a, b, false),
            (
                Op::Bits(Logic::Xor, Width::X, t, a, b),
                Op::Branch(Test::Zero(r, Width::X, _), _),
            ) if t == r => (a, b, true),
            _ => continue,
        };
        if let Some(c) = rising(g, pc, d, input, wide)
            && !cs.iter().any(|old| old.dest == d && old.init == c.init)
        {
            cs.push(c);
        }
    }
}

// An ascending window may start at a W load. Only a new
// comparison for each step can grant a nonempty remainder.
pub(super) fn windows(g: &Region, cs: &mut Vec<Clock>) {
    use super::super::super::isa::C;
    for (pc, w) in g.code.windows(2).enumerate() {
        let (Op::Cmp(dest, input), Op::Branch(Test::Bit(C, true), _)) = (w[0].op, w[1].op) else {
            continue;
        };
        if !g
            .bindings
            .iter()
            .any(|&(r, s)| r == input && matches!(s, Source::Length(_, 1)))
        {
            continue;
        }
        let changes = |op| flow::effects(op, 0).1 & (1 << dest) != 0;
        let Some(start) = (0..pc).rev().find(|&k| changes(g.code[k].op)) else {
            continue;
        };
        if !matches!(g.code[start].op,Op::Memory(m) if m.load && m.bytes==4)
            || cs.iter().any(|c| c.dest == dest && c.init == Some(start))
        {
            continue;
        }
        let Some(step) = (pc + 2..g.code.len()).find(|&k| changes(g.code[k].op)) else {
            continue;
        };
        let Op::AddImm(d, a, stride) = g.code[step].op else {
            continue;
        };
        if d != dest || a != dest || !matches!(stride, 1 | 2 | 4) {
            continue;
        }
        let Some((paid, parent)) = (0..start).rev().find_map(|at| {
            let r = match g.code[at].op {
                Op::Sub(d, a, ..) | Op::AddImm(d, a, _) if d == a => d,
                _ => return None,
            };
            cs.iter()
                .find(|c| !c.window() && c.live(at) && c.dest == r)
                .map(|c| (at, c.slot))
        }) else {
            continue;
        };
        cs.push(Clock {
            slot: dest,
            dest,
            input,
            stride,
            mask: 0,
            init: Some(start),
            born: start + 1,
            stop: extend(g, step + 1),
            form: Form::Window(parent, paid),
            maximum: u32::MAX as u64,
        });
    }
}

pub(super) fn children(g: &Region, cs: &mut [Clock]) {
    for i in 0..cs.len() {
        let c = &cs[i];
        let Some(start) = c.init else { continue };
        if c.form != Form::Down || start == 0 || c.input == c.dest || c.mask != 0 {
            continue;
        }
        if let Op::AddImm(d, a, _) = g.code[start - 1].op
            && d == a
            && let Some(p) = cs
                .iter()
                .find(|p| p.up() && !p.window() && p.dest == d && p.live(start - 1))
        {
            cs[i].form = Form::Child(p.slot);
        }
    }
}

// This file is linked both with the unmodified reference types during
// comparison and with the public ABI types during integration. Values
// cross in field order. K owns field names, rules, tags and JSON text.
use super::{
    Action, Applicability, Class, Diagnostic, FileEdit, Fix, HostFact, Range, Related, Replacement,
    Severity,
};

pub trait Pass {
    fn pass(&self, out: &mut Vec<u8>);
}
pub trait Receive: Sized {
    fn receive(input: &mut &[u8]) -> Self;
}
pub fn encode(value: &(impl Pass + ?Sized)) -> Vec<u8> {
    let mut out = Vec::new();
    value.pass(&mut out);
    out
}
pub fn receive<T: Receive>(mut input: &[u8]) -> T {
    let result = T::receive(&mut input);
    assert!(input.is_empty());
    result
}
fn take<const N: usize>(input: &mut &[u8]) -> [u8; N] {
    let (next, rest) = input.split_at(N);
    *input = rest;
    next.try_into().unwrap()
}
fn size(out: &mut Vec<u8>, tag: u8, len: usize) {
    out.push(tag);
    out.extend(u32::try_from(len).unwrap().to_le_bytes());
}
fn count(input: &mut &[u8], tag: u8) -> usize {
    assert_eq!(take::<1>(input), [tag]);
    u32::from_le_bytes(take(input)) as usize
}
impl<T: Pass + ?Sized> Pass for &T {
    fn pass(&self, out: &mut Vec<u8>) {
        (**self).pass(out);
    }
}
impl Pass for str {
    fn pass(&self, out: &mut Vec<u8>) {
        size(out, 1, self.len());
        out.extend(self.as_bytes());
    }
}
impl Pass for String {
    fn pass(&self, out: &mut Vec<u8>) {
        self.as_str().pass(out);
    }
}
impl Receive for String {
    fn receive(input: &mut &[u8]) -> Self {
        let n = count(input, 1);
        let (s, rest) = input.split_at(n);
        *input = rest;
        String::from_utf8(s.to_owned()).unwrap()
    }
}
impl Pass for usize {
    fn pass(&self, out: &mut Vec<u8>) {
        out.push(2);
        out.extend((*self as u64).to_le_bytes());
    }
}
impl Receive for usize {
    fn receive(input: &mut &[u8]) -> Self {
        assert_eq!(take::<1>(input), [2]);
        usize::try_from(u64::from_le_bytes(take(input))).unwrap()
    }
}
impl<T: Pass> Pass for [T] {
    fn pass(&self, out: &mut Vec<u8>) {
        size(out, 3, self.len());
        for item in self {
            item.pass(out);
        }
    }
}
impl<T: Pass> Pass for Vec<T> {
    fn pass(&self, out: &mut Vec<u8>) {
        self.as_slice().pass(out);
    }
}
impl<T: Receive> Receive for Vec<T> {
    fn receive(input: &mut &[u8]) -> Self {
        (0..count(input, 3)).map(|_| T::receive(input)).collect()
    }
}
impl<T: Pass> Pass for Option<T> {
    fn pass(&self, out: &mut Vec<u8>) {
        if let Some(value) = self {
            value.pass(out)
        } else {
            out.push(5)
        }
    }
}
impl<T: Receive> Receive for Option<T> {
    fn receive(input: &mut &[u8]) -> Self {
        if input[0] == 5 {
            *input = &input[1..];
            None
        } else {
            Some(T::receive(input))
        }
    }
}
macro_rules! variants {
    ($ty:ident, $($t:literal=$v:ident),+) => {
        impl Pass for $ty {
            fn pass(&self,out:&mut Vec<u8>){out.push(match self { $(Self::$v=>$t,)+ });}
        }
        impl Receive for $ty {
            fn receive(input:&mut &[u8])->Self {
                match take::<1>(input)[0] { $($t=>Self::$v,)+ _=>unreachable!("K enum tag") }
            }
        }
    };
}
variants!(Class, 6 = Finding, 7 = Usage, 8 = Environment, 9 = Internal);
variants!(Severity, 10 = Error, 11 = Warning);
variants!(
    Applicability,
    12 = MachineApplicable,
    13 = PossiblyWrong,
    14 = None
);

macro_rules! record {
    ($ty:ident, $n:literal, $($field:ident),+) => {
        impl Pass for $ty {
            fn pass(&self,out:&mut Vec<u8>){
                size(out,4,$n);
                $(self.$field.pass(out);)+
            }
        }
        impl Receive for $ty {
            fn receive(input:&mut &[u8])->Self{
                assert_eq!(count(input,4),$n);
                Self { $($field:Receive::receive(input),)+ }
            }
        }
    };
}
record!(Range, 5, file, start, end, line, column);
record!(Related, 2, range, note);
record!(HostFact, 2, host, fact);
record!(Fix, 3, title, applicability, action);
record!(FileEdit, 3, file, revision, replacements);
record!(Replacement, 3, start, end, text);
impl Pass for Action {
    fn pass(&self, out: &mut Vec<u8>) {
        size(out, 4, 2);
        match self {
            Self::Edit { files } => {
                out.push(15);
                files.pass(out);
            }
            Self::Command { argv } => {
                out.push(16);
                argv.pass(out);
            }
        }
    }
}
impl Receive for Action {
    fn receive(input: &mut &[u8]) -> Self {
        assert_eq!(count(input, 4), 2);
        match take::<1>(input)[0] {
            15 => Self::Edit {
                files: Receive::receive(input),
            },
            16 => Self::Command {
                argv: Receive::receive(input),
            },
            _ => unreachable!("K action tag"),
        }
    }
}
impl Pass for Diagnostic {
    fn pass(&self, out: &mut Vec<u8>) {
        let mut stack = vec![self];
        while let Some(d) = stack.pop() {
            size(out, 4, 13);
            d.id.pass(out);
            d.class.pass(out);
            d.severity.pass(out);
            d.message.pass(out);
            d.range.pass(out);
            d.lost.pass(out);
            d.expected.pass(out);
            d.actual.pass(out);
            d.related.pass(out);
            d.host_fact.pass(out);
            d.fixes.pass(out);
            d.doc.pass(out);
            size(out, 3, d.consequences.len());
            stack.extend(d.consequences.iter().rev());
        }
    }
}
impl Receive for Diagnostic {
    fn receive(input: &mut &[u8]) -> Self {
        let mut stack: Vec<(Diagnostic, usize)> = vec![];
        loop {
            assert_eq!(count(input, 4), 13);
            let mut value = Self {
                id: Receive::receive(input),
                class: Receive::receive(input),
                severity: Receive::receive(input),
                message: Receive::receive(input),
                range: Receive::receive(input),
                lost: Receive::receive(input),
                expected: Receive::receive(input),
                actual: Receive::receive(input),
                related: Receive::receive(input),
                host_fact: Receive::receive(input),
                fixes: Receive::receive(input),
                doc: Receive::receive(input),
                consequences: vec![],
            };
            let children = count(input, 3);
            if children != 0 {
                stack.push((value, children));
                continue;
            }
            loop {
                let Some((parent, n)) = stack.last_mut() else {
                    return value;
                };
                parent.consequences.push(value);
                if parent.consequences.len() != *n {
                    break;
                }
                value = stack.pop().unwrap().0;
            }
        }
    }
}
macro_rules! tuple {
    ($n:literal,$($arg:ident:$i:tt),+) => {
        impl<$($arg:Pass),+> Pass for ($($arg,)+) {
            fn pass(&self,out:&mut Vec<u8>){
                size(out,3,$n);
                $(self.$i.pass(out);)+
            }
        }
    };
}
tuple!(2,A:0,B:1);
tuple!(3,A:0,B:1,C:2);
tuple!(5,A:0,B:1,C:2,D:3,E:4);

// Adapted from contract/types/algebra/oracle/{ty_input,adapter/ids,adapter/ag}.
// Encode and reconstruct Ty only. The row service owns the mismatch result.
mod row_types {
    use super::{Ty, k, word};
    use contract_syntax::IdCarrier;

    pub fn id(t: &Ty) -> (&str, u32) {
        match t {
            Ty::Id(n, c) => (n, (*c == IdCarrier::Number) as u32),
            _ => ("", 0),
        }
    }

    #[derive(Default)]
    pub struct Tape {
        pub words: Vec<u32>,
        pub pool: String,
    }
    impl Tape {
        fn row(&mut self, t: u32, n: u32, text: &str) {
            self.words
                .extend([t, n, word(self.pool.len()), word(text.len())]);
            self.pool.push_str(text);
        }
        pub fn put(&mut self, t: &Ty) {
            let mut stack = vec![Some(t)];
            while let Some(next) = stack.pop() {
                let Some(t) = next else {
                    self.row(14, 0, "");
                    continue;
                };
                match t {
                    Ty::Enum(v) => {
                        self.row(0, word(v.len()), "");
                        for s in v {
                            self.row(13, 0, s)
                        }
                        self.row(14, 0, "");
                    }
                    Ty::Id(..) => {
                        let (name, c) = id(t);
                        self.row(1, c, name)
                    }
                    Ty::Record(n) | Ty::TaggedEnum(n) => self.row(tag(t), 0, n),
                    Ty::Option(x) | Ty::List(x) | Ty::BoundedList(x, _) => {
                        self.row(
                            tag(t),
                            match t {
                                Ty::BoundedList(_, n) => *n,
                                _ => 0,
                            },
                            "",
                        );
                        stack.extend([None, Some(x.as_ref())]);
                    }
                    Ty::Action(None) => self.row(11, u32::MAX, ""),
                    Ty::Action(Some(ps)) => {
                        self.row(11, word(ps.len()), "");
                        stack.push(None);
                        stack.extend(ps.iter().rev().map(Some));
                    }
                    _ => self.row(tag(t), 0, ""),
                }
            }
        }
    }

    pub(crate) fn tag(t: &Ty) -> u32 {
        match t {
            Ty::Enum(_) => 0,
            Ty::Id(..) => 1,
            Ty::TaggedEnum(_) => 2,
            Ty::Number => 3,
            Ty::String => 4,
            Ty::Bool => 5,
            Ty::Unit => 6,
            Ty::Option(_) => 7,
            Ty::List(_) => 8,
            Ty::BoundedList(..) => 9,
            Ty::Record(_) => 10,
            Ty::Action(_) => 11,
            Ty::Unknown => 12,
        }
    }
    fn decode(p: &[u32], pool: &str) -> Ty {
        let mut values = vec![];
        let mut members = vec![];
        for row in p.chunks_exact(4).rev() {
            let tag = row[0];
            let n = row[1];
            let name = || pool[row[2] as usize..(row[2] + row[3]) as usize].to_owned();
            let t = match tag {
                14 => continue,
                13 => {
                    members.push(name());
                    continue;
                }
                0 => Ty::Enum((0..n).map(|_| members.pop().unwrap()).collect()),
                1 => Ty::Id(
                    name(),
                    if n == 0 {
                        IdCarrier::String
                    } else {
                        IdCarrier::Number
                    },
                ),
                2 => Ty::TaggedEnum(name()),
                3 => Ty::Number,
                4 => Ty::String,
                5 => Ty::Bool,
                6 => Ty::Unit,
                7 => Ty::Option(Box::new(values.pop().unwrap())),
                8 => Ty::List(Box::new(values.pop().unwrap())),
                9 => Ty::BoundedList(Box::new(values.pop().unwrap()), n),
                10 => Ty::Record(name()),
                11 if n == u32::MAX => Ty::Action(None),
                11 => Ty::Action(Some((0..n).map(|_| values.pop().unwrap()).collect())),
                12 => Ty::Unknown,
                _ => unreachable!(),
            };
            values.push(t)
        }
        assert_eq!(values.len(), 1);
        values.pop().unwrap()
    }
    pub(super) fn merge(a: &Ty, b: &Ty) -> Ty {
        let mut tape = Tape::default();
        tape.put(a);
        let split = word(tape.words.len());
        tape.put(b);
        let mut z = vec![0; tape.words.len()];
        let n = k::cl_rows_unify(&tape.words, split, tape.pool.as_bytes(), &mut z).unwrap();
        assert_ne!(n, u32::MAX);
        decode(&z[..n as usize], &tape.pool)
    }
}

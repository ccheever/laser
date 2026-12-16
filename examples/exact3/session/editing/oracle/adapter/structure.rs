mod edit_structure {
    use contract_syntax::*;
    use contract_syntax::{
        anatomy::{Anatomy, Mark, PartDecl},
        members::{Deferred, Members, MembersLine, Splice},
        params::{ComponentParam, ParamAttr, ParamValue, Params},
        tool::{Consequence, Tool},
    };

    #[derive(Default)]
    pub(super) struct Image {
        pub(super) words: Vec<u64>,
        pub(super) bytes: Vec<u8>,
    }
    impl Image {
        fn word(&mut self, value: u64) {
            self.words.extend([0, value]);
        }
        pub(super) fn read(file: &File) -> Self {
            let mut out = Self::default();
            file.emit(&mut out);
            out
        }
    }
    trait EditField {
        fn emit(&self, out: &mut Image);
    }
    macro_rules! scalar {
        ($($ty:ty),*) => { $(impl EditField for $ty {
            fn emit(&self,out:&mut Image){out.word(*self as u64);}
        })* }
    }
    scalar!(usize, u64, u32, u16, u8, i64, i32, i16, i8, bool, char);
    impl EditField for f64 {
        fn emit(&self, out: &mut Image) {
            out.words.extend([1, self.to_bits()]);
        }
    }
    impl EditField for std::num::NonZeroU32 {
        fn emit(&self, out: &mut Image) {
            out.word(self.get().into());
        }
    }
    impl EditField for &str {
        fn emit(&self, out: &mut Image) {
            out.words.extend([2, self.len() as u64]);
            out.bytes.extend(self.as_bytes());
        }
    }
    impl EditField for String {
        fn emit(&self, out: &mut Image) {
            out.words.extend([2, self.len() as u64]);
            out.bytes.extend(self.as_bytes());
        }
    }
    impl<T: EditField> EditField for Option<T> {
        fn emit(&self, out: &mut Image) {
            out.word(self.is_some() as u64);
            if let Some(value) = self {
                value.emit(out);
            }
        }
    }
    impl<T: EditField> EditField for Vec<T> {
        fn emit(&self, out: &mut Image) {
            out.word(self.len() as u64);
            for item in self {
                item.emit(out);
            }
        }
    }
    impl<T: EditField> EditField for Box<T> {
        fn emit(&self, out: &mut Image) {
            self.as_ref().emit(out);
        }
    }
    impl<T: EditField, const N: usize> EditField for [T; N] {
        fn emit(&self, out: &mut Image) {
            for item in self {
                item.emit(out);
            }
        }
    }
    impl<K: EditField, V: EditField> EditField for std::collections::BTreeMap<K, V> {
        fn emit(&self, out: &mut Image) {
            out.word(self.len() as u64);
            for (key, value) in self {
                key.emit(out);
                value.emit(out);
            }
        }
    }
    impl<X: EditField, Y: EditField> EditField for (X, Y) {
        fn emit(&self, out: &mut Image) {
            self.0.emit(out);
            self.1.emit(out);
        }
    }
    impl<X: EditField, Y: EditField, Z: EditField> EditField for (X, Y, Z) {
        fn emit(&self, out: &mut Image) {
            self.0.emit(out);
            self.1.emit(out);
            self.2.emit(out);
        }
    }
    impl EditField for Span {
        fn emit(&self, out: &mut Image) {
            [self.line, self.col, self.end_col, self.source_id].emit(out);
        }
    }
    // Generated field readers
}

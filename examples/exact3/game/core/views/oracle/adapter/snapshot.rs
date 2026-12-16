// The guard outlives the borrowed projection on both return and unwind.
pub(crate) struct ViewsProofClaims(crate::snapshot::host::Session);

impl ViewsProofClaims {
    fn new() -> Self {
        let mut session = crate::snapshot::host::Session::new(1).unwrap();
        session.create(0).unwrap();
        Self(session)
    }

    fn project(&mut self, value: &Erased) -> Erased {
        use crate::views_word::Token;
        let Some(source) = (&**value as &dyn Any).downcast_ref::<Buffer<Token>>() else {
            // Game-defined clones can panic, capture state or own other storage.
            return value.boxed();
        };
        let Some(word) = source.0.as_ref() else { return value.empty() };
        let snapshot = &mut self.0;
        let mut result = [0; 2];
        let code = snapshot.acquire(0, <Token as crate::Component>::ID,
                                    u64::from(word.0), 0, &mut result).unwrap();
        assert_eq!(code, 1, "proof acquisition failed");
        boxed(Token(result[0] as u32))
    }

    fn row(&mut self, row: &Row) -> Row {
        Row {
            value: self.project(&row.value),
            before: row.before.as_ref().map(|value| self.project(value)),
            born: row.born,
            changed: row.changed,
            scope: row.scope,
        }
    }
}

impl Drop for ViewsProofClaims {
    fn drop(&mut self) {
        let snapshot = &mut self.0;
        let status = snapshot.retire(0);
        // Only plain scalar lifetimes are registered in this adapter.
        // An open producer may already be unwinding.
        if !std::thread::panicking() {
            assert_eq!(status.unwrap(), 1, "proof retirement failed");
        }
    }
}

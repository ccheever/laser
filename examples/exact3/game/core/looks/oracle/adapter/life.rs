use crate::gc::{GcLooksArrival, GcLooksLife, GcLooksStamp};

fn scope_in(scope: Option<(u32, u32)>) -> GcLooksStamp {
    let (space, index) = scope.unwrap_or_default();
    GcLooksStamp {
        epoch: 0,
        space,
        index,
        present: scope.is_some() as u32,
    }
}
fn scope_out(mark: GcLooksStamp) -> Option<(u32, u32)> {
    (mark.present != 0).then_some((mark.space, mark.index))
}

// Keep the original private proof's field access (including its fault
// injection through row.changed) on the single generated K record.
impl std::ops::Deref for Row {
    type Target = GcLooksLife;
    fn deref(&self) -> &Self::Target {
        &self.life
    }
}
impl std::ops::DerefMut for Row {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.life
    }
}

impl Looks {
    fn buffer_for(
        &self,
        old: Option<&Row>,
        value: &dyn LookValue,
        changed: bool,
        late: bool,
    ) -> Option<Erased> {
        #[cfg(all(test, debug_assertions))]
        let clone = self.clone_changed;
        #[cfg(not(all(test, debug_assertions)))]
        let clone = false;
        match crate::gc::gc_looks_buffer(
            old.is_none(),
            changed,
            late,
            old.is_some_and(|r| r.before.is_some()),
            clone,
        )
        .unwrap()
        {
            0 => None,
            1 => Some(value.boxed()),
            2 => Some(old.unwrap().value.empty()),
            3 => Some(old.unwrap().value.boxed()),
            _ => unreachable!(),
        }
    }
}

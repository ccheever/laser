// The native provider owns only pinned exact_plan objects. The K owner
// selects their ids and is the sole authority for retention and release.
use crate::cp_port::plans::host::Session as PlanTable;
use std::ptr::NonNull;
use std::sync::{Mutex, MutexGuard, OnceLock};

struct Provider {
    table: PlanTable,
    values: Vec<Option<NonNull<Plan>>>,
}

// SAFETY: Session owns its allocation, has no tickets or thread-local
// state and is used only under PLANS. The pointers are exclusively
// owned boxes of Send + Sync Plans. No object address crosses the ABI.
unsafe impl Send for Provider {}

fn plans() -> MutexGuard<'static, Provider> {
    fn transferable<T: Send + Sync>() {}
    transferable::<Plan>();
    static PLANS: OnceLock<Mutex<Provider>> = OnceLock::new();
    PLANS.get_or_init(|| {
        let mut table = PlanTable::new(1).unwrap();
        table.create(0).unwrap();
        Mutex::new(Provider { table, values: vec![None] })
    }).lock().unwrap()
}

impl Provider {
    fn provide(&mut self, plan: Plan) -> u32 {
        let id = self.table.reserve(0).unwrap() as usize;
        assert_ne!(id, 0);
        if id == self.values.len() { self.values.push(None); }
        let slot = &mut self.values[id];
        assert!(slot.is_none());
        *slot = Some(NonNull::from(Box::leak(Box::new(plan))));
        id as u32
    }

    fn retire(&mut self, id: u32) {
        let ptr = self.values[id as usize].take().unwrap();
        assert!(self.table.recycle(0, id).unwrap());
        // SAFETY: only an unpublished loan or K's last-strong release
        // reaches this point. Taking the slot prevents a second drop.
        unsafe { drop(Box::from_raw(ptr.as_ptr())) }
    }

    fn resolve(&mut self, handle: u32) -> NonNull<Plan> {
        let id = self.table.payload(0, handle).unwrap();
        self.values[id as usize].unwrap()
    }
}

pub struct PlanRef(u32);
pub struct PlanWeak(u32);

fn share(handle: u32, from_weak: bool, weak: bool) -> bool {
    plans().table.retain(0, handle, from_weak, weak).unwrap()
}

fn release_holder(handle: u32, weak: bool) {
    let mut owner = plans();
    let mut dropped = [0];
    assert!(owner.table.release(0, handle, weak, &mut dropped).unwrap());
    if dropped[0] != 0 { owner.retire(dropped[0]); }
}

impl Clone for PlanRef {
    fn clone(&self) -> Self {
        assert!(share(self.0, false, false));
        Self(self.0)
    }
}

impl Drop for PlanRef {
    fn drop(&mut self) { release_holder(self.0, false); }
}

impl Clone for PlanWeak {
    fn clone(&self) -> Self {
        assert!(share(self.0, true, true));
        Self(self.0)
    }
}

impl Drop for PlanWeak {
    fn drop(&mut self) { release_holder(self.0, true); }
}

impl PlanWeak {
    pub fn upgrade(&self) -> Option<PlanRef> {
        share(self.0, true, false).then(|| PlanRef(self.0))
    }
}

impl std::ops::Deref for PlanRef {
    type Target = Plan;
    fn deref(&self) -> &Plan {
        let ptr = plans().resolve(self.0);
        // SAFETY: the borrow pins a strong holder. Other holders must
        // split before writing. Moving the provider vector moves only ids
        // and pointers, never the Plan itself.
        unsafe { ptr.as_ref() }
    }
}

impl PlanRef {
    pub fn new(plan: Plan) -> Self { plan.into_plan() }

    pub fn strong_count(this: &Self) -> usize {
        // Seed both controls in the separately linked client only.
        let fault = std::env::var_os("CP_HOLDER_FAULT");
        if fault.as_deref() == Some(std::ffi::OsStr::new("skip")) { return 1; }
        let count = plans().table.strong(0, this.0).unwrap() as usize;
        if fault.as_deref() == Some(std::ffi::OsStr::new("replace")) { return 1; }
        count
    }

    pub fn ptr_eq(a: &Self, b: &Self) -> bool { a.0 == b.0 }

    pub fn downgrade(this: &Self) -> PlanWeak {
        assert!(share(this.0, false, true));
        PlanWeak(this.0)
    }

    pub fn make_mut(this: &mut Self) -> &mut Plan {
        let mut owner = plans();
        let request = owner.table.request(0, this.0).unwrap();
        let copy = match request {
            1 | 3 => 0,
            2 => {
                let ptr = owner.resolve(this.0);
                // SAFETY: this holder pins its payload under the same loan.
                owner.provide(unsafe { ptr.as_ref() }.clone())
            }
            _ => unreachable!(),
        };
        let next = owner.table.answer(0, this.0, request, copy).unwrap();
        if next == 0 {
            if copy != 0 { owner.retire(copy); }
            drop(owner);
            panic!("plan provider refused edit");
        }
        this.0 = next;
        let mut ptr = owner.resolve(next);
        // SAFETY: K granted one strong and no weak references under
        // the lock. &mut excludes cloning this holder during the loan.
        unsafe { ptr.as_mut() }
    }
}

impl AsRef<Plan> for PlanRef {
    fn as_ref(&self) -> &Plan { std::ops::Deref::deref(self) }
}

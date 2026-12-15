// Host type tokens and payloads stay opaque to K. K publishes a slot,
// chooses its clear policy and owns the loan until Drop returns it.
struct Slot {
    id: TypeId,
    value: Option<Box<dyn Any>>,
    #[cfg(debug_assertions)]
    name: &'static str,
}

pub(crate) struct Scratches {
    slots: Vec<Slot>,
    table: crate::scratch_owner::host::Session,
}

#[cfg(debug_assertions)]
fn words(types: usize) -> usize {
    let n = crate::gc::gc_scratch_words(types.try_into().unwrap()).unwrap();
    assert_ne!(n, 0, "scratch storage exhausted");
    n as usize
}

impl Default for Scratches {
    fn default() -> Self {
        Self::new(0)
    }
}

impl Scratches {
    fn new(epoch: u64) -> Self {
        let mut table = crate::scratch_owner::host::Session::new(1).unwrap();
        table.create(0).unwrap();
        assert!(table.start(0, epoch).unwrap());
        Self { slots: Vec::new(), table }
    }

    #[cfg(debug_assertions)]
    fn project(&mut self, words_out: &mut Vec<u64>) {
        words_out.resize(words(self.slots.len()), 0);
        assert!(self.table.snapshot(0, words_out).unwrap());
    }

    pub fn begin(&mut self) {
        let mut bytes = [0; 24];
        let written = self.table.begin(0, &mut bytes).unwrap();
        assert_ne!(written, u32::MAX, "invalid scratch owner");
        if written != 0 {
            let text = std::str::from_utf8(&bytes[..written as usize]).unwrap();
            std::panic::panic_any(text.to_owned());
        }
    }

    fn token<S: Scratch>(&mut self) -> u32 {
        let key = TypeId::of::<S>();
        let count = self.slots.len().try_into().unwrap();
        let mut probe = crate::gc::gc_scratch_probe(count, 0, false).unwrap();
        while probe.action == 1 {
            let matched = self.slots[probe.slot as usize].id == key;
            probe = crate::gc::gc_scratch_probe(count, probe.slot + 1, matched).unwrap();
        }
        let token = probe.slot;
        if probe.action == 2 {
            return token;
        }
        assert_eq!(probe.action, 3);
        assert_eq!(probe.slot, count);
        let value = Box::new(S::default());
        self.slots.push(Slot {
            id: key,
            value: Some(value),
            #[cfg(debug_assertions)]
            name: type_name::<S>(),
        });
        token
    }
}

struct Loan<'a> {
    world: &'a mut World,
    slot: u32,
    ticket: u64,
    value: Option<Box<dyn Any>>,
    success: bool,
}

impl Drop for Loan<'_> {
    fn drop(&mut self) {
        let table = &mut self.world.scratch;
        table.slots[self.slot as usize].value = self.value.take();
        assert!(table.table.give(0, self.slot, self.ticket, self.success).unwrap());
    }
}

impl World {
    pub fn with_scratch<S: Scratch, R>(
        &mut self,
        use_it: impl FnOnce(&mut World, &mut S) -> R,
    ) -> R {
        let id = self.scratch.token::<S>();
        let repeated = self.store.work().fault(crate::Fault::RepeatedScratchClear);
        let fresh = self.store.work().fault(crate::Fault::FreshScratch);
        let mut lease = [0; 3];
        let status = self.scratch.table.take(0, id, repeated, fresh, &mut lease).unwrap();
        if status == 1 {
            scratch_in_use(crate::data::shown(type_name::<S>()));
        }
        assert_eq!(status, 0, "scratch storage exhausted");
        let value = self.scratch.slots[id as usize].value.take();
        let mut loan = Loan {
            world: self,
            slot: id,
            ticket: lease[0],
            value,
            success: false,
        };
        let typed = loan.value.as_mut().unwrap().downcast_mut::<S>().unwrap();
        if lease[1] != 0 {
            if lease[2] != 0 {
                *typed = S::default();
            }
            loan.world
                .store
                .work()
                .add(exact_game_store::Count::ScratchClears, 1);
            typed.clear();
        }
        let result = use_it(loan.world, typed);
        loan.success = true;
        result
    }
}

#[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
#[cold]
fn scratch_busy(name: &'static str) -> ! {
    let mut dst = vec![0; name.len() + 57];
    let n = crate::gc::gc_scratch_busy(name.as_bytes(), &mut dst).unwrap();
    assert_eq!(n as usize, dst.len());
    let reason = String::from_utf8(dst).unwrap();
    panic!("{reason}")
}

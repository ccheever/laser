// @ref LLP 0049.017.014#chunk-contracts
// Appended to the frozen Sample/Key definitions in a private build.
#[cfg(split)]
mod split;

#[repr(C)]
#[derive(Clone, Copy)]
struct Words {
    ptr: *const u32,
    len: u32,
}

type Read = unsafe extern "C" fn(Words, u64, u64, u32, *mut u64) -> u32;
extern "C" {
    fn portable_peek(data: Words, live: u64, want: u64, at: u32, result: *mut u64) -> u32;
    fn indexed_peek(data: Words, live: u64, want: u64, at: u32, result: *mut u64) -> u32;
    fn unfolded_peek(data: Words, live: u64, want: u64, at: u32, result: *mut u64) -> u32;
}

const REFUSED: u64 = 1 << 32;
const READERS: [Read; 3] = [portable_peek, indexed_peek, unfolded_peek];

struct Pin<'a, T> {
    handle: slot::Handle<'a, T>,
    number: u64,
}

// A single issuer for the whole run. Copies of a number do not clone
// the owner. There is no way to obtain a view from just a number.
struct Issuer(u64);

impl Issuer {
    fn issue(&mut self) -> Option<u64> {
        self.0 = self.0.checked_add(1)?;
        Some(self.0)
    }

    fn pin<'a, T: Check>(&mut self, slot: &Slot<'a, T, true>) -> Pin<'a, T> {
        let handle = slot.acquire().unwrap();
        Pin { handle, number: self.issue().unwrap() }
    }
}

fn word_count(n: usize) -> Option<u32> {
    u32::try_from(n.checked_mul(2)?).ok()
}

impl<T> Pin<'_, T> {
    fn read(&self, want: u64, at: u32, f: Read) -> u64 {
        let data = self.handle.get().words();
        let view = Words {
            ptr: data.as_ptr().cast(),
            len: word_count(data.len()).unwrap(),
        };
        let mut result = u64::MAX;
        // The retained handle keeps initialized, immutable words live.
        // The only write is to the separate result on this stack.
        let status = unsafe { f(view, self.number, want, at, &mut result) };
        assert_eq!(status, 0);
        result
    }
}

// Keep the producer's original payload through publication and both reads.
fn publish<'a, const O: bool>(slot: &Slot<'a, Key<'a, true>, true>, key: &'a Key<'a, true>) -> *const u64 {
    let mut address = std::ptr::null();
    let ticket = slot.issue(key, key.frame().budget()).unwrap();
    let ack = ticket
        .prepare(|k, out| {
            address = out.as_ptr();
            k.write::<O, false, false>(out)
        }).unwrap().publish().unwrap();
    #[cfg(handoff)]
    let ack = {
        // Lose the first reply. Observe the retained owner independently,
        // then retry the same ticket, count and payload in fresh storage.
        drop(ack);
        let held = slot.acquire().unwrap();
        let current = held.get();
        assert_eq!(address, current.words().as_ptr());
        assert_eq!(current.words(), key.expected);
        let generation = current.generation;
        let id = current.ticket;
        let retry = ticket.prepare(|_, out| {
            assert_ne!(out.as_ptr(), address);
            out.copy_from_slice(current.words());
            Status { exit: 0, passes: current.passes }
        }).unwrap().publish().unwrap();
        assert!(held.same(&retry) && retry.same(&slot.acquire().unwrap()));
        assert_eq!((retry.get().ticket, retry.get().generation), (id, generation));
        retry
    };
    assert!(std::ptr::eq(ack.get().key, key));
    assert_eq!(address, ack.get().words().as_ptr());
    assert_eq!(ack.get().words(), key.expected);
    address
}

fn read_range<T>(pin: &Pin<'_, T>, source: &[u64], range: std::ops::Range<usize>) {
    for i in range {
        let expected = (source[i / 2] >> ((i % 2) * 32)) & 0xffff_ffff;
        #[cfg(split)]
        split::read(pin, i, expected);
        for read in READERS {
            assert_eq!(pin.read(pin.number, u32::try_from(i).unwrap(), read), expected);
        }
    }
}

fn exercise<const O: bool>(issuer: &mut Issuer, keys: &[Key<'_, true>]) {
    let mut bytes = 0;
    for (index, key) in keys.iter().enumerate() {
        let root = Slot::new();
        let original = publish::<O>(&root, key);
        let first = issuer.pin(&root);
        let other = issuer.pin(&root);
        assert!(first.handle.same(&other.handle));
        let stale = first.number;
        let n = key.expected.len();
        assert!(n > 0 && n % 2 == 0);
        assert_eq!(other.handle.get().words().as_ptr(), original);
        let end = if cfg!(handoff) { 2*n } else { n };
        read_range(&other, key.expected, 0..end);
        let next = &keys[(index + 1) % keys.len()];
        let replacement = std::thread::scope(|scope| {
            let worker = scope.spawn(|| publish::<O>(&root, next) as usize);
            read_range(&other, key.expected, 0..n);
            worker.join().unwrap()
        });
        assert_ne!(replacement, original as usize);
        drop(first);
        drop(root);
        #[cfg(split)]
        split::reject(&other, stale);
        for read in READERS {
            assert_eq!(other.read(stale, 0, read), REFUSED);
            assert_eq!(other.read(0, 0, read), REFUSED);
            assert_eq!(other.read(other.number ^ (1 << 48), 0, read), REFUSED);
            assert_eq!(other.read(other.number, (2*n) as u32, read), REFUSED);
            assert_eq!(other.read(other.number, u32::MAX, read), REFUSED);
        }
        assert_eq!(other.handle.get().words().as_ptr(), original);
        let start = if cfg!(handoff) { 0 } else { n };
        read_range(&other, key.expected, start..2*n);
        bytes += 8*n;
    }
    #[cfg(handoff)]
    println!("Lost acknowledgement, identical retry and complete reread after close passed");
    println!("Ultra producer {O}, {} pairs, {bytes} distinct result bytes", keys.len());
}

// Independently exercise the gate with a known-good answer. Vary
// one part of the offer at a time, then replay after a newer commit.
#[cfg(handoff)]
fn conflicts(key: &Key<'_, true>) {
    use slot::Failure;
    let root = Slot::<_, true>::new();
    let budget = key.frame().budget();
    assert!(budget >= 2);
    let original = root.issue(key, budget).unwrap();
    let stage = |passes, change| {
        original.prepare(|_, dst| {
            dst.copy_from_slice(key.expected);
            if change {
                dst[0] ^= 1;
            }
            Status { exit: 0, passes }
        }).unwrap()
    };
    let first = stage(1, false).publish().unwrap();
    let unchanged = |held: &slot::Handle<'_, Key<'_, true>>, generation| {
        let now = root.acquire().unwrap();
        assert!(held.same(&now));
        assert_eq!(now.get().words().as_ptr(), held.get().words().as_ptr());
        assert_eq!(now.get().words(), key.expected);
        assert_eq!(now.get().passes, 1);
        assert_eq!(now.get().generation, generation);
    };
    for (passes, change) in [(2, false), (1, true)] {
        assert!(matches!(stage(passes, change).publish(), Err(Failure::Refused)));
        unchanged(&first, 1);
    }
    let next = root.issue(key, budget).unwrap().prepare(|_, dst| {
        dst.copy_from_slice(key.expected);
        Status { exit: 0, passes: 1 }
    }).unwrap().publish().unwrap();
    assert_ne!(next.get().words().as_ptr(), first.get().words().as_ptr());
    assert!(!first.same(&next));
    for (passes, change) in [(1, false), (2, false), (1, true)] {
        assert!(matches!(stage(passes, change).publish(), Err(Failure::Refused)));
        unchanged(&next, 2);
    }
}

fn main() {
    #[cfg(split)]
    split::edges();
    let mut edge = Issuer(u64::MAX-1);
    assert_eq!(edge.issue(), Some(u64::MAX));
    assert_eq!(edge.issue(), None);
    assert_eq!(edge.issue(), None);
    assert_eq!(word_count(usize::MAX), None);
    assert_eq!(word_count(1 << 31), None);
    assert_eq!(word_count((1 << 31)-1), Some(u32::MAX-1));
    for (i, want) in [(u32::MAX as u64, Some(u32::MAX)), (1<<32, None), ((1<<32)+1, None)] {
        assert_eq!(u32::try_from(i).ok(), want);
    }
    for read in READERS {
        let empty = Words { ptr: std::ptr::NonNull::dangling().as_ptr(), len: 0 };
        let mut result = u64::MAX;
        // Empty, aligned view. There can be no payload access.
        assert_eq!(unsafe { read(empty, 9, 9, 0, &mut result) }, 0);
        assert_eq!(result, REFUSED);
        let words = [0x8100_0001_u32, 0x7fff_abc2];
        let pair = Words { ptr: words.as_ptr(), len: 2 };
        for (view, id, i, want) in [(empty, 0, 1, REFUSED), (pair, 0, 0, REFUSED),
                                   (pair, 9, 0, words[0] as u64), (pair, 9, 1, words[1] as u64)] {
            result = u64::MAX;
            // All views here remain live for the call, even for zero IDs.
            assert_eq!(unsafe { read(view, id, id, i, &mut result) }, 0);
            assert_eq!(result, want);
        }
    }
    let arg = std::env::args_os().nth(1).unwrap();
    let mut issuer = Issuer(1_u64 << 32);
    for app in ["mini-react-runtime", "sloppy-react-dashboard"] {
        let sample = Sample::load(Path::new(&arg), app, true);
        assert!(!sample.request.0.is_empty());
        let keys = sample.keys::<true>();
        #[cfg(handoff)]
        {
            for key in &keys {
                conflicts(key);
            }
            println!("Divergent count, changed payload and stale retries refused on {} functions", keys.len());
        }
        exercise::<true>(&mut issuer, &keys);
        exercise::<false>(&mut issuer, &keys);
        #[cfg(split)]
        {
            split::separate::<true>(&mut issuer, &keys);
            split::separate::<false>(&mut issuer, &keys);
        }
    }
}

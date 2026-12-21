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
    let ack = slot.issue(key, key.frame().budget()).unwrap()
        .prepare(|k, out| {
            address = out.as_ptr();
            k.write::<O, false, false>(out)
        }).unwrap().publish().unwrap();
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
        read_range(&other, key.expected, 0..n);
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
        read_range(&other, key.expected, n..2*n);
        bytes += 8*n;
    }
    println!("Ultra producer {O}, {} pairs, {bytes} distinct result bytes", keys.len());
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
        exercise::<true>(&mut issuer, &keys);
        exercise::<false>(&mut issuer, &keys);
        #[cfg(split)]
        {
            split::separate::<true>(&mut issuer, &keys);
            split::separate::<false>(&mut issuer, &keys);
        }
    }
}

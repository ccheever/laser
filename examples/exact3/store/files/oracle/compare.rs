use exact_store_files::{publish_name, retire_name, NativeNames};
const CAP: usize = 65536;
const WORK: usize = 1;
const ROUNDS: usize = 1000;
struct Names<'a> {
    out: &'a mut Vec<u8>,
    at: u32,
    stop: u32,
    error: u64,
}
impl Names<'_> {
    fn event(&mut self, op: u8, name: u64) -> Result<(), u64> {
        self.out.push(op);
        self.out.extend(name.to_le_bytes());
        self.at += 1;
        if self.at == self.stop {
            Err(self.error)
        } else {
            Ok(())
        }
    }
}
impl NativeNames for Names<'_> {
    type Name = u64;
    type Error = u64;
    fn sync_file(&mut self, n: &u64) -> Result<(), u64> {
        self.event(1, *n)
    }
    fn rename(&mut self, n: &u64, t: &u64) -> Result<(), u64> {
        let r = self.event(2, *n);
        self.out.extend(t.to_le_bytes());
        r
    }
    fn sync_parent(&mut self, n: &u64) -> Result<(), u64> {
        self.event(3, *n)
    }
    fn unlink(&mut self, n: &u64) -> Result<(), u64> {
        self.event(4, *n)
    }
}
fn cases(bench: bool) -> Vec<u8> {
    let mut v = vec![];
    if !bench {
        for a in 0..2 {
            frame(&mut v, 0, a, 0, b"", b"");
        }
    }
    let mut seed = 53;
    for i in 0..1024 {
        let from = if i < 8 { 0 } else { random(&mut seed) as u64 };
        let to = if i < 8 {
            u64::MAX
        } else {
            random(&mut seed) as u64
        };
        frame(
            &mut v,
            1 + (i / 4) % 2,
            i % 4,
            if i < 8 { 0 } else { random(&mut seed) },
            &from.to_le_bytes(),
            &to.to_le_bytes(),
        );
    }
    v
}
fn replay(input: &[u8], out: &mut Vec<u8>) {
    for (op, a, b, x, y) in frames(input) {
        if op == 0 {
            out.push(handshake(&mut Host {
                hide_refusal: a != 0,
            }) as u8);
            continue;
        }
        let mut names = Names {
            out,
            at: 0,
            stop: a,
            error: b as u64,
        };
        let from = u64::from_le_bytes(x.try_into().unwrap());
        let to = u64::from_le_bytes(y.try_into().unwrap());
        let r = if op == 1 {
            publish_name(&mut names, &from, &to)
        } else {
            retire_name(&mut names, &from)
        };
        out.push(r.is_err() as u8);
        out.extend(r.err().unwrap_or_default().to_le_bytes());
    }
}

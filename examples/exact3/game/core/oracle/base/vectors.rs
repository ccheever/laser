// Inputs came from the scratch trace. Obtain answers independently from
// the pinned public interface and the unchanged crate-private LZ module.
use exact_game_core::{data, Game, Identity, Input, Registration, RollKey, Sim, Tick, World};
use std::io::{BufWriter, Write};

include!("source.rs");

struct Empty;
impl Game for Empty {
    type Args = ();
    fn registration() -> Registration {
        Registration::new()
    }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}
struct Words([u64; 2]);
impl RollKey for Words {
    fn words(&self) -> [u64; 2] {
        self.0
    }
}

fn read<const N: usize>(input: &mut &[u8]) -> [u8; N] {
    input.split_off(..N).unwrap().try_into().unwrap()
}

fn bytes<'a>(input: &mut &'a [u8]) -> &'a [u8] {
    let n = u32::from_le_bytes(read(input));
    input.split_off(..n as usize).unwrap()
}

fn write_block(out: &mut impl Write, op: u8, input: &[u8], status: u32, at: u32, expected: &[u8]) {
    out.write_all(&[op]).unwrap();
    for n in [input.len() as u32, status, at, expected.len() as u32] {
        out.write_all(&n.to_le_bytes()).unwrap();
    }
    out.write_all(input).unwrap();
    out.write_all(expected).unwrap();
}

fn decode(out: &mut impl Write, src: &[u8]) {
    match lz::decompress(src) {
        Ok(expected) => write_block(out, b'd', src, 0, 0, &expected),
        Err(data::DecodeError::Invalid {
            at,
            what: "valid compact save section",
        }) => write_block(out, b'd', src, 2, at.try_into().unwrap(), &[]),
        Err(e) => panic!("unexpected error {e:?}"),
    }
}

fn main() {
    let raw = std::fs::read("inputs.bin").unwrap();
    let mut input = &raw[..];
    let mut out = BufWriter::new(std::fs::File::create("vectors.bin").unwrap());
    let mut current = None;
    while !input.is_empty() {
        let start = input;
        let [op] = read(&mut input);
        match op {
            b'r' => {
                let seed = u64::from_le_bytes(read(&mut input));
                let key = Words([
                    u64::from_le_bytes(read(&mut input)),
                    u64::from_le_bytes(read(&mut input)),
                ]);
                let tick = u64::from_le_bytes(read(&mut input));
                let i = u32::from_le_bytes(read(&mut input));
                let purpose = std::str::from_utf8(bytes(&mut input)).unwrap();
                if !matches!(current, Some((s, _)) if s == seed) {
                    current = Some((
                        seed,
                        Sim::new::<Empty>((), seed, Identity::default()).unwrap(),
                    ));
                }
                let sim = &mut current.as_mut().unwrap().1;
                let draw = sim.edit(|world| world.roll_n_at(Tick(tick), key, purpose, i));
                out.write_all(&start[..start.len() - input.len()]).unwrap();
                out.write_all(&draw.to_le_bytes()).unwrap();
            }
            b'c' => {
                let src = bytes(&mut input);
                if let Some(packed) = lz::compress(src) {
                    write_block(&mut out, op, src, 0, 0, &packed);
                    decode(&mut out, &packed);
                } else {
                    write_block(&mut out, op, src, 1, 0, &[]);
                }
            }
            b'd' => decode(&mut out, bytes(&mut input)),
            _ => panic!("bad input trace"),
        }
    }
    out.flush().unwrap();
}

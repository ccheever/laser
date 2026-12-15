// Use the original game fixture with a reader selected at runtime. Even
// on a shape match this reader needs one more byte than Hud publishes.
use std::cell::RefCell;

include!(concat!(env!("LOOKS_WORK"), "/reader_game.rs"));

thread_local! {
    static REQUEST: RefCell<data::Shape> = const { RefCell::new(data::Shape::Bool) };
}

#[derive(Debug)]
struct Probe;

impl Data for Probe {
    fn shape() -> data::Shape {
        REQUEST.with(|s| s.borrow().clone())
    }
    fn encode(&self, _: &mut data::Writer) {
        unreachable!()
    }
    fn decode(r: &mut data::Reader) -> Result<Self, data::DecodeError> {
        r.take(17)?;
        Ok(Self)
    }
}

pub fn game() -> Sim {
    let mut sim = Sim::new::<Hud>((), 1, Identity::default()).unwrap();
    sim.present(&Settings::default());
    sim
}

pub fn compare(looks: &Looks, shape: &data::Shape, i: usize) {
    let (name, published) = POSITION.shape();
    let requested = if i % 4 == 0 { &published } else { shape };
    REQUEST.with(|s| *s.borrow_mut() = requested.clone());
    let want = looks
        .read_publication(Publication::<Probe>::named(name))
        .unwrap_err();
    let decode = super::same_shape(&published, requested);
    let detail = if decode {
        data::decode::<Probe>(looks.publication(name).unwrap().bytes())
            .unwrap_err()
            .to_string()
    } else {
        format!("{requested:?}")
    };
    let ty = format!("{published:?}");
    let mut got = vec![0; name.len() + ty.len() + detail.len() + 128];
    let len = super::gc::gc_looks_diagnostic(
        &mut got,
        name.as_bytes(),
        ty.as_bytes(),
        detail.as_bytes(),
        decode,
    )
    .unwrap();
    assert_eq!(
        got.get(..len as usize),
        Some(want.as_bytes()),
        "reader {i} {requested:?}"
    );
}

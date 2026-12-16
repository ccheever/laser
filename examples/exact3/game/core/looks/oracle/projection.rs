// Run this game once with the pinned crate and once with the adapter.
// Hold independent snapshots while withdrawals and slot reuse proceed.
use exact_game_core::*;
#[derive(Clone, Copy, Default, PartialEq, Debug, Data)]
struct Round(u32);
components! { resources: [Round] }
#[derive(Clone, Copy, PartialEq, Debug, Data)]
enum Panel {
    Closed,
    Open { score: Round, tint: [u8; 4] },
}
const PANEL: Publication<Panel> = Publication::named("panel");
struct Board;
const LABELS: [&str; 5] = ["z", "aa", "a", "", "é"];
impl Game for Board {
    type Args = ();
    fn registration() -> Registration {
        Registration::new().list(list()).list(publish::list())
    }
    fn setup(w: &mut World, _: &()) {
        w.insert_resource(Round(0));
    }
    fn tick(_: &mut World, _: &Input, _: &()) {}
    fn present(w: &Read, p: &mut Present, _: &Settings) {
        let n = w.resource::<Round>().0;
        p.global(|out| {
            let panel = if n % 2 == 0 {
                Panel::Closed
            } else {
                Panel::Open {
                    score: Round(n),
                    tint: [11, 22, 33, 44],
                }
            };
            out.look(Publish::new(PANEL, &panel));
            for (i, label) in LABELS.iter().enumerate() {
                if n & (1 << i) != 0 {
                    let v = [i as u32, n / (i as u32 + 2)];
                    out.look(Publish::new(Publication::named(label), &v));
                }
            }
        });
    }
}
fn trace(looks: &Looks) {
    print!("{} ", looks.serial());
    print!("{:?} ", looks.read_publication(PANEL).unwrap());
    for name in LABELS {
        let key = Publication::<[u32; 2]>::named(name);
        print!("{:?} ", looks.read_publication(key).unwrap());
    }
    for value in looks.publications() {
        print!("{:?}/{} ", value.name(), value.born());
    }
    for since in [0, looks.serial() - 1, looks.serial(), u64::MAX] {
        print!("|");
        for change in looks.publication_changes(since) {
            print!("{:?} {:?} ", change.name(), change.value());
        }
    }
    println!();
}
mod loans;
fn main() {
    loans::check();
    let mut game = Sim::new::<Board>((), 1, Identity::default()).unwrap();
    let mut history = Vec::new();
    for i in 0..64 {
        game.edit(|w| w.resource_mut::<Round>().0 = i * 13 + 31);
        game.present_all(&Settings::default()).unwrap();
        trace(game.looks());
        history.push(game.looks().clone());
    }
    for looks in history.iter().rev() {
        trace(looks);
    }
}

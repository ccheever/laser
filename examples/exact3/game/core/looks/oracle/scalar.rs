use exact_game_core::*;

#[derive(Clone, Copy, PartialEq, Debug)]
struct Score(u32);
#[derive(Clone, Copy, Default, PartialEq, Debug, Data)]
struct InputScore(u64);
components! { resources: [InputScore], looks: [Score], }
const KEY: Publication<u32> = Publication::named("score");
struct ScoreGame;
impl Game for ScoreGame {
    type Args = ();
    fn registration() -> Registration {
        Registration::new().list(list()).list(publish::list())
    }
    fn setup(w: &mut World, _: &()) { w.insert_resource(InputScore(0)); }
    fn tick(_: &mut World, _: &Input, _: &()) {}
    fn present(w: &Read, p: &mut Present, _: &Settings) {
        let v = w.resource::<InputScore>().0;
        p.global(|out| {
            if let Ok(word) = u32::try_from(v) {
                out.instance("score").look(Score(word));
                out.look(Publish::new(KEY, &word));
            }
        });
    }
}
const NONE: u64 = u64::MAX;
const REMOVED: u64 = NONE - 1;
fn main() {
    let mut game = Sim::new::<ScoreGame>((), 1, Identity::default()).unwrap();
    for edit in [NONE, 0, 0, 7, 7, 12, 13, 14, NONE, NONE, NONE, 14, 4294967295, 0, NONE, 0] {
        game.edit(|w| w.resource_mut::<InputScore>().0 = edit);
        game.present(&Settings::default());
        let looks = game.looks();
        let (current, before) = looks.instances::<Score>().next().map_or((NONE, NONE), |(key, _)| {
            let (now, old) = looks.row::<Score>(key).unwrap();
            (now.0 as u64, old.map_or(NONE, |v| v.0 as u64))
        });
        let value = looks.read_publication(KEY).unwrap().map_or(NONE, u64::from);
        let born = looks.publication("score").map_or(0, Publish::born);
        let mut history = [NONE; 2];
        for (i, c) in looks.publication_changes(0).enumerate() {
            assert_eq!(c.name(), "score");
            history[i] = c.bytes().map_or(REMOVED, |b| u32::from_le_bytes(b.try_into().unwrap()) as u64);
        }
        println!("{edit} {current} {before} {value} {born} {} {}", history[0], history[1]);
    }
}

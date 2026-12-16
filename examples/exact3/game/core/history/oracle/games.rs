// Record metadata and behavior from the original four Game bodies.
// The wrapper sees only public Sim results and the fixture's own rows.
fn registered<G: Game>(game: u32, start: G::Args, next: G::Args, read: fn(&Sim) -> u64) {
    fn hex(bytes: &[u8]) -> String {
        format!("x{}", bytes.iter().map(|b| format!("{b:02x}")).collect::<String>())
    }
    let reg = G::registration();
    let lists = reg.lists();
    let last = lists.last().unwrap();
    let name = if game == 0 { String::new() } else { format!("exact-game-core::{}", last.path) };
    let mut shape = data::Writer::new();
    G::Args::shape().encode(&mut shape);
    let initial = data::encode(&start);
    let change = data::encode(&next);
    let mut s = Sim::new::<G>(start, 1, Identity::default()).unwrap();
    s.hold_confirmation();
    let first = s.present(&Settings::default());
    let before = read(&s);
    s.input(InputEvent { at: Tick(1), player: Player(0), kind: InputKind::Arguments(change.clone()) }).unwrap();
    s.step(3);
    let frame = s.present(&Settings::default());
    let value = read(&s);
    let cp = s.checkpoint();
    s.step(1);
    s.restore(&cp).unwrap();
    assert_eq!(read(&s), value);
    assert_eq!(s.tick().0, 3);
    println!("game {game} {} {} {} {} {} {} {} {} {} {before} {value} {} {}",
        hex(name.as_bytes()), lists.len(), last.id.0, last.columns.len(), last.looks.len(),
        last.resources.len(), hex(shape.as_bytes()), hex(&initial), hex(&change), first.added, frame.changed);
}

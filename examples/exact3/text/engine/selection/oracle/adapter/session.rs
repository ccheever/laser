extern crate te_selection;
type Selection = te_selection::host::Session;

fn selection_open() -> Selection {
    let mut owner=Selection::new(1).unwrap();
    owner.create(0).unwrap();
    owner
}

mod app;

fn main() {
    let mut session = app::host::Session::new(1).unwrap();
    session.create(0).unwrap();
    assert!(session.add(0).unwrap());
}

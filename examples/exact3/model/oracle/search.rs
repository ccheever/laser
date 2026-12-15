include!("subject.rs");
fn main() {
    let mut states = 0;
    let mut edges = 0;
    for app in Fixture::ALL {
        let factory = |press| Subject::new(app, press, 100, 0);
        let expected = app
            .setup()
            .iter()
            .map(|c| c.to_text() + "\n")
            .collect::<String>();
        assert_eq!(run("", 10, app as u32, 100), expected);
        let result = search::exhaustive(&factory, app, 3);
        assert_eq!(result.failure, None, "{app:?}");
        assert_eq!(result.bound, 3);
        let rust = search::exhaustive(&|press| Model::new(app, 100, press), app, 3);
        assert_eq!(result, rust);
        states += result.states;
        edges += result.transitions;
        let random = search::random(&factory, app, 0x1234, 80);
        assert_eq!(random.failure, None);
        assert_eq!(random, search::random(&factory, app, 0x1234, 80));
        assert_eq!(
            random,
            search::random(&|press| Model::new(app, 100, press), app, 0x1234, 80)
        );
        println!(
            "{app:?} {} states {} transitions",
            result.states, result.transitions
        );
    }
    println!("matched {states} states {edges} transitions and 10 seeded 80-step walks twice");
}

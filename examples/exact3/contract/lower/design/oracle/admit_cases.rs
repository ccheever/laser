#[test]
fn design_admission_vectors() {
    #[derive(Default)]
    struct Capture(LowerCx, Vec<LowerError>);
    impl Refusals for Capture {
        fn push(&mut self, e: LowerError) {
            self.1.push(e);
        }
        fn span(&self, _: &Origin, line: u32, col: u32) -> Span {
            Span::point(line, col)
        }
    }
    impl Sink for Capture {
        fn said(&self, _: Span, _: &str) -> bool {
            false
        }
        fn plan(&mut self, _: &[ThemeEntry], _: &forma::Folding) {}
        fn stacks(&mut self, entries: &[ThemeEntry]) -> Vec<String> {
            entries.iter().map(|e| e.value.clone()).collect()
        }
        fn cx(&mut self) -> &mut LowerCx {
            &mut self.0
        }
    }
    for name in RESERVED.iter().copied().chain([
        "ToP",
        "NOT-RESERVED",
        "nonee",
        "ink",
        "label",
        "symbol",
        "link",
        "-exact-link",
        "LinkText",
        "Canvas",
        "AccentColor",
        "accentcolor",
    ]) {
        for host in [
            "-exact-label",
            "-exact-link",
            "AccentColor",
            "-exact-symbol",
            "link",
            "other",
        ] {
            let role = role_named(name);
            let mut capture = Capture::default();
            let ok = admitted(
                &mut capture,
                name,
                role.as_ref(),
                &forma::Folded::Host(forma::Host::Role(host.to_owned())),
                (1, 2),
                &Origin::File(8),
            );
            let answer = capture.1.first().map(|e| (e.id, &e.message));
            assert_eq!(ok, answer.is_none());
            println!(
                "DESIGN {}",
                serde_json::json!(["admit", name, host, role.map(|r| r.0), answer])
            );
            if !name.eq_ignore_ascii_case("AccentColor") {
                break;
            }
        }
    }
}

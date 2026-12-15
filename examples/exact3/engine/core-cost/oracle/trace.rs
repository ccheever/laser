struct Driver<E>(E, String);
type Run = String;
impl<E> Driver<E> {
    fn new(e: E) -> Self {
        Self(e, String::new())
    }
    fn open(&mut self, url: &str) {
        self.1.push(match url {
            "/" => 'o',
            "/notes/1" => 'd',
            "/nowhere" => 'm',
            _ => panic!(),
        })
    }
    fn press(&mut self, id: &str) {
        self.1.push(match id {
            "row-1" => '1',
            "row-2" => '2',
            "save" => 's',
            "not-found-home" => 'h',
            _ => panic!(),
        })
    }
    fn type_into(&mut self, id: &str, text: &str) {
        assert_eq!(id, "title");
        self.1.push(match text {
            "Typed" => 'T',
            "Note 1x" => 't',
            _ => panic!(),
        })
    }
    fn back(&mut self) {
        self.1.push('b')
    }
    fn reply(&mut self, url: &str, answer: Answer<'_>, again: bool) {
        self.1.push(match (url, answer, again) {
            ("/notes", Answer::Ok(p), true) if p == list(3, false) => 'D',
            ("/notes", Answer::Ok(p), false) if p == list(3, false) => 'l',
            ("/notes", Answer::Ok(p), false) if p == list(3, true) => 'x',
            ("/notes", Answer::Ok(br#"[{"id":1,"title":7}]"#), false) => '?',
            ("/notes/1", Answer::Ok(ONE), false) => 'a',
            ("/notes/1", Answer::Ok(ONE_X), false) => 'A',
            ("/notes/2", Answer::Ok(br#"{"id":2,"title":"Note 2"}"#), false) => 'c',
            ("/notes/1", Answer::Status(503), false) => 'f',
            ("/notes/1", Answer::Status(500), false) => 'F',
            ("/notes/1", Answer::Failed(FailureKind::Network), false) => 'E',
            _ => panic!(),
        });
    }
    fn finish(self) -> String {
        self.1
    }
}
fn main() {
    let p = exact_core_cost::decode(exact_core_cost::product::notes::BYTES);
    for name in SCHEDULES {
        println!(
            "{name} {}",
            schedule(exact_core_cost::core(&p).unwrap(), name, 3)
        );
    }
}

// The recording Foundation stub uses Rc for a retained SDK object. A list
// iterator keeps that retain alive and records every next() request.
type Retained<T> = Rc<T>;
trait IntoIterator {
    fn into_iter(self) -> impl Iterator<Item = Object>;
}
impl IntoIterator for Retained<objc2_foundation::NSArray> {
    fn into_iter(self) -> impl Iterator<Item = Object> {
        let mut index = 0;
        std::iter::from_fn(move || {
            let item = self.1.get(index);
            record(
                self.0,
                7,
                item.map_or(0, |o| 1 + u64::from(o.is::<NSError>())),
            );
            index += 1;
            item.cloned()
        })
    }
}

fn trace(error: NSError) {
    let expected = reference::consumed_payload_refusal(&error);
    let requests = TRACE.take();
    let observed = adapter::consumed_payload_refusal(&error);
    assert_eq!(TRACE.take(), requests);
    let mode = std::env::args().nth(1).unwrap();
    let answer = if mode == "stock" { expected } else { observed };
    assert_eq!(
        answer,
        mode == "ordinary" && expected,
        "stock result: consumed_payload_refusal"
    );
    print!("error {}", u8::from(expected));
    for (d, r, n) in requests {
        print!(" {d} {r} {n}");
    }
    println!();
}

// Exercise argument inputs whose Rust cases do not call Sim::input.
// Include the test's actual codecs so this oracle follows their evolution.
include!(env!("QUEUE_CURRENT"));

#[test]
fn harvest_normalized() {
    let path = std::env::var("QUEUE_NORMALIZED").unwrap();
    let mut w = data::Writer::new();
    for paused in [true, false] {
        for allow in [false, true] {
            let args = Canonical(Fields { paused, allow });
            let raw = data::encode(&args);
            let decoded = data::decode::<Canonical>(&raw).unwrap();
            let plain = Sim::new::<Normalized>(args.clone(), 0, Identity::default()).unwrap();
            let supplied = Sim::new_with::<Normalized>(
                args.clone(),
                0,
                Identity::default(),
                &Content::default(),
                &[],
            )
            .unwrap();
            w.bytes(&raw);
            w.bytes(&data::encode(&decoded));
            w.bool(plain.is_paused());
            w.bool(supplied.is_paused());
            let mut wire = data::Wire::default();
            Canonical::shape()
                .evolved(&AddedCanonical::shape(), 0, &mut wire)
                .unwrap();
            let evolved = AddedCanonical::decode(&mut data::Reader::evolving(&raw, &wire)).unwrap();
            w.bytes(&data::encode(&evolved));
            let mut converted = data::Writer::new();
            Canonical::shape()
                .convert(
                    &AddedCanonical::shape(),
                    &mut data::Reader::new(&raw),
                    &[],
                    &mut data::Bytes::Write(&mut converted),
                    &mut Vec::new(),
                )
                .unwrap();
            w.bytes(converted.as_bytes());
            let mut bypass =
                Sim::new::<Normalized>(Canonical::default(), 0, Identity::default()).unwrap();
            let _guard = bypass.record_inputs();
            bypass.inject(Fault::KeepGivenArguments);
            bypass.set_args(args);
            w.bool(bypass.is_paused());
            w.u64(bypass.input_cursor() as u64);
            w.bytes(&data::encode(&bypass.holding()));
        }
    }
    let text: String = w.as_bytes().iter().map(|b| format!("{b:02x}")).collect();
    std::fs::write(path, text + "\n").unwrap();
}

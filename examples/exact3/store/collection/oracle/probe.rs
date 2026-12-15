#[derive(Default)]
struct Calls {
    asked: std::cell::Cell<Asked>,
}
impl Calls {
    /*asked*/
}
#[derive(Default)]
struct Total {
    given: Given,
}
impl Total {
    fn add(&mut self, commit: &Total) { /*totals*/
    }
}
struct Arrival {
    arrival: u64,
}
pub fn cases() {
    use exact_store_api::Operation;
    for (group,words) in [
        Layout::ALL.map(Layout::name).to_vec(),
        [Shape::Small,Shape::Large,Shape::Mixed].map(Shape::name).to_vec(),
        Edit::ALL.map(Edit::name).to_vec(),
        Backend::ALL.map(Backend::name).to_vec()
    ].into_iter().enumerate() {
        for (tag,word) in words.into_iter().enumerate(){
            vector("probe_tag",&[&[group as u8,tag as u8],word.as_bytes()])
        }
        for word in ["","other","Inline","body "]{
            vector("probe_tag",&[&[group as u8,255],word.as_bytes()])
        }
    }
    for layout in Layout::ALL {
        let d=layout.schema();
        let mut v=vec![layout as u8];
        for w in crate::positions::catalog(d.collections,d.sources){v.extend(w.to_be_bytes())}
        vector("probe_schema",&[&v])
    }
    for first in [0, 11, 24_000, u32::MAX as usize] {
        for width in [1,10,100,u32::MAX as usize+1]{
            let d=demand(first,width);
            let Anchor::At(at)=d.anchor else{panic!()};
            let Value::Text(ref key)=at.identity.key[0] else{panic!()};
            vector("probe_demand",&[&(first as u64).to_be_bytes(),&(width as u64).to_be_bytes(),&d.collection.to_be_bytes(),&d.before.to_be_bytes(),&d.after.to_be_bytes(),key.as_bytes()])
        }
    }
    for id in [0usize, 1, 15, 251, 987654321] {
        for (tag, shape) in [Shape::Small, Shape::Large, Shape::Mixed]
            .into_iter()
            .enumerate()
        {
            let mut state = Version::default();
            for edit in [
                Edit::Same,
                Edit::Field,
                Edit::Resize,
                Edit::Body,
                Edit::Resize,
            ] {
                state.edit(edit, id);
                let row = state.row(shape, id);
                let [Value::Text(text), Value::Unsigned(number), Value::Bytes(data)] =
                    row.fields.as_slice()
                else {
                    panic!()
                };
                let size = data.len();
                let r = span(id..id + 1, 252);
                let edges = matches!(r.lo, Cut::Low) as u8 + 2 * matches!(r.hi, Cut::High) as u8;
                let mut bytes = vec![tag as u8, edit as u8, text.len() as u8, edges];
                for v in [
                    id as u64,
                    *number,
                    state.body.into(),
                    state.extra as u64,
                    size as u64,
                    shape.chunk(false) as u64,
                    shape.chunk(true) as u64,
                ] {
                    bytes.extend(v.to_be_bytes());
                }
                vector(
                    "probe_row",
                    &[&bytes, text.as_bytes(), &data[..16], &data[size - 16..]],
                );
            }
        }
        let index = id;
        let width = 100;
        let rows = 3000;
        let i = 99;
        /*id*/
        let duration = Duration::new(index as u64, 234567890);
        vector(
            "probe_drive",
            &[
                &(index as u64).to_be_bytes(),
                &(id as u64).to_be_bytes(),
                &ns(duration).to_be_bytes(),
                &token(index),
            ],
        );
    }
    let calls = Calls::default();
    let mut totals = Total::default();
    for i in 0..12u8 {
        let key = vec![67, 1, 0, 0, 0, 0, i, 5];
        let put = i % 2 == 0;
        let op = if put {
            Operation::Put(key.clone(), vec![5; i as usize])
        } else {
            Operation::Delete(key.clone())
        };
        let batch = Batch::new([op]).unwrap();
        let given = Given::count(&batch);
        totals.add(&Total { given });
        calls.ask(i as u64, 1, 2);
        let asked = calls.asked.get();
        let mut bytes = vec![put as u8];
        bytes.extend(key);
        for v in [
            totals.given.puts,
            totals.given.key_bytes,
            totals.given.value_bytes,
            totals.given.deletes,
            totals.given.fields,
            asked.gets,
            asked.ranges,
            asked.keys,
        ] {
            bytes.extend(v.to_be_bytes());
        }
        let worker = [1, 4, 6, 11];
        let reply = Arrival { arrival: i as u64 };
        let mut first = 0;
        /*first*/
        bytes.push(first as u8);
        vector("probe_counts", &[&[i], &bytes]);
    }
}

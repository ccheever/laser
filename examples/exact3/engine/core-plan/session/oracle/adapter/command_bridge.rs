type Command = (String, Vec<super::Value>);

#[derive(Default)]
pub(super) struct Commands {
    // Only the borrowed commands() surface needs a materialized view.
    view: core::cell::OnceCell<Box<[Command]>>,
    loans: Option<Box<alloc::collections::BTreeMap<u64, Vec<super::Value>>>>,
}

// These views borrow the K reply through the last copy. The native
// adapter owns only the strings and typed values Rust callers borrow.
fn queue_bytes(words: &[u64], first: u64, length: u64) -> Vec<u8> {
    let mut bytes = vec![0; usize::try_from(length).unwrap()];
    assert!(native::ffi::cp_view_copy(words, first.try_into().unwrap(), &mut bytes).unwrap());
    bytes
}

fn queue_view(words: &[u64], mode: u32) -> impl Iterator<Item = [u64; 7]> + '_ {
    let mut cursor = [0; 7];
    core::iter::from_fn(move || {
        match native::ffi::cp_view_step(mode, words, &mut cursor).unwrap() {
            1 => Some(cursor),
            2 => None,
            code => panic!("malformed queue view {code}"),
        }
    })
}

fn queue_name(words: &[u64], row: &[u64; 7]) -> String {
    String::from_utf8(queue_bytes(words, row[1], row[2])).unwrap()
}

impl Port {
    pub(super) fn enqueue(&self, cache: &mut Commands, rows: &[Command], append: bool) {
        use super::Value;
        if rows.is_empty() { return; }
        let mut bytes = Vec::new();
        let mut sizes = Vec::with_capacity(rows.len()*2);
        for (name, args) in rows {
            bytes.extend_from_slice(name.as_bytes());
            sizes.push((name.len() as u64) << 32 | args.len() as u64);
            let start = bytes.len();
            let mut left = 65531;
            if args.len() <= left && args.iter().all(|arg| fits_loan(arg, &mut left, 31)) {
                bytes.extend(Value::list(args.clone()).to_bytes());
                sizes.push((bytes.len()-start) as u64);
            } else if let Some(id) = args.first().and_then(Value::as_str) {
                bytes.extend_from_slice(id.as_bytes());
                sizes.push((id.len() as u64+1)<<32);
            } else {
                sizes.push(0);
            }
        }
        let mut reply = vec![0; rows.len()+1];
        reply[0] = append.into();
        assert_eq!(self.0.borrow_mut().send(0,120,&bytes,&sizes,&mut reply).unwrap(),0);
        cache.view.take();
        for (&loan, (_, args)) in reply[1..].iter().zip(rows) {
            if loan!=0 { assert!(cache.loans.get_or_insert_with(Default::default).insert(loan,args.clone()).is_none()); }
        }
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K enqueue {} {} {}", append as u8, rows.len(),
                reply[1..].iter().filter(|v| **v!=0).count());
        }
    }

    fn command_words(&self, mode: u64) -> Vec<u64> {
        let mut reply = vec![0; 24];
        loop {
            reply[0] = mode;
            assert_eq!(self.0.borrow_mut().send(0,121,&[],&[],&mut reply).unwrap(),0);
            let size = reply[0] as usize;
            if size <= reply.len() {
                reply.truncate(size);
                return reply;
            }
            reply.resize(size,0);
        }
    }

    pub(super) fn predicates(&self, mut pred: impl FnMut(&str, usize)->bool) -> Vec<u64> {
        let reply = self.command_words(2);
        let words = &reply[2..];
        let answers: Vec<_> = queue_view(words, 1)
            .map(|row| u64::from(pred(&queue_name(words, &row), row[3] as usize)))
            .collect();
        assert_eq!(answers.len() as u64, reply[1]);
        answers
    }

    fn materialize(&self, mode: u64, mut loan: impl FnMut(u64)->Vec<super::Value>) -> Vec<Command> {
        let reply = self.command_words(mode);
        let words = &reply[2..];
        let rows: Vec<_> = queue_view(words, 2).map(|row| {
            let name = queue_name(words, &row);
            let arity = row[3] as usize;
            let id = row[4];
            let args = if id==0 {
                let wire = queue_bytes(words, row[5], row[6]);
                let super::Value::List(items) = super::Value::from_bytes(&wire).unwrap() else {unreachable!()};
                items.iter().cloned().collect()
            } else {
                assert_eq!(row[6],0);
                loan(id)
            };
            assert_eq!(args.len(),arity);
            (name,args)
        }).collect();
        assert_eq!(rows.len() as u64, reply[1]);
        rows
    }

    pub(super) fn commands<'a>(&self, cache: &'a Commands) -> &'a [Command] {
        cache.view.get_or_init(|| self.materialize(0,|id|cache.loans.as_ref().unwrap()[&id].clone()).into_boxed_slice())
    }

    pub(super) fn drain(
        &self, cache: &mut Commands, mode: u64, key: &str, answers: &[u64],
    ) -> Vec<Command> {
        let mut size = [2,0];
        assert_eq!(self.0.borrow_mut().send(0,121,&[],&[],&mut size).unwrap(),0);
        let mut order = vec![0;size[1] as usize+1];
        order[0] = mode;
        assert_eq!(self.0.borrow_mut().send(0,48,key.as_bytes(),answers,&mut order).unwrap(),0);
        let count = order[0] as usize;
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            if mode == 2 {
                std::eprintln!("K drain {} selected {count}", size[1]);
            } else {
                std::eprintln!("K queue {mode} {} selected {count}", size[1]);
            }
        }
        if count==0 { return Vec::new(); }
        cache.view.take();
        let rows = self.materialize(1,|id|cache.loans.as_mut().unwrap().remove(&id).unwrap());
        assert_eq!(rows.len(),count);
        assert_eq!(self.call(122,&mut [0;10]),0);
        rows
    }
}

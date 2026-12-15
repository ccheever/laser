// Intercept only the table call boundary in the private module.
// Run the reference rewrite on the original pages and arguments.
use super::super::parts::table::{Pages, Ref, Table as ReferenceTable};
struct Table<P>(ReferenceTable<P>);
thread_local! {
    static EDITS: std::cell::RefCell<Vec<(Vec<Vec<u8>>,Vec<Part>)>> = const {std::cell::RefCell::new(Vec::new())};
}
impl<P: Pages> Table<P> {
    fn new(io: P) -> Self {
        Self(ReferenceTable::new(io))
    }
    fn rewrite(
        &mut self,
        root: Option<Ref>,
        remove: &[Vec<u8>],
        insert: &[Part],
    ) -> Result<Option<Ref>, Refusal> {
        EDITS.with(|log| log.borrow_mut().push((remove.to_vec(), insert.to_vec())));
        self.0.rewrite(root, remove, insert)
    }
}

fn merge_slices() {
    use super::{case, example, Fixture, RunFile};
    for i in 0..32usize {
        let mut native = example();
        let p = native.parts.as_mut().unwrap();
        let mut files = Fixture::new();
        p.files.insert(12, RunFile::stated(12, 33, 4096, 0));
        p.streams[1].open = Some(12);
        let mut out = p.appends(1, 111);

        let mut lists = vec![];
        let mut tails = vec![];
        let stop = i % 8 >= 4;
        let mode = i % 4;
        let begin = usize::from(i >= 16);
        let total = if i % 16 < 8 { 1 } else { 2 };
        for j in 0..begin + total {
            let first = Part {
                file: 9,
                offset: (j + 1) as u64 * 4096,
                length: 4096,
                first: vec![10],
                last: vec![10],
                rows: 1,
                ..Default::default()
            };
            let mut list = vec![first.clone()];
            if stop && mode == 0 && j >= begin {
                list[0].last = vec![14];
                list[0].rows = 2;
                tails.push(Some(Part {
                    first: vec![14],
                    last: vec![14],
                    ..first.clone()
                }));
            } else if j >= begin {
                tails.push(None);
            }
            if stop && mode == 3 {
                list.push(Part {
                    file: 10,
                    first: vec![20],
                    last: vec![20],
                    ..first.clone()
                });
            }
            p.opened.get_mut().insert(
                (first.file, first.offset),
                Rc::new(crate::run::block_fixture::run()),
            );
            let io = PageIo {
                parts: p,
                files: &mut files,
                out: Some(&mut out),
            };
            let root = Table::new(io).rewrite(None, &[], &list).unwrap().unwrap();
            let run = p.run_of(&mut files, root, list.clone()).unwrap();
            p.list.push(run);
            lists.push(Rc::new(list));
        }
        let job = Job {
            frozen: false,
            from: begin,
            to: begin + total,
        };
        let output = match mode {
            0 => vec![],
            1 => vec![lists[begin][0].clone()],
            2 => vec![lists[begin + total - 1][0].clone()],
            _ => vec![Part {
                file: 11,
                ..lists[begin][0].clone()
            }],
        };
        let mut ending = Ending::new(Written {
            output: output.clone(),
            stopped: stop.then_some(vec![10]),
            kept: vec![1],
            changes: vec![],
        });
        ending.tails = tails.clone();
        EDITS.with(|log| log.borrow_mut().clear());
        let starts = vec![0; total];
        assert!(p
            .merge_end(&mut files, &lists, job, &starts, None, ending, &mut out)
            .unwrap());
        let edits = EDITS.take();
        assert_eq!(edits.len(), total);
        case("slicecopy", i);
        println!("\tvar state: FixedArray[u32,3]=fixed_new()\n\tvar hash: FixedArray[u64,4]=fixed_new()\n\tvar places: FixedArray[u64,2]=fixed_new()");
        if let Some(q) = output.first() {
            println!("\tplaces[0]={}\n\tplaces[1]={}", q.file, q.offset);
        }
        println!("\tif not sw_slice_map(edit state: state.as_mut_slice(), edit pins: hash.as_mut_slice(), places: places.as_slice().take({})): return false",2*output.len());
        for k in 0..total {
            let q = &lists[begin + k][0];
            let cached = p.opened.borrow().contains_key(&(q.file, q.offset));
            let unchanged = !edits[k].0.contains(&q.first);
            let (tail, within) = tails[k]
                .as_ref()
                .map_or((0, 0), |q| (u64::from(q.file) + 1, q.offset));
            let op = if unchanged {
                0
            } else if cached {
                1
            } else {
                2
            };
            println!("\tif sw_slice_remove(state: state.as_slice(), pins: hash.as_slice(), file: {}, offset: {}, whole: false, oldest: {}, tail: {tail}, within: {within})!={op}: return false",q.file,q.offset,k+1==total);
        }
        if let Some(q) = output.first() {
            let last = &lists[begin + total - 1][0];
            let unchanged = !edits[total - 1].1.contains(q);
            assert!(p
                .list
                .last()
                .unwrap()
                .held
                .borrow()
                .as_ref()
                .unwrap()
                .contains(q));
            println!("\tvar taken: FixedArray[u32,3]=fixed_new()\n\tvar old: FixedArray[u64,4]=fixed_new()\n\tplaces[0]={}\n\tplaces[1]={}",last.file,last.offset);
            println!("\tif not sw_slice_map(edit state: taken.as_mut_slice(), edit pins: old.as_mut_slice(), places: places.as_slice()): return false");
            println!("\tif sw_slice_output(state: taken.as_slice(), pins: old.as_slice(), file: {}, offset: {}, oldest: true)!={}: return false",q.file,q.offset,if unchanged{1}else{2});
        }
        let to = p.merging().map_or(u32::MAX, |m| m.to as u32);
        println!(
            "\treturn sw_slice_more(stopped: {stop}, start: {begin}, kept: {})=={to}",
            p.list.len() - begin
        );
    }
    for i in 0..8 {
        let mut native = example();
        let p = native.parts.as_mut().unwrap();
        p.read.set(524288);
        p.call_from = 0;
        let mut host = Fixture::new();
        let stop = i % 2 == 0 || i == 7;
        let crosses = i >= 4 && i != 7;
        let list = Rc::new(vec![Part {
            file: 8,
            offset: 4096,
            length: 4096,
            first: vec![7],
            last: vec![if crosses { 12 } else { 9 }],
            rows: 1,
            ..Default::default()
        }]);
        let mut ending = Ending::new(Written {
            stopped: stop.then_some(vec![10]),
            output: vec![],
            kept: vec![],
            changes: vec![],
        });
        let starts = vec![0; i % 4];
        let lists = vec![list; 2];
        let ready = p
            .read_tails(&mut host, &lists, &starts, &mut ending)
            .unwrap();
        case("slicetail", i);
        println!("\tvar n: u32=0\n\tvar ready=true\n\tfor j in 0..<4:");
        println!("\t\tlet at=sw_slice_pending(stopped: {stop}, whole: false, lists: 2, starts: {}, finished: n)",starts.len());
        println!("\t\tif at==SW_NONE: break\n\t\tif at!=n: return false");
        println!("\t\tlet op=sw_slice_read(crosses: {crosses}, ready: false)\n\t\tif op==1:\n\t\t\tready=false\n\t\t\tbreak\n\t\tn+=1");
        println!("\treturn ready=={ready} and n=={}", ending.tails.len());
    }
}

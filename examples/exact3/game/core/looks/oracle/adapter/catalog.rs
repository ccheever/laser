use crate::gc::{GcPublicationDirectory, GcPublicationType, GdsGraph};

// Rust supplies the concrete Data declaration and the typed decoder.
// Its wire form alone omits the names needed for shape equality.
#[derive(PartialEq, Eq)]
struct Input {
    wire: Vec<u8>,
    names: Vec<u8>,
    types: Vec<u8>,
}
impl Input {
    fn new(shape: &data::Shape) -> Self {
        let mut writer = data::Writer::new();
        shape.encode(&mut writer);
        let mut d = Declaration::default();
        d.emit(shape, "", 0);
        let mut input = Self {
            wire: writer.into_bytes(),
            names: Vec::new(),
            types: Vec::new(),
        };
        fn put(buf: &mut Vec<u8>, name: &[u8]) {
            buf.extend_from_slice(&u32::try_from(name.len()).unwrap().to_le_bytes());
            buf.extend_from_slice(name);
        }
        for (f, n) in d.fields.iter().zip(d.nodes.chunks_exact(3)) {
            let at = f.first as usize;
            let mid = at + f.size as usize;
            let ty = &d.names[mid..mid + f.type_size as usize];
            if n[0] == 17 {
                put(&mut input.names, ty);
                put(&mut input.types, &[]);
            } else {
                put(&mut input.names, &d.names[at..mid]);
                put(&mut input.types, ty);
            }
        }
        input
    }
}

// One slot for the supplied custom decoder and one per built-in operation.
fn decoder<T: Data>() -> u32 {
    T::__look_layout().map_or(1, |(tag, array, _)| 2 + tag + 11 * u32::from(array))
}

#[derive(Clone)]
struct Index {
    words: Vec<u64>,
    text: Vec<u8>,
}
#[derive(Clone)]
struct Catalog {
    state: GcPublicationDirectory,
    index: RefCell<Index>,
    rows: Vec<GcPublicationType>,
    graph: GdsGraph,
    words: Vec<u64>,
    heap: Vec<u8>,
}
impl Catalog {
    fn new() -> Self {
        Self {
            state: gc::gc_looks_catalog().unwrap(),
            index: RefCell::new(Index {
                words: vec![0; 6],
                text: Vec::new(),
            }),
            rows: Vec::new(),
            graph: GdsGraph::default(),
            words: Vec::new(),
            heap: Vec::new(),
        }
    }
    fn candidate(&self, strings: &[&'static str]) -> Self {
        let mut next = Self::new();
        next.graph = self.graph;
        next.words = self.words.clone();
        next.heap = self.heap.clone();
        let index = next.index.get_mut();
        index.words.resize(6 + 3 * strings.len(), 0);
        index.text.resize(strings.iter().map(|s| s.len()).sum(), 0);
        next.rows
            .resize(self.rows.len(), GcPublicationType::default());
        for (i, &old) in self.rows.iter().enumerate() {
            let name = strings[old.name as usize];
            let at = gc::gc_looks_rebind(
                &mut next.state,
                &mut index.words,
                &mut index.text,
                &mut next.rows,
                name.as_bytes(),
                next.graph,
                &next.words,
                old,
            )
            .unwrap();
            assert_eq!(at as usize, i);
        }
        next
    }
    fn bind(&mut self, name: &str, input: &Input, codec: u32) -> u32 {
        let index = self.index.get_mut();
        index.words.resize(9 + 3 * self.state.names as usize, 0);
        index.text.resize(index.words[1] as usize + name.len(), 0);
        self.words
            .resize(self.graph.words as usize + 12 + 8 * input.wire.len(), 0);
        self.heap.resize(
            self.graph.bytes as usize + input.names.len() + input.types.len(),
            0,
        );
        self.rows.push(GcPublicationType::default());
        let id = gc::gc_looks_register(
            &mut self.state,
            &mut index.words,
            &mut index.text,
            &mut self.rows,
            name.as_bytes(),
            &mut self.graph,
            &mut self.words,
            &mut self.heap,
            &input.wire,
            &input.names,
            &input.types,
            codec,
        )
        .unwrap();
        assert_ne!(id, u32::MAX);
        self.rows.truncate(self.state.count as usize);
        self.words.truncate(self.graph.words as usize);
        self.heap.truncate(self.graph.bytes as usize);
        id
    }
    fn freeze(&mut self) {
        assert!(
            gc::gc_looks_freeze(&mut self.state, &self.index.get_mut().words, &self.rows).unwrap()
        );
    }
    fn get(&self, name: &str) -> Option<usize> {
        let mut table = self.index.borrow_mut();
        let Index { words, text } = &mut *table;
        let key = gc::gc_looks_registered(self.state, words, text, name.as_bytes()).unwrap();
        (key != u32::MAX).then_some(key as usize)
    }
    fn select(&self, published: u32, requested: u32) -> u64 {
        gc::gc_looks_reader(
            self.state,
            &self.rows,
            self.graph,
            &self.words,
            &self.heap,
            published,
            requested,
        )
        .unwrap()
    }
    fn sidecar<T: Data>(name: &'static str) -> (&'static str, data::Shape) {
        let shape = T::shape();
        let mut table = Self::new();
        let input = Input::new(&shape);
        let id = table.bind(name, &input, decoder::<T>());
        table.freeze();
        let mut wire = vec![0; input.wire.len()];
        let n = gc::gc_looks_sidecar(
            table.state,
            &table.rows,
            table.graph,
            &table.words,
            id,
            &mut wire,
        )
        .unwrap();
        assert_eq!(n as usize, input.wire.len());
        assert_eq!(wire, input.wire);
        let index = table.get(name).unwrap();
        ([name][index], shape)
    }
}

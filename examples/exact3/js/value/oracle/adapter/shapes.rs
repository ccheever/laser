impl PartialEq for RecordFields {
    fn eq(&self, other: &Self) -> bool {
        Shape::Record(self.clone()) == Shape::Record(other.clone())
    }
}

impl PartialEq for Shape {
    fn eq(&self, other: &Self) -> bool {
        bridge::same_shape(self, other)
    }
}

pub struct PlanShapes<'a> {
    _plan: &'a Plan,
    spec: Vec<u8>,
    memo: Vec<u8>,
    handles: Vec<Option<Arc<Shape>>>,
    count: usize,
}
impl<'a> PlanShapes<'a> {
    pub fn new(plan: &'a Plan) -> Self {
        Self {
            _plan: plan,
            spec: table::table(plan),
            memo: vec![],
            handles: vec![None; plan.types.len()],
            count: 0,
        }
    }
    pub fn constructions(&self) -> usize {
        self.count
    }
    pub fn shape(&mut self, ty: TypesId) -> Result<Shape, String> {
        use bridge::{bytes, call, take, word};
        let result = call(|dst| k::jv_shapes(&self.spec, &self.memo, ty.0, dst).unwrap())?;
        let mut s = &result[..];
        self.count = word(&mut s);
        self.memo = bytes(&mut s).to_vec();
        for _ in 0..word(&mut s) {
            let id = word(&mut s);
            let get = |s: &mut &[u8]| self.handles[word(s)].as_ref().unwrap().clone();
            let handle = match take(&mut s, 1)[0] {
                0 => Shape::Unit,
                1 => Shape::Bool,
                2 => Shape::Number,
                3 => Shape::String,
                4 => Shape::List(get(&mut s)),
                8 => Shape::Option(get(&mut s)),
                5 => Shape::record(
                    (0..word(&mut s))
                        .map(|_| {
                            let child = get(&mut s);
                            (
                                String::from_utf8(bytes(&mut s).to_vec()).unwrap(),
                                (*child).clone(),
                            )
                        })
                        .collect::<Vec<_>>(),
                ),
                _ => unreachable!(),
            };
            self.handles[id] = Some(Arc::new(handle));
        }
        if !s.is_empty() {
            return Err(String::from_utf8(s.to_vec()).unwrap());
        }
        Ok((**self.handles[ty.0 as usize].as_ref().unwrap()).clone())
    }
}

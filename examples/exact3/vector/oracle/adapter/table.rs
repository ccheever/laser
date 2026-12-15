#[derive(Default)]
struct Table {
    data: Vec<ffi::vector_Entry>,
    order: Vec<u32>,
}
impl Table {
    fn index(&mut self, unique: bool) {
        let n = self.data.len();
        self.order.resize(n, 0);
        let count =
            ffi::vector_order(&self.data, unique, &mut self.order, &mut vec![0; n]).unwrap();
        self.order.truncate(count as usize);
    }
    fn at(&self, key: u32) -> impl Iterator<Item = &ffi::vector_Entry> {
        let r = ffi::vector_entry_range(&self.data, &self.order, key).unwrap();
        self.order[(r as u32) as usize..(r >> 32) as usize]
            .iter()
            .map(|&i| &self.data[i as usize])
    }
    fn iter<'a>(&'a self, plan: &'a Plan) -> impl Iterator<Item = (u16, Value<'a>)> {
        self.order.iter().map(move |&i| {
            let row = &self.data[i as usize];
            (row.key as u16, unpack(plan, row))
        })
    }
}
fn unpack<'a>(plan: &'a Plan, row: &ffi::vector_Entry) -> Value<'a> {
    match row.tag {
        0 => Value::Bound,
        1 => Value::Num(f64::from_bits(row.payload)),
        2 => Value::Bool(row.payload != 0),
        3 => Value::Str(plan.str(exact_plan::StrId(row.payload as u32))),
        _ => unreachable!(),
    }
}
#[derive(Default)]
struct Bindings {
    props: Table,
    styles: Table,
}
fn bindings(plan: &Plan, site: u32) -> Bindings {
    let mut b = Bindings::default();
    for id in plan.node(NodesId(site)).bindings.iter() {
        let row = plan.binding(id);
        let table = match row.kind {
            BindingKind::Prop => &mut b.props,
            BindingKind::Style => &mut b.styles,
        };
        table.data.push(
            ffi::vector_binding(row.id.into(), id.0, plan.read_code(plan.code(row.expr)).0)
                .unwrap(),
        );
    }
    b.props.index(true);
    b.styles.index(true);
    b
}

#[derive(Default)]
struct Strings {
    table: Table,
    values: Vec<String>,
}
impl Strings {
    fn insert(&mut self, key: u32, s: String) {
        self.table.data.push(ffi::vector_Entry {
            key,
            source: self.values.len().try_into().unwrap(),
            tag: 3,
            payload: 0,
        });
        self.values.push(s);
    }
    fn get(&self, id: &PropId) -> Option<&String> {
        self.table
            .at(*id as u32)
            .next()
            .map(|r| &self.values[r.source as usize])
    }
    fn reasons(&self, site: u32) -> impl Iterator<Item = String> + '_ {
        self.table
            .at(site)
            .map(|r| self.values[r.source as usize].clone())
    }
}
fn number_text(n: f64) -> String {
    let mut bytes = [0; 350];
    let size = ffi::vector_geometry_text(n, &mut bytes).unwrap();
    String::from_utf8(bytes[..size as usize].to_vec()).unwrap()
}

impl CalcValue {
    pub fn compare(function: CalcFunction, arguments: Vec<Self>) -> Result<Self, &'static str> {
        Self::construct(Operation::Function(function), arguments)
    }
    pub fn binary(op: CalcOperator, left: Self, right: Self) -> Result<Self, &'static str> {
        Self::construct(Operation::Binary(op), vec![left, right])
    }
    fn construct(operation: Operation, arguments: Vec<Self>) -> Result<Self, &'static str> {
        let d = k::call(&validation(operation, &arguments));
        match d[0] {
            0 => Ok(Self::Compare(CalcComparison {
                operation,
                length_power: d[1] as i8,
                nodes: d[2] as usize,
                arguments,
            })),
            1 => Err("calc"),
            2 => Err("calc-type"),
            _ => unreachable!(),
        }
    }
    pub fn reads_basis(&self) -> bool {
        k::call(&program(self, &[10]))[3] != 0
    }
    #[cfg(test)]
    fn flatten(&self, into: &mut Vec<CalcExpression>) {
        into.extend(
            k::call(&program(self, &[15]))
                .chunks_exact(7)
                .map(k::expression),
        );
    }
}
#[cfg(test)]
fn header(operation: Operation, arguments: usize) -> CalcExpression {
    let mut a = vec![15];
    wire_op(&mut a, operation, &vec![CalcValue::Number(0.); arguments]);
    k::expression(&k::call(&a))
}
#[cfg(test)]
fn evaluate(
    entries: &[CalcExpression],
    at: usize,
    linear: &mut impl FnMut(CalcExpression) -> f64,
) -> (f64, usize) {
    let mut a = vec![16, at as u32];
    a.extend(entries.iter().copied().flat_map(k::expr));
    let schedule = k::call(&a);
    for &i in &schedule[1..] {
        let term = linear(entries[i as usize]);
        let start = 2 + i as usize * 7;
        a[start..start + 2].copy_from_slice(&k::bits(term));
    }
    a[0] = 14;
    let d = k::call(&a);
    assert_eq!(d[2] as usize, schedule.len() - 1);
    (k::float(&d), schedule[0] as usize)
}
impl CalcTable {
    pub fn insert_length(&mut self, value: CalcValue) -> Result<CalcId, &'static str> {
        self.install(value, true)
    }
    pub fn insert_value(&mut self, value: CalcValue) -> CalcId {
        self.install(value, false).unwrap()
    }
    fn install(&mut self, value: CalcValue, strict: bool) -> Result<CalcId, &'static str> {
        let mut a = vec![
            17,
            strict as u32,
            self.expressions.len().try_into().unwrap(),
            self.compare.is_some() as u32,
        ];
        k::rows(&mut a, self);
        wire_value(&mut a, &value);
        let d = k::call(&a);
        match d[0] {
            0 => (),
            1 => return Err("calc"),
            2 => return Err("calc-type"),
            _ => panic!("calc table exhausted"),
        }
        let id = CalcId(d[3]);
        assert_eq!(d.len(), 4 + 7 * d[1] as usize);
        self.expressions = d[4..].chunks_exact(7).map(k::expression).collect();
        if d[2] != 0 {
            self.compare = Some(resolve_comparison)
        }
        Ok(id)
    }
    pub fn upper_bound(&self, id: CalcId, largest: f64) -> f64 {
        let mut a = vec![12, id.0];
        a.extend(k::bits(largest));
        k::rows(&mut a, self);
        let d = k::call(&a);
        assert_eq!(d[2], 0, "calculation index out of bounds");
        k::float(&d)
    }
}
fn resolve_comparison(table: &CalcTable, id: CalcId, basis: LayoutUnit) -> f64 {
    let mut a = vec![13, id.0, k::raw(basis)];
    k::rows(&mut a, table);
    k::float(&k::call(&a))
}

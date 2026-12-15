// The private stamp fixture supplies one Add with one numeric column.
impl OriginState {
    pub(super) fn stamp_rows(
        &self,
        points: &mut [Point],
        rows: &[Value],
        field: usize,
        floor: f64,
    ) -> Result<(), &'static str> {
        use std::io::Write;
        fn number(points: &[Point]) -> u64 {
            let [Point::Add(row)] = points else { panic!() };
            let [Field::Number(n)] = row[..] else {
                panic!()
            };
            n.to_bits()
        }
        let input = number(points);
        let result = self.observed_stamp_rows(points, rows, field, floor);
        let c = self.counts();
        let mut line = format!(
            "{input} {} {} {} {}",
            floor.to_bits(),
            number(points),
            c.stamp_floor_reads,
            c.stamped_points
        );
        for r in rows {
            let Value::Record(f) = r else { panic!() };
            let Value::Number(n) = f[field] else { panic!() };
            line.push_str(&format!(" {}", n.to_bits()));
        }
        let mut f = std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(std::env::var("OS_STAMPS").unwrap())
            .unwrap();
        writeln!(f, "{line}").unwrap();
        result
    }
}

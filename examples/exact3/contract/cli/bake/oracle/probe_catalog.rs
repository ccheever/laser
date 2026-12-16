// Feed the original getters sentinel Values that identify the chosen row.
pub fn catalog_case(r: &mut BakedSession, plan: &Plan, bits: u32, query: u32) {
    r.plan = plan.clone();
    let n = r.plan.resources.len();
    let column = |k: u32| {
        (0..n)
            .map(|i| (bits.rotate_right(i as u32 * 4) >> k) & 1 != 0)
            .collect::<Vec<_>>()
    };
    r.resource_is_placeholder = column(0);
    r.resource_reads_store = column(1);
    r.resource_draws_entropy = column(2);
    r.resource_pending = column(3);
    r.resources = (0..n).map(|i| Some(Value::Number(i as f64))).collect();
    r.resource_args = (0..n)
        .map(|i| Some(vec![Value::Number(i as f64)]))
        .collect();
    let input = crate::catalog_loan::publish(
        &r.plan,
        [
            &r.resource_is_placeholder,
            &r.resource_reads_store,
            &r.resource_draws_entropy,
            &r.resource_pending,
        ],
    );
    let mut table = (n as u32).to_le_bytes().to_vec();
    let mut pending = Vec::new();
    let mut names = Vec::new();
    for (i, row) in r.plan.resources.iter().enumerate() {
        let name = r.plan.str(row.name);
        let mask = r.resource_is_placeholder[i] as u8
            + 2 * r.resource_reads_store[i] as u8
            + 4 * r.resource_draws_entropy[i] as u8
            + 8 * r.resource_pending[i] as u8;
        table.push(mask);
        table.extend((name.len() as u32).to_le_bytes());
        table.extend(name.as_bytes());
        if r.resource_pending[i] {
            pending.extend((i as u32).to_le_bytes());
            names.push(name);
        }
    }
    assert_eq!(names, r.pending());
    crate::vector("catalog", &input, &table);
    let mut observed = crate::catalog_loan::Observations::new((0..n).map(|_| false), n);
    let mut columns = vec![];
    for i in 0..n {
        for (c, v) in [
            r.resource_is_placeholder[i],
            r.resource_reads_store[i],
            r.resource_draws_entropy[i],
            r.resource_pending[i],
        ]
        .into_iter()
        .enumerate()
        {
            observed.set(i, c as u8, !v);
            observed.set(i, c as u8, v);
            columns.push(v as u8);
        }
    }
    match (query % 3, n) {
        (0, _) => crate::vector(
            "flags",
            observed.request(0),
            &r.resource_reads_store
                .iter()
                .map(|&v| v as u8)
                .collect::<Vec<_>>(),
        ),
        (1, _) | (_, 0) => crate::vector("flags", observed.request(1), &columns),
        _ => {
            let i = (bits as usize) % n;
            let mut query = seam_bytes([2, i as u32]);
            query.extend(&table);
            crate::vector("flags", &query, &columns[4 * i..4 * i + 3]);
        }
    }
    let op = 1 + (query % 3) as u8;
    let key = r
        .plan
        .resources
        .get((query as usize / 3) % (n + 1))
        .map_or("absent", |x| r.plan.str(x.name));
    let mut wanted = vec![];
    if op == 1 {
        wanted = pending;
    }
    if op == 2 {
        if let Some(value) = r.resource(key) {
            let i = value.as_number().unwrap() as u32;
            assert_eq!(r.resource_args(key).unwrap()[0], *value);
            wanted.extend(i.to_le_bytes());
            wanted.extend([
                r.resource_is_placeholder(key) as u8,
                r.resource_reads_store(key) as u8,
                r.resource_draws_entropy(key) as u8,
            ]);
        }
    }
    if op == 3 {
        wanted.extend(r.resource_is_placeholder.iter().map(|x| *x as u8));
    }
    crate::vector(
        "catalog",
        &crate::catalog_loan::request(&table, op, key),
        &wanted,
    );
}

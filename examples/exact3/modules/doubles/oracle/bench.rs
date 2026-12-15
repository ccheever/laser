const ROUNDS: usize = 10000;
fn once(laser: bool) -> Vec<Vec<u32>> {
    let events = std::hint::black_box([0u32, 1, 2, 3, 4, 5, 6, 7]);
    if !laser {
        return exact_module_doubles::bounded_reorder_schedules(&events, 2);
    }
    let mut dst = [0; 128];
    let n = k::db_bounded_reorder_schedules(8, 2, false, &mut dst).unwrap();
    let mut data = &dst[..usize::try_from(n).unwrap()];
    let mut result = vec![];
    while let Some((&size, rest)) = data.split_first() {
        let (row, tail) = rest.split_at(size as usize);
        result.push(row.iter().map(|&i| events[i as usize]).collect());
        data = tail;
    }
    result
}

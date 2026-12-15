use exact_module_doubles::*;
mod emit;
fn main() {
    let mut seed = 195u32;
    for i in 0..14 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let n = if i < 5 { i } else { seed as usize % 7 };
        let bound = if i < 5 {
            MAX_REORDER
        } else {
            (seed >> 8) as usize % 7
        };
        let items: Vec<u32> = (0..n as u32).collect();
        let rows = bounded_reorder_schedules(&items, bound);
        let data: Vec<_> = rows
            .into_iter()
            .flat_map(|row| std::iter::once(row.len() as u32).chain(row))
            .collect();
        let size = data.len();
        println!("pub fn test_schedule_{i}() -> bool:\n  var dst: FixedArray[u32, {size}]=fixed_new()\n  let n=db_bounded_reorder_schedules(n: {n}, bound: {bound}, edit dst: dst.as_mut_slice())\n  if n!={size}: return false");
        for (j, v) in data.iter().enumerate() {
            println!("  if dst[{j}]!={v}: return false");
        }
        println!("  return true");
    }
}

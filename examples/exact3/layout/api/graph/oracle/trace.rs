use exact_layout::*;

fn main() {
    // Leaf insertion and budgeted drain from publication.rs and reuse.rs.
    // Reacquire the queued hold before the first nonzero budget.
    for seed in 0..16u32 {
        let a = FragmentArena::default();
        let id = a.insert(Fragment::default());
        let mut q = a.release_queue();
        a.release(id);
        if seed & 1 != 0 { a.retain(id); }
        let limit = (seed >> 1) as usize;
        let spent = q.drain(limit);
        println!("{} {} {} {} {} {}", seed, id.0, spent, a.fragment_count(),
                 a.contains(id) as u32, q.is_empty() as u32);
    }
}

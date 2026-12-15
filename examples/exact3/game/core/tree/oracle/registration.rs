mod follow;
mod reads;

fn registry_case(why: &Option<SimError>, lists: &[&List]) {
    let Some(SimError::DuplicateList { name }) = why else {
        panic!("expected duplicate list");
    };
    assert_eq!(lists.last().unwrap().name, *name);
    print!("l 3 {}", lists.len() - 1);
    for list in lists {
        print!(" {}", list.id.0);
    }
    println!();
}

pub fn record() {
    for (i,(order,since)) in [(0,0),(1,0),(2,2),(0,0),(1,4),(2,4)].into_iter().enumerate() {
        // Each prefix uses the fixture's original edits and presentation.
        let mut game=sim(0);
        let mut rows=Vec::new();
        for n in 0..=i {
            rows=present(&mut game,(n%3) as u32,since);
        }
        let looks=game.looks();
        println!("H {order} {since} {} {} {} {}",looks.serial(), looks.len(), rows.len(),u32::from(looks.starts_over(since)));
        for row in rows {
            let kind=match row.change {Change::Added=>1,Change::Changed=>2,Change::Removed=>3};
            let get=|v:Option<Seen>|v.map_or(-1,|a|a.0 as i32);
            println!("R {} {kind} {} {}", u32::from(row.instance), get(row.value),get(row.searched));
        }
    }
}

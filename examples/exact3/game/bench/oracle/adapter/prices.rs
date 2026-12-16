use exact_game_bench::laser_lane as k;

fn copy_time(cell: &Cell, t: &copies::Times) -> k::GbCopyTime {
    k::GbCopyTime {
        entities: cell.moving.entities, percent: cell.moving.percent,
        clustered: cell.moving.clustered.into(), rows: cell.rows.try_into().unwrap(),
        cadence: cell.cadence as u32, tick: t.tick, journal: t.journal,
    }
}
fn join_time(r: &joins::Row) -> k::GbJoinTime {
    k::GbJoinTime {
        entities: r.shape.entities, rows: r.rows.try_into().unwrap(),
        one_in: r.shape.one_in, write: r.write.into(), each: r.each,
    }
}
fn baseline(prior: &[k::GbCopyTime], row: &k::GbCopyTime) -> f64 {
    k::gb_baseline(prior,row).unwrap()
}
fn summary(copies: &[k::GbCopyTime], joins: &[k::GbJoinTime], big: u32) -> k::GbPrices {
    k::gb_prices(copies,joins,big).unwrap()
}

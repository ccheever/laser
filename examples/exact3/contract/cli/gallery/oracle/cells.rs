include!("adapter.rs");
use contract::gallery::cells as reference;
include!("measurement.in");

fn v(p: &str, o: &[&str]) -> (String, Vec<String>) {
    (p.into(), o.iter().map(|s| s.to_string()).collect())
}

fn main() {
    let example = include!("unit.in");
    let workload = vec![v("tone",&["quiet","loud",""]),v("compact",&["false","true"]),
                        v("unused",&[]),v("tone",&["first","last"])];
    if std::env::args().nth(1).as_deref()==Some("bench") {
        assert_eq!(cells(&workload),reference(&workload));
        return measure("cells",2000,&|| reference(&workload),&|| cells(&workload));
    }
    let mut inputs = vec![example, vec![], workload, vec![v("x",&[])],
                          vec![v("名前",&["","é","é"])],vec![v("",&["a"]),v("b",&[]) ]];
    let mut seed=917u32;
    let mut draw=|| {seed=seed.wrapping_mul(1664525).wrapping_add(1013904223); seed>>16};
    for _ in 0..24 {
        inputs.push((0..draw()%5).map(|_| ((draw()%3).to_string(),
            (0..draw()%4).map(|_|(draw()%7).to_string()).collect())).collect());
    }
    for variants in inputs {
        let want=reference(&variants);
        assert_eq!(cells(&variants),want);
        let mut dict=Text::default();
        let data=dict.pack(&variants);
        let mut codes=vec![want[0].len() as u32];
        for (key,val) in want.iter().flatten() {
            codes.extend([dict.id(key),dict.id(val)]);
        }
        println!("{data:?}\t{codes:?}");
    }
}

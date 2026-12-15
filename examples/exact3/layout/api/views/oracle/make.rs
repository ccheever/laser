use exact_layout::*;

fn main() {
    use Overflow::*;
    let choices = [Visible, Hidden, Clip, Scroll, Auto];
    let mut cases = std::collections::BTreeSet::new();
    for row in std::io::stdin().lines() {
        let v = row.unwrap().split_whitespace().map(|s| s.parse::<usize>().unwrap()).collect::<Vec<_>>();
        cases.insert((v[0],v[1]));
    }
    for i in 0..5 {
        for j in 0..5 { cases.insert((i,j)); }
    }
    for (i,j) in cases {
        let [a,b]=Overflow::computed_pair([choices[i],choices[j]]);
        println!("{i} {j} {} {} {}",a as u32,b as u32,choices[i].is_scrollable() as u32);
    }
}

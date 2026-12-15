// The sibling module contains the original private Rust items.
include!("stock.rs");

fn main() {
    for gates in [vec![], vec!["s0"], vec!["s0&&s1","s0"], vec!["", ""],
                  vec!["a","b","c"], vec!["漢字","𝄞"]] {
        let rows: Vec<_> = gates.iter().map(|v| v.to_string()).collect();
        for keyed in [0,1] {
            let stand = if rows.len()==2 {"\"\""} else {"0"};
            let answer = if keyed==1 {keyed_gate(&rows)} else {resource_gate(&rows,stand)};
            println!("{keyed}\t{}\t{}\t{}\t{stand}\t{answer}",rows.len(),
                gates.first().unwrap_or(&""), gates.get(1).unwrap_or(&""));
        }
    }
}

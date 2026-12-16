// Include the private selector verbatim, without a render or evaluator.
include!("selector.rs");
mod abi {
    include!("abi/tabs.rs");
}

fn tree(words: &[u32]) -> Tree {
    let name = |id| match id {
        0 => None,
        1 => Some("tabpanel".to_string()),
        2 => Some("tablist".to_string()),
        3 => Some("tab".to_string()),
        n => Some(n.to_string()),
    };
    let mut v: Vec<Entry> = vec![];
    for row in words.chunks_exact(9) {
        let mut entry = Entry::default();
        if row[0] > 0 {
            let p = row[0] as usize - 1;
            entry.parent = Some(p);
            let i = v.len();
            v[p].kids.push(i);
        }
        entry.direct = row[1]!=0;
        for j in 0..5 { entry.strings[j]=name(row[2+j]); }
        entry.selected = row[7]!=0;
        entry.waiting = name(row[8]);
        v.push(entry);
    }
    Tree(v)
}

fn main() {
    let k = std::env::args().nth(1).unwrap()=="k";
    let corpus: &[(&[u32], &[u32])] = include!("inputs.rs");
    let trees: Vec<_> = corpus.iter().map(|(a,_)| tree(a)).collect();
    let mut count = 0;
    let mut checksum = 0usize;
    let mut result=vec![0;corpus.iter().map(|p|p.0.len()/9).max().unwrap()];
    let start = std::time::Instant::now();
    for _ in 0..256 {
        for (index, &(words, expected)) in corpus.iter().enumerate() {
            if k {
                let n=abi::cp_tabs_open(std::hint::black_box(words), &mut result).unwrap() as usize;
                assert_eq!(&result[..n],expected);
                checksum+=n;
            } else {
                let sites=std::hint::black_box(&trees[index]).to_open();
                assert_eq!(sites.len(),expected.len());
                for (s,id) in sites.iter().zip(expected) {
                    assert_eq!(s.parse::<u32>().unwrap(),*id);
                }
                checksum+=sites.len();
            }
            count+=1;
        }
    }
    println!("{} {count} {checksum}",start.elapsed().as_nanos());
}

mod lc {
    include!(concat!(env!("LC_LIB"), "/captures.rs"));
}

fn main() {
    let k = std::env::args().nth(1).unwrap() == "k";
    let input = ["-1,2,3,4,5,6,7,8,9,10;t=1,2,3,4/5,6,7,8;i="; 64].join("\t");
    let run = || {
        let fields = std::hint::black_box(&input).split('\t');
        let output = if k {
            adapter::render(&adapter::parse_frames(7, fields).unwrap(), false)
        } else {
            captures::render_frames(&captures::parse_frames(7, fields).unwrap())
        };
        assert_eq!(output, input);
        output.len()
    };
    for _ in 0..100 {
        run();
    }
    let start = std::time::Instant::now();
    let bytes: usize = (0..2000).map(|_| run()).sum();
    println!("{} {bytes}", start.elapsed().as_nanos());
}

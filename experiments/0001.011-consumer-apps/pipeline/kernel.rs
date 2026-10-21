// @ref LLP 0001.011#6 — bounded numeric probe only.
use std::collections::{HashMap, HashSet};
use std::fmt::Write as FmtWrite;
use std::hint::black_box;
use std::io::{self, Read};
use std::time::Instant;

struct Answer { id: i64, provider: i64, sample: i64, created: i64 }
struct Comment { id: i64, answer: i64, created: i64, payload: i64 }
struct Input {
    answers: Vec<Answer>, comments: Vec<Comment>, votes: Vec<(i64, i64)>,
    upvotes: Vec<(i64, i64)>, people: Vec<(i64, i64)>, scores: Vec<(i64, i64)>,
}
struct Row { id: i64, score: i64, vote: i64, comments: Vec<(i64, i64)>, voters: Vec<i64> }

fn decode(text: &str) -> Input {
    let mut words = text.split_whitespace().map(|v| v.parse::<i64>().expect("integer"));
    let mut counts = [0usize; 6];
    for n in &mut counts { *n = usize::try_from(words.next().expect("count")).expect("positive count"); }
    let mut next = || words.next().expect("field");
    let answers = (0..counts[0]).map(|_| Answer { id: next(), provider: next(), sample: next(), created: next() }).collect();
    let comments = (0..counts[1]).map(|_| Comment { id: next(), answer: next(), created: next(), payload: next() }).collect();
    let mut pairs = |n| (0..n).map(|_| (next(), next())).collect::<Vec<_>>();
    let votes = pairs(counts[2]);
    let upvotes = pairs(counts[3]);
    let people = pairs(counts[4]);
    let scores = pairs(counts[5]);
    assert!(words.next().is_none(), "extra field");
    Input { answers, comments, votes, upvotes, people, scores }
}

fn indexed(g: &Input) -> Vec<Row> {
    let scores: HashMap<_, _> = g.scores.iter().copied().collect();
    let people: HashMap<_, _> = g.people.iter().copied().collect();
    let real: HashSet<_> = g.answers.iter().filter(|a| a.sample == 0).map(|a| a.provider).collect();
    let mut votes = HashMap::new();
    for &(id, value) in &g.votes { votes.entry(id).or_insert(value); }
    let mut comments: HashMap<i64, Vec<&Comment>> = HashMap::new();
    for c in &g.comments { comments.entry(c.answer).or_default().push(c); }
    let mut voters: HashMap<i64, Vec<i64>> = HashMap::new();
    for &(id, person) in &g.upvotes {
        if let Some(&name) = people.get(&person) {
            if name != 0 { voters.entry(id).or_default().push(name); }
        }
    }
    let mut visible: Vec<_> = g.answers.iter().filter(|a| a.sample == 0 || a.provider == 0 || !real.contains(&a.provider)).collect();
    // Stable sort preserves input order for equal score AND creation time.
    visible.sort_by(|a, b| scores.get(&b.id).unwrap_or(&0).cmp(scores.get(&a.id).unwrap_or(&0)).then(a.created.cmp(&b.created)));
    visible.into_iter().map(|a| {
        let mut joined = comments.remove(&a.id).unwrap_or_default();
        joined.sort_by_key(|c| c.created);
        Row { id: a.id, score: *scores.get(&a.id).unwrap_or(&0), vote: *votes.get(&a.id).unwrap_or(&0),
            comments: joined.iter().map(|c| (c.id, c.payload)).collect(), voters: voters.remove(&a.id).unwrap_or_default() }
    }).collect()
}

fn encode(rows: &[Row]) -> String {
    let mut out = format!("{}\n", rows.len());
    for a in rows {
        write!(out, "{} {} {} {}", a.id, a.score, a.vote, a.comments.len()).unwrap();
        for &(id, payload) in &a.comments { write!(out, " {} {}", id, payload).unwrap(); }
        write!(out, " {}", a.voters.len()).unwrap();
        for v in &a.voters { write!(out, " {}", v).unwrap(); }
        out.push('\n');
    }
    out
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let samples: usize = args[1].parse().unwrap();
    let warmup: usize = args[2].parse().unwrap();
    assert!(samples > 0);
    let mut text = String::new();
    io::stdin().read_to_string(&mut text).unwrap();
    let start = Instant::now();
    let input = decode(&text);
    let decode_ns = start.elapsed().as_nanos();
    for _ in 0..warmup { black_box(indexed(black_box(&input))); }
    let mut times = Vec::new();
    let mut output = Vec::new();
    let mut observed = 0;
    let loop_start = Instant::now();
    for _ in 0..samples {
        let start = Instant::now();
        let next = indexed(black_box(&input));
        times.push(start.elapsed().as_nanos());
        // Release of the previous output is outside the next kernel measurement in both arms.
        output = black_box(next);
        observed += output.len() + output.first().map_or(0, |r| r.comments.len());
    }
    let cycle_ns = loop_start.elapsed().as_nanos();
    let start = Instant::now();
    let encoded = encode(&output);
    let serialize_ns = start.elapsed().as_nanos();
    println!("{{\"pid\":{},\"decode_ns\":{},\"serialize_ns\":{},\"samples_ns\":{:?},\"cycle_ns\":{},\"observed\":{}}}", std::process::id(), decode_ns, serialize_ns, times, cycle_ns, observed);
    print!("{}", encoded);
}

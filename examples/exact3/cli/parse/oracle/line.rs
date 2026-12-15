use exact_cli::parse::{CommandLine, nearest};
use serde_json::json;
fn main() {
    let mut cases = vec![];
    for words in [
        &["run","ios","shop"][..], &[], &[""], &["--help"], &["type","title","--text","--json"],
        &["open","web","/"], &["a b","x\ny","\0éλ",""], &["x","x","x","y"],
        &["😀","e\u{301}","--","-"], &["help","nope"],
    ] {
        let argv=words.iter().map(|s|s.to_string()).collect::<Vec<_>>();
        let line=CommandLine::new(&argv);
        let ranges=(0..line.argv.len()).map(|i|line.token(i)).collect::<Vec<_>>();
        let i=line.argv.len()-1;
        cases.push(json!([argv, line.text, ranges, line.end(),line.span(0,i),
                           line.without(&[1,3,5]),line.with(i,"東京")]));
    }
    let mut near=vec![];
    for (word, choices) in [
        ("verison",&["help","version"][..]),("deploy",&["help","version"]),("abc",&["ac","ab"]),
        ("", &[]), ("",&["z"]),("abcdef",&["abzzef"]),("abcde",&["abzze"]),
        ("é東😀", &["é西😀","é東😀"]),("β",&["λ","δ"]),("diff",&["diff","diff"]),
    ] {
        let found=nearest(word,choices.iter().copied());
        near.push(json!([word,choices,choices.iter().position(|&x|Some(x)==found)]));
    }
    std::fs::write("line.json",serde_json::to_vec_pretty(&json!([cases,near])).unwrap()).unwrap();
}

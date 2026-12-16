// Construct a 63-element sample that puts the second smallest element
// at the pivot ten times. The remaining spellings reach the heap fallback.
// The output comes solely from the pinned Rust session.
use contract::CompileSession;
use std::path::Path;
fn main() {
    let mut positions: Vec<_> = (0..63).collect();
    let mut ids = [20; 63];
    for rank in 0..10 {
        let middle = 4 * (positions.len() / 8);
        ids[positions[0]] = 2 * rank;
        ids[positions[middle]] = 2 * rank + 1;
        positions.swap(0, middle);
        let saved = positions[1];
        let mut next = 1;
        for i in 1..positions.len() {
            let id = positions.get(i + 1).copied().unwrap_or(saved);
            positions[i] = positions[next];
            positions[next] = id;
            next += usize::from(i + 1 == middle);
        }
        positions.drain(..2);
    }
    // Try several possible first representatives. A boundary tie must not
    // be replaced by the last equivalent spelling in a descending run.
    let names = (0..20)
        .map(|i| ((b'a' + i) as char).to_string())
        .chain(["z".to_string(), "z/".to_string()])
        .collect::<Vec<_>>();
    for (case, special) in [positions[0], positions[1], positions[2], positions[42]]
        .into_iter()
        .enumerate()
    {
        let mut sample = ids;
        sample[special] = 21;
        emit(&format!("heap_{case}"), &sample, &names);
    }
    let mut down = [20; 40];
    down[1] = 21;
    for i in 0..20 {
        down[i + 20] = 19 - i;
    }
    emit("descending_tie", &down, &names);
}
fn emit(tag: &str, ids: &[usize], names: &[String]) {
    let mut session = CompileSession::new();
    let expected = session
        .observe_source_paths(|s| {
            for &id in ids {
                s.record_input_lookup(Path::new(&names[id]));
            }
        })
        .1;
    println!("pub fn test_cli_boundary_{tag}() -> bool:");
    println!("\tvar paths: FixedArray[u32,{}]=fixed_new()", ids.len());
    println!("\tvar ends: FixedArray[u32,23]=fixed_new()");
    println!("\tfor i in 0..<22: ends[i]=i\n\tends[22]=23");
    println!("\tfor i in 0..<{}: paths[i]=20", ids.len());
    for (at, id) in ids.iter().enumerate() {
        if *id != 20 {
            println!("\tpaths[{at}]={id}");
        }
    }
    println!(
        "\tlet size=cli_session_observe_paths(edit paths: paths.as_mut_slice(), start: 0, used: {}, blob: b\"{}\", offsets: ends.as_slice())",
        ids.len(),
        names.concat()
    );
    println!("\tif size!={}: return false", expected.len());
    for (i, path) in expected.iter().enumerate() {
        let index = names
            .iter()
            .position(|s| s.as_bytes() == path.as_os_str().as_encoded_bytes())
            .unwrap();
        println!("\tif paths[{i}]!={index}: return false");
    }
    println!("\treturn true\n");
}

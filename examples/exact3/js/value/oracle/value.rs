use exact_js_value::json::{self, Json, Number};
include!(concat!(env!("LANE_ROOT"), "/scratch/numbers.rs"));
include!(concat!(env!("LANE_ROOT"), "/scratch/docs.rs"));

fn compared(s: &[u8]) -> Result<Json, json::Error> {
    let mut buf=vec![0; 1024+s.len()*100];
    let n=k::jv_json(s,&mut buf).unwrap() as usize;
    let answer=json::parse(s);
    let expected=match &answer {Ok(j)=>j.text(),Err(e)=>e.to_string()};
    assert_eq!(buf[0],answer.is_err() as u8,"{s:?}");
    assert_eq!(std::str::from_utf8(&buf[1..n]).unwrap(),expected,"{s:?}");
    answer
}

fn main() {
    numbers_are_written_as_the_formatter_wrote_them();
    println!("60009 numbers");
    edges_read_as_serde_json_reads_them();
    members_in_any_order_keep_the_last_of_a_repeated_key_as_serde_json_does();
    documents_parse_to_their_trees_and_serde_json_agrees_but_for_rounding();
    damaged_documents_fail_as_serde_json_fails_them();
    a_wide_object_parses_in_time_independent_of_its_key_order();
    println!("20000 documents + round trips, 50000 damaged, edges, duplicates and wide objects");
}

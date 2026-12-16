pub use contract_types::check_declarations;
mod provider_exercise;
#[path = "../routes/oracle/table_input.rs"]
mod table_input;

fn main() {
    provider_exercise::observe();
    for path in ["/notes/:id", "/notes/:id/:section", "/read/:slug"] {
        let src = format!("routes nav:\n  list \"/\":\n    note \"{path}\"\n  notfound\ncomponent App\n  view\n    text \"ok\"\n");
        let f = contract_syntax::parse(&src).unwrap();
        let s = check_declarations(&f, None).unwrap();
        let t = s.routes.as_ref().unwrap();
        let (words, bytes) = table_input::loan(t, 0, f.routes.as_ref().unwrap().rows.len());
        println!("{words:?} {bytes:?} {:?}", t.param_names());
    }
}

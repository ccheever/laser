use exact_game_web_fixture::{Args,Drift};
include!("page.rs");
fn main(){
    let page=render_page::<Drift>(k::gwf_schema().unwrap(),Args::shape(),k::gwf_compact().unwrap());
    println!("{}",page.unwrap_or_else(|refused|panic!("{refused}")));
}
#[cfg(test)]
#[path="tests/sidecar/schema.rs"]
mod tests;

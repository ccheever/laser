#[path="reference/script.rs"] mod script;
fn main(){
    use std::io::Write;
    let mut text=[0;19];
    let n=game_k::shape::game_space_digest_line(script::digest(),&mut text).unwrap();
    std::io::stdout().write_all(&text[..n as usize]).unwrap();
}

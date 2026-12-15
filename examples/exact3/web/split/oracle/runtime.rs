fn main() {
    for input in [None, Some(""), Some("function regionLibrary($c){return{}}"), Some("/*é*/")] {
        println!("{}\t{}\t{}", input.is_some() as u8, input.unwrap_or_default(), runtime(input));
    }
}

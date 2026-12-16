fn main() {
    let package = std::env::args().skip_while(|a| a != "-p").nth(1).unwrap();
    println!(
        r#"{{"reason":"compiler-artifact","target":{{"name":"{}"}},"filenames":["result.a"]}}"#,
        package.replace('-', "_")
    );
}

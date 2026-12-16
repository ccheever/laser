fn collection_vectors(path: &Path) {
    use contract::PortCompiled;
    for (index, source) in [plain(NOTES), NOTES.to_owned()].iter().enumerate() {
        std::fs::write(path, source).unwrap();
        let tag = match contract::compile_path_ported(path).unwrap() {
            PortCompiled::Ordinary(..) => 0,
            PortCompiled::Collection(app) => {
                assert_eq!(
                    app.directory,
                    path.parent().unwrap().canonicalize().unwrap()
                );
                assert!(!app.envelope.is_empty());
                1
            }
        };
        println!("{index}\t{tag}");
        match contract::compile_path_collection_mapped(path) {
            Ok(app) => assert!(!app.envelope.is_empty()),
            Err(e) => {
                assert_eq!(e.file.as_deref(), Some(path));
                println!("{}\t{}\t{}", e.pass, e.id, e.message)
            }
        }
    }
}

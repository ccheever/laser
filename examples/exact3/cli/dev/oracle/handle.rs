pub fn state(root: &Path, stage: u8) -> RwLock<ActiveState> {
    RwLock::new(ActiveState {
        revision: "12-7".to_string(),
        dir: (stage != 0).then(|| root.to_path_buf()),
        routes: read_routes(root).into(),
        error_html: (stage == 1).then(|| render_error_page("<failure> & diagnostics").into()),
    })
}
pub fn run(s: &RwLock<ActiveState>, request: &str) -> Vec<u8> {
    let out = Rc::new(RefCell::new(Vec::new()));
    handle_connection(
        TcpStream {
            bytes: request.as_bytes(),
            out: out.clone(),
            pos: Cell::new(0),
        },
        3123,
        s,
    );
    Rc::try_unwrap(out).unwrap().into_inner()
}
pub fn file(root: &Path, name: &str) -> Option<(PathBuf, Vec<u8>)> {
    read_confined_file(root, name)
}

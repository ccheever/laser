// Additional protocol oracle. The upstream tests are a separate, unedited module.
#[cfg(test)]
mod transport {
    use super::*;
    #[test]
    fn local_board() {
        let root = std::env::temp_dir().join(format!("ss-board-{}", std::process::id()));
        let app = root.join("app");
        let site = root.join("site");
        std::fs::create_dir_all(&app).unwrap();
        std::fs::create_dir_all(site.join("nested")).unwrap();
        std::fs::write(app.join("app.contract"), "view Main {}\n").unwrap();
        std::fs::write(site.join("nested/index.html"), "<head><p>local").unwrap();
        std::fs::write(site.join("data.json"), "{}").unwrap();
        std::fs::write(site.join("404.html"), "absent").unwrap();
        let board = Board::new(
            &app,
            &root.join("scratch"),
            Arc::new(Hosts::default()),
            Bounds::DECLARED,
        )
        .unwrap();
        let server = Server {
            state: Mutex::new(State {
                board,
                busy: false,
                ticks: 0,
            }),
            wake: Condvar::new(),
            hosts: Arc::new(AtomicUsize::new(0)),
            connections: Arc::new(AtomicUsize::new(0)),
            site_dir: open_site_root(&site).unwrap(),
            port: 4740,
            token: "fixture".into(),
            io_timeout: IO_TIMEOUT,
        };
        let mut trace = String::new();
        for (verb, path, body) in [
            ("GET", "/board", ""),
            ("GET", "/board/bounds/live", ""),
            ("GET", "/board/cards/0", ""),
            ("GET", "/board/missing", ""),
            ("POST", "/read", ""),
            ("POST", "/unknown", ""),
            ("POST", "/select/a%20b", ""),
            ("POST", "/declare", "[]"),
            ("POST", "/edit", "{"),
            ("POST", "/input", "{}"),
            ("POST", "/read", "null"),
            ("POST", "/tick", "{\"wait_ms\":0}"),
            ("POST", "/select/a", "\"b\""),
            ("GET", "/data.json", ""),
            ("GET", "/data.json/", ""),
            ("GET", "/nested", ""),
            ("GET", "/nested/", ""),
            ("GET", "/nested/index.html", ""),
            ("GET", "/missing", ""),
            ("GET", "/bad\\file", ""),
            ("GET", "//", ""),
            ("PATCH", "/", ""),
        ] {
            let (status, _, bytes) = server.route(verb, path, body.as_bytes());
            let mut state = server.state.lock().unwrap();
            trace.push_str(&format!(
                "{verb}\t{path}\t{body}\t{status}\t{}\t{}\n",
                state.busy,
                String::from_utf8(bytes).unwrap()
            ));
            state.busy = false;
        }
        for args in [
            vec![],
            vec!["--app", "."],
            vec!["--app", ".", "--site", "."],
            vec!["--app", ".", "--site", ".", "--scratch", "."],
        ] {
            let error = run(args.into_iter().map(str::to_owned).collect()).unwrap_err();
            trace.push_str(&format!("{error}\n"));
        }
        std::fs::write(std::env::var_os("SS_TRACE").unwrap(), trace).unwrap();
        drop(server);
        std::fs::remove_dir_all(root).unwrap();
    }
}

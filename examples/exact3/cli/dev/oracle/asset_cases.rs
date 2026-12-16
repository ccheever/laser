use std::{
    cell::{Cell, RefCell},
    fs::{self, OpenOptions},
    io::{self, BufRead, BufReader, ErrorKind, Read, Write},
    path::{Component, Path, PathBuf},
    rc::Rc,
    sync::{Arc, RwLock},
    time::{Duration, Instant},
};
mod bridge {
    pub mod library {
        include!("abi/manual.rs");
    }
}
struct TcpStream<'a> {
    bytes: &'a [u8],
    pos: Cell<usize>,
    out: Rc<RefCell<Vec<u8>>>,
}
impl TcpStream<'_> {
    fn set_read_timeout(&self, _: Option<Duration>) -> io::Result<()> {
        Ok(())
    }
    fn set_write_timeout(&self, _: Option<Duration>) -> io::Result<()> {
        Ok(())
    }
}
impl Read for &TcpStream<'_> {
    fn read(&mut self, d: &mut [u8]) -> io::Result<usize> {
        let n = d.len().min(17).min(self.bytes.len() - self.pos.get());
        d[..n].copy_from_slice(&self.bytes[self.pos.get()..][..n]);
        self.pos.set(self.pos.get() + n);
        Ok(n)
    }
}
impl Write for TcpStream<'_> {
    fn write(&mut self, d: &[u8]) -> io::Result<usize> {
        self.out.borrow_mut().extend_from_slice(d);
        Ok(d.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
mod old {
    use super::*;
    include!("old_serve.rs");
    include!("handle.rs");
}
mod new {
    use super::*;
    include!("ad_serve.rs");
    include!("handle.rs");
}
fn main() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("site");
    fs::create_dir_all(root.join("docs")).unwrap();
    for (name, content) in [
        ("index.html", "<body>hello</body>"),
        ("docs/index.html", "docs"),
        ("main.css", "a{}"),
        ("β.wasm", "λ"),
        ("404.html", "gone"),
        (
            "routes.json",
            r#"[
        {"url":"/one","document":"docs/index.html","status":202},
        {"url":"/ref/:id","redirect":"/out/:x","param_map":"x=id"},
        {"url":"/two","document":"main.css","redirect":"https://localhost/test","status":302},
        {"url":"/weird","document":"main.css","redirect":"a\nb"},
        {"url":"/main.css","document":"missing"},
        {"url":"/other","document":"../outside"},
        {"url":"/manual","document":"sym"},
        {"url":"/broken/:x","redirect":"/out/:z"}
        ]"#,
        ),
    ] {
        fs::write(root.join(name), content).unwrap()
    }
    fs::write(tmp.path().join("outside"), "outside").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink("main.css", root.join("sym")).unwrap();
    fs::File::create(root.join("large"))
        .unwrap()
        .set_len(33554433)
        .unwrap();
    if let Some(arm) = std::env::args().nth(1) {
        let a = old::state(&root, 2);
        let b = new::state(&root, 2);
        let start = Instant::now();
        let mut sum = 0;
        for i in 0..2000 {
            let q = [
                "GET /one HTTP/1.1\r\nHost: localhost:3123\r\n\r\n",
                "GET /ref/x?q=1 HTTP/1.1\r\nHost: localhost:3123\r\n\r\n",
                "HEAD /docs/ HTTP/1.1\r\nHost: localhost:3123\r\n\r\n",
                "GET /missing HTTP/1.1\r\nHost: localhost:3123\r\n\r\n",
            ][i % 4];
            let v = if arm == "k" {
                new::run(&b, q)
            } else {
                old::run(&a, q)
            };
            sum += std::hint::black_box(v).len();
        }
        println!("{} {sum}", start.elapsed().as_nanos());
        return;
    }
    let mut count = 0;
    for name in [
        "index.html",
        "β.wasm",
        "docs/./index.html",
        "docs//index.html/",
        "docs",
        "./main.css",
        ".",
        "./",
        "",
        "/main.css",
        "../outside",
        "docs/../main.css",
        "sym",
        "large",
        "missing",
        "\0",
        "x\\y",
    ] {
        assert_eq!(old::file(&root, name), new::file(&root, name), "{name}");
        count += 1;
    }
    for stage in 0..4 {
        if stage == 3 {
            fs::remove_file(root.join("404.html")).unwrap()
        }
        let a = old::state(&root, stage);
        let b = new::state(&root, stage);
        for path in [
            "/",
            "/one",
            "/two",
            "/ref/x",
            "/ref/%2F?a=b",
            "/main.css",
            "/manual",
            "/broken/q",
            "/other",
            "/docs",
            "/docs//",
            "/β.wasm",
            "/weird",
            "/missing",
            "/__exact_dev/version?query",
            "/sym",
            "/large",
            "/../outside",
            "//main.css?x",
            "/docs/./index.html",
            "/docs/../main.css",
            "/docs\\index.html",
            "/./",
            "/docs/index.html/",
            "?",
        ] {
            for method in ["GET", "HEAD", "POST"] {
                for host in ["localhost:3123", "example.test"] {
                    let q = format!("{method} {path} HTTP/1.1\r\nHost: {host}\r\n\r\n");
                    let expected = old::run(&a, &q);
                    let actual = new::run(&b, &q);
                    assert_eq!(actual, expected, "stage {stage} {q:?}");
                    count += 1
                }
            }
        }
    }
    assert_eq!(count, 617);
    println!("{count}");
}

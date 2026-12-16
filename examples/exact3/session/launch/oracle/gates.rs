// Run the very same public calls on the stock and linked session crates.
use exact_session::{self as s, api, Carrying, Hosts};
use std::{fs, io::BufReader, os::unix::net::UnixListener, sync::Arc};

fn main() {
    let case = std::env::args().nth(1).unwrap();
    let root = std::env::temp_dir().join("launch-control");
    fs::create_dir(&root).unwrap();
    let app = root.join("app");
    let dir = root.join("dir");
    fs::create_dir(&app).unwrap();
    let hosts = Hosts::default();
    let carry: Carrying = Arc::new(|_| panic!("unexpected launcher"));
    let output = match case.as_str() {
        "resolved" => s::resolved(&Default::default(), 1, "bad")
            .err()
            .unwrap_or_default(),
        "after_close" => s::after_close(
            Ok(37),
            Ok(api::Ended {
                unsaved: 1,
                ..Default::default()
            }),
        )
        .err()
        .unwrap_or_default(),
        "session_identity" => (s::session_identity(&app) & 1).to_string(),
        "copy_app" => {
            fs::create_dir(app.join(".exact")).unwrap();
            s::copy_app(&app, &dir).is_ok().to_string()
        }
        "close" => {
            fs::create_dir(&dir).unwrap();
            let path = s::socket(&dir);
            let server = UnixListener::bind(&path).unwrap();
            server.set_nonblocking(true).unwrap();
            let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
            let done = stop.clone();
            let thread = std::thread::spawn(move || {
                while !done.load(std::sync::atomic::Ordering::Acquire) {
                    if let Ok((mut stream, _)) = server.accept() {
                        stream.set_nonblocking(false).unwrap();
                        let req: api::Request =
                            api::receive(&mut BufReader::new(&stream)).unwrap().unwrap();
                        assert!(matches!(req.op, api::Op::Close));
                        let ended = api::Ended {
                            unsaved: 17,
                            ..Default::default()
                        };
                        api::send(
                            &mut stream,
                            &api::Reply {
                                seq: req.seq,
                                checkpoint: String::new(),
                                result: Ok(api::Answer::Unsaved {
                                    hosts: vec![],
                                    ended,
                                }),
                            },
                        )
                        .unwrap();
                        break;
                    }
                    std::thread::yield_now();
                }
            });
            let result = s::close(&dir).unwrap();
            stop.store(true, std::sync::atomic::Ordering::Release);
            thread.join().unwrap();
            fs::remove_file(path).unwrap();
            result.unsaved.to_string()
        }
        "start_app" => s::start_app(&dir, &app, hosts, carry).err().unwrap(),
        "start_app_with_data" => s::start_app_with_data(&dir, &app, hosts, carry, None)
            .err()
            .unwrap(),
        "start_app_verifying" => s::start_app_verifying(&dir, &app, hosts, carry, None)
            .err()
            .unwrap(),
        _ => unreachable!(),
    };
    fs::remove_dir_all(root).unwrap();
    println!("{}", serde_json::to_string(&output).unwrap());
}

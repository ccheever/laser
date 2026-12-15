use exact_collection_api::{Collection, Cut, Descriptor, Field, Holding, Projection, Scalar};
use exact_collection_door::{CollectionOp, CollectionReply, CollectionWork};
use exact_partition_writer::{Answer, Posted, Report, Start, Worker};
use exact_store_file_host::NativeDirectory;
use std::sync::mpsc;

#[allow(unused_imports)]
mod bindings {
    include!(concat!(env!("PW_BUILD"), "/abi/observed.rs"));
}
use bindings::ffi;

fn main() {
    let path = std::env::args_os().nth(1);
    let mut names = [0; 20];
    let mut meta = [0; 10];
    let n = ffi::pw_device_schema(&mut meta, &mut names).unwrap();
    let (app_id, name) = std::str::from_utf8(&names[..n as usize])
        .unwrap()
        .split_at(meta[0] as usize);
    let mut state = [0];
    let (tx, rx) = mpsc::channel();
    let mut start = path.map(|path| (path, tx));
    let mut worker: Option<Worker<()>> = None;
    let mut completion = if start.is_some() { 0 } else { 5 };
    loop {
        match ffi::pw_device(&mut state, completion).unwrap() {
            1 => {
                let (path, tx) = start.take().unwrap();
                let schema = Descriptor {
                    sources: &[],
                    collections: Box::leak(Box::new([Collection {
                        id: meta[1],
                        holding: Holding::Windowed,
                        shape: meta[3],
                        version: meta[4],
                        fields: Box::leak(Box::new([Field {
                            number: meta[5],
                            scalar: Scalar::Text,
                            nullable: meta[6] != 0,
                            apart: None,
                        }])),
                        primary: Box::leak(Box::new([meta[5]])),
                        order: Box::leak(Box::new([Projection {
                            field: meta[5],
                            descending: meta[7] != 0,
                        }])),
                        prefix_len: meta[8] as usize,
                    }])),
                };
                worker = Some(
                    Worker::start(
                        Start {
                            origin_links: None,
                            directory: move || {
                                NativeDirectory::new(meta[2].into(), Default::default())
                            },
                            path: path.into(),
                            schema,
                            app_id: app_id.into(),
                            name: name.into(),
                        },
                        move |report| tx.send(report).unwrap(),
                        || {},
                    )
                    .unwrap(),
                );
            }
            request @ (2 | 3) => {
                let op = match request {
                    2 => CollectionOp::Open {
                        app_id: app_id.into(),
                        name: name.into(),
                    },
                    _ => CollectionOp::Read {
                        from: Cut::Low,
                        limit: meta[9] as usize,
                    },
                };
                let w = worker.as_ref().unwrap();
                w.pumped();
                w.post(Posted::Origin(CollectionWork { capability: (), op }))
                    .unwrap();
            }
            4 => return,
            6 => panic!("absolute partition path"),
            _ => panic!("device report refused"),
        }
        completion = match rx.recv().unwrap() {
            Report::Launched(Ok(_)) => 1,
            Report::Answered(Answer::Origin {
                reply: CollectionReply::Opened(Ok(_)),
                ..
            }) => 2,
            Report::Answered(Answer::Origin {
                reply: CollectionReply::Read(Ok(_)),
                ..
            }) => 3,
            _ => 4,
        };
    }
}

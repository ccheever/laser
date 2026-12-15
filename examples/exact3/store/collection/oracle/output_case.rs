fn compare(kind: u8, numbers: &[u64], parts: &[&str], expected: &str) {
    let mut v = vec![kind, numbers.len().try_into().unwrap()];
    for n in numbers {
        v.extend(n.to_be_bytes())
    }
    let mut bytes = vec![];
    for part in parts {
        bytes.extend(u32::try_from(part.len()).unwrap().to_be_bytes());
        bytes.extend(part.as_bytes())
    }
    v.extend(u32::try_from(bytes.len()).unwrap().to_be_bytes());
    v.extend(bytes);
    v.extend(expected.as_bytes());
    crate::vector("print", &v)
}
pub(super) fn samples() {
    use crate::output;
    /*fixture*/
    let traffic = Traffic(FileIo::default()).to_string();
    let given = Given::default().to_string();
    let mut batches = Vec::new();
    let mut ranks = Vec::new();
    for raw in std::str::from_utf8(&out).unwrap().split_inclusive('\n') {
        let value: serde_json::Value = serde_json::from_str(raw).unwrap();
        let num = |key: &str| value[key].as_u64().unwrap();
        let phase = value["phase"].as_str().unwrap();
        let tail = raw
            .split_once("\"rows\":100,")
            .unwrap()
            .1
            .strip_suffix("}\n")
            .unwrap();
        compare(
            0,
            &[1, 100],
            &["native", "mixed", "inline", phase, "field", tail],
            raw,
        );
        let id = match phase {
            "isolated-100-schedule" => {
                compare(8, &[100, 50], &[], tail);
                15
            }
            "isolated-100-batch" => {
                let batch = num("batch");
                let args = [
                    "batch",
                    "reply_ns",
                    "offer_ns",
                    "service_ns",
                    "service_calls",
                    "busy_retries",
                    "arrival_ns",
                    "started_ns",
                    "queued_ns",
                    "background_wait_ns",
                    "first_worker_call",
                    "last_worker_call",
                ]
                .map(num);
                compare(4, &args, &[&traffic, &traffic, &given, &traffic], tail);
                batches.push(tail);
                crate::vector("service", &args.map(|n| n as u8));
                assert_eq!(batch as usize, batches.len());
                16
            }
            "isolated-100-service" | "isolated-100-between-service" => {
                let is_between = phase.ends_with("between-service");
                let event = &tail[tail.find("\"started_ns\"").unwrap()..];
                let a = num("started_ns");
                let b = num("ended_ns");
                compare(5, &[a, b, b - a, 0], &[&traffic], event);
                if is_between {
                    compare(
                        9,
                        &[num("before_batch"), num("call"), num("worker_call")],
                        &[event],
                        tail,
                    );
                    18
                } else {
                    compare(
                        7,
                        &[num("batch"), num("call"), num("worker_call")],
                        &[event],
                        tail,
                    );
                    17
                }
            }
            "isolated-100-rank" => {
                let slot = num("batch") as usize - 1;
                compare(10 + ranks.len() as u8, &[], &[batches[slot]], tail);
                ranks.push(slot as u8);
                19
            }
            "isolated-100-summary" => {
                compare(14, &[3], &[&given, &traffic, &traffic], tail);
                20
            }
            _ => panic!(),
        };
        compare(id, &[100], &[], phase)
    }
    let mut v = vec![3, 40, 40, 35];
    v.extend(ranks);
    crate::vector("ranks", &v);
    for n in [1, 2, 19, 20, 21, 100, 101, 255] {
        let replies = (0..n)
            .map(|i| reply(0, 0, 1, 2, ((11 * i) % 29 + 3) as u64, 0))
            .collect::<Vec<_>>();
        let mut v = vec![n as u8];
        v.extend(replies.iter().map(|r| r.reply_ns as u8));
        let mut out = vec![];
        output::pace(label, &mut out, 100, Duration::ZERO, first, &replies, &[]).unwrap();
        for line in std::str::from_utf8(&out)
            .unwrap()
            .lines()
            .filter(|s| s.contains("\"rank\":"))
        {
            let value: serde_json::Value = serde_json::from_str(line).unwrap();
            v.push((value["batch"].as_u64().unwrap() - 1) as u8)
        }
        crate::vector("ranks", &v);
    }
    for x in [0, 1, 17, 1000000000000u64] {
        let io = FileIo {
            write_bytes: x,
            sync_calls: x + 1,
            directory_syncs: x + 2,
            read_calls: x + 3,
            read_bytes: x + 4,
            write_calls: x + 5,
            ..FileIo::default()
        };
        compare(
            1,
            &[x, x + 1, x + 2, x + 3, x + 4, x + 5],
            &[],
            &Traffic(io).to_string(),
        );
        let given = Given {
            puts: x,
            key_bytes: x + 1,
            value_bytes: x + 2,
            deletes: x + 3,
            fields: x + 4,
        };
        compare(2, &[x, x + 1, x + 2, x + 3, x + 4], &[], &given.to_string());
        let asked = Asked {
            gets: x,
            ranges: x + 2,
            keys: x + 4,
        };
        compare(3, &[x + x + 2, x, x + 2, x + 4], &[], &asked.to_string());
        let e = Timed {
            start: at(3),
            end: at(10),
            operation: WorkerOperation::Commit { io, busy: true },
        };
        compare(
            5,
            &[3, 10, 7, 1],
            &[&Traffic(io).to_string()],
            &output::event(first, &e).to_string(),
        );
    }
}

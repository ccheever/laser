use crate::{k, random};
fn field(data: &mut Vec<u8>, s: &str) {
    data.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
    data.extend(s.as_bytes());
}
pub fn run(record: bool) {
    let names = [
        "", "a", "b", "x/y", "λ", "\0", "灯\n", "a\"", "x\\y", "\r", "x", "a/",
    ];
    let mut seed = 23177931;
    let mut count = 0;
    for i in 0..if record { 384 } else { 1_000_000 } {
        let tool = names[random(&mut seed) % names.len()];
        let name = names[random(&mut seed) % names.len()];
        let flag = (i % 3) as u32;
        let fields = if i % 2 == 0 { "" } else { "{\"name\":\"b\"}" };
        let first = i % 4 < 2;
        let done = i % 19 == 0;
        let mut expected = if first {
            "["
        } else if done {
            ""
        } else {
            ","
        }
        .to_owned();
        if done {
            expected.push(']')
        } else {
            expected.push_str(&crate::panel_row(tool, name, flag, fields))
        }
        let mut buf = [0; 512];
        let n = k::st_catalog(
            tool.as_bytes(),
            name.as_bytes(),
            fields.as_bytes(),
            flag,
            first,
            done,
            &mut buf,
        )
        .unwrap();
        assert_eq!(n, expected.len() as i64, "{tool:?} {name:?} {flag}");
        assert_eq!(
            &buf[..n as usize],
            expected.as_bytes(),
            "{tool:?} {name:?} {flag}"
        );
        let tags = [(random(&mut seed) % 7) as u32, 6, flag];
        let joined = format!("{tool}{name}{tool}");
        let ends = [
            u32::try_from(tool.len()).unwrap(),
            u32::try_from(tool.len() + name.len()).unwrap(),
            u32::try_from(joined.len()).unwrap(),
        ];
        let start = (i % 4) as u32;
        let root = i % 7 < 4;
        let lookup = i % 9 < 5;
        let key = if i % 2 == 0 { tool } else { name };
        let result = [tool, name, tool]
            .iter()
            .enumerate()
            .skip(start as usize)
            .find(|(j, v)| {
                (if root {
                    tags[*j] == 6
                } else {
                    lookup || tags[*j] <= 2
                }) && (!lookup || **v == key)
            })
            .map_or(u32::MAX, |(j, _)| j as u32);
        assert_eq!(
            k::st_dev_select(
                joined.as_bytes(),
                &ends,
                &tags,
                start,
                root,
                lookup,
                key.as_bytes()
            )
            .unwrap(),
            result,
            "{tool:?} {name:?} {tags:?} {key:?}"
        );
        let split = joined.rsplit_once('/').map_or(0, |(s, _)| s.len() + 1);
        assert_eq!(
            k::st_command_split(joined.as_bytes()).unwrap() as usize,
            split,
            "{joined:?}"
        );
        if record {
            let mut data = vec![flag as u8, first as u8, done as u8];
            for s in [tool, name, fields, expected.as_str(), joined.as_str(), key] {
                field(&mut data, s)
            }
            for x in ends.into_iter().chain(tags).chain([
                start,
                root as u32,
                lookup as u32,
                result,
                split as u32,
            ]) {
                data.extend(x.to_le_bytes())
            }
            for b in data {
                print!("{b:02x}")
            }
            println!()
        }
        count += 1;
    }
    if !record {
        println!("{count}")
    }
}

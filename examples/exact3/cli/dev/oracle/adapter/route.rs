use crate::bridge::library as k;

fn read_routes(dir: &Path) -> Vec<RouteRow> {
    let source = fs::read(dir.join("routes.json")).unwrap_or_default();
    read_rows(&source)
}
fn read_rows(source: &[u8]) -> Vec<RouteRow> {
    let mut tape = vec![0; source.len()];
    let mut canon = vec![0; source.len() + 32];
    let mut text = vec![0; canon.len()];
    let mut words = vec![0; 80];
    loop {
        let n = k::xcli_routes(source, &mut tape, &mut canon, &mut text, &mut words).unwrap();
        if n == -1 {
            canon.resize(canon.len() * 2, 0);
            text.resize(canon.len(), 0);
            words.resize(words.len() * 2, 0);
            continue;
        }
        let string = |r: u64| {
            if r == 0 {
                return None;
            }
            let p = (r >> 32) as usize - 1;
            Some(
                std::str::from_utf8(&text[p..p + (r as u32 as usize)])
                    .unwrap()
                    .to_owned(),
            )
        };
        return words[..5 * n as usize]
            .chunks_exact(5)
            .map(|r| RouteRow {
                pattern: string(r[0]).unwrap(),
                document: string(r[1]),
                param_map: string(r[2]).unwrap_or_default(),
                status: r[3].checked_sub(1).map(|s| s as u16),
                redirect: string(r[4]),
            })
            .collect();
    }
}
impl RouteRow {
    fn location(&self, raw: &str, target: &str) -> Option<String> {
        let mut a = vec![0; 512];
        let mut d = vec![0; raw.len() + target.len() + 32];
        loop {
            let n = k::xcli_location(
                self.document.is_some(),
                raw.as_bytes(),
                self.pattern.as_bytes(),
                target.as_bytes(),
                self.param_map.as_bytes(),
                &mut a,
                &mut d,
            )
            .unwrap();
            match n {
                -1 => {
                    a.resize(2 * a.len(), 0);
                    d.resize(2 * d.len(), 0);
                }
                -2 => return None,
                _ => {
                    d.truncate(n.try_into().unwrap());
                    return Some(String::from_utf8(d).unwrap());
                }
            }
        }
    }
}
pub fn match_route<'a>(routes: &'a [RouteRow], path: &str) -> Option<&'a RouteRow> {
    let mut slot = 0;
    for (i, row) in routes.iter().enumerate() {
        let hit = k::xcli_route(
            (i + 1).try_into().unwrap(),
            slot,
            row.pattern.as_bytes(),
            path.as_bytes(),
        )
        .unwrap();
        slot = hit as u32;
        if hit >> 32 != 0 {
            break;
        }
    }
    slot.checked_sub(1).map(|i| &routes[i as usize])
}

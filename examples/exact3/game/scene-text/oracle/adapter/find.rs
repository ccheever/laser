pub fn value_at(files: &Files, path: &str) -> Result<(usize, Option<String>), Refusal> {
    run_edit(None, files, path, "", Seeds::default(), 0).map(|r| (r.file, r.was))
}
pub fn rewrite(desc: &Desc, files: &Files, path: &str, value: &str) -> Result<Rewritten, Refusal> {
    rewrite_with(desc, files, path, value, Seeds::default())
}
fn rewrite_with(
    desc: &Desc,
    files: &Files,
    path: &str,
    value: &str,
    seeds: Seeds,
) -> Result<Rewritten, Refusal> {
    run_edit(Some(desc), files, path, value, seeds, 2)
}
pub(crate) fn splice(
    files: &Files,
    path: &str,
    value: &str,
    seeds: Seeds,
) -> Result<Rewritten, Refusal> {
    run_edit(None, files, path, value, seeds, 1)
}

fn run_edit(
    desc: Option<&Desc>,
    files: &Files,
    path: &str,
    value: &str,
    seeds: Seeds,
    mode: u32,
) -> Result<Rewritten, Refusal> {
    let mut job = [0; 2];
    let mut result = 0;
    let mut canonical = String::new();
    let mut new = "";
    let mut place = [0; 3];
    let mut text = String::new();
    let mut refusals = vec![];
    loop {
        let op =
            st_k::st_edit_next(&mut job, mode, files.len().try_into().unwrap(), result).unwrap();
        let file = job[1] as usize;
        result = match op {
            1 => {
                let trim = st_k::st_trim(value.as_bytes()).unwrap();
                new = &value[(trim & u64::from(u32::MAX)) as usize..(trim >> 32) as usize];
                u32::from(!alone(new))
            }
            2 => match canonical_path(path) {
                Ok(p) => {
                    canonical = p;
                    0
                }
                Err(_) => 1,
            },
            3 => crate::parse::place(
                lex(&files[file].1, &mut vec![], seeds),
                &canonical,
                seeds,
                &mut place,
            ),
            4 => {
                let old = &files[file].1;
                let mut buf = vec![0; old.len() + path.len() + new.len() + 4];
                let n = st_k::st_splice(
                    old.as_bytes(),
                    path.as_bytes(),
                    new.as_bytes(),
                    &place,
                    &mut buf,
                )
                .unwrap();
                buf.truncate(usize::try_from(n).unwrap());
                text = String::from_utf8(buf).unwrap();
                0
            }
            5 => {
                let mut after = files.to_vec();
                after[file].1 = text.clone();
                refusals = scene::check(desc.unwrap(), &after, Seeds::default()).diagnostics;
                u32::from(!refusals.is_empty())
            }
            0 => {
                let span = (place[0] as usize, place[1] as usize);
                let was = (place[2] == 0).then(|| files[file].1[span.0..span.1].to_owned());
                return Ok(Rewritten {
                    file,
                    text,
                    span,
                    was,
                });
            }
            8..=15 => {
                use Unwritable::*;
                let why = [Path, Value, Missing, LeftOut, Grows, Variant, Step, Refused]
                    [(op - 8) as usize];
                return Err(Refusal {
                    path: path.into(),
                    why,
                    refusals,
                });
            }
            _ => unreachable!(),
        };
    }
}
fn role(tag: u32) -> Role {
    match tag {
        3 => Role::Row,
        4 => Role::Look,
        _ => unreachable!(),
    }
}
pub(crate) fn ambiguous_blocks(desc: &Desc, files: &Files) -> Option<String> {
    let near = crate::near::Near::new(0, Seeds::default());
    let mut names = vec![];
    let mut ends = vec![];
    for (_, text) in files {
        let t = lex(text, &mut vec![], Seeds::default());
        crate::parse::tuning(t, true, |tag, ty, _| {
            if let Ok((_, qualified)) = desc.tool(role(tag), &ty, &near) {
                names.extend_from_slice(ty.as_bytes());
                ends.push((u64::from(tag) << 32) | u64::from(u32::try_from(names.len()).unwrap()));
                names.extend_from_slice(qualified.as_bytes());
                ends.push(names.len() as u64);
            }
        });
    }
    let mut buf = vec![0; names.len() + 160];
    let n = st_k::st_ambiguity(&names, &ends, &mut buf).unwrap();
    buf.truncate(usize::try_from(n).unwrap());
    (n != 0).then(|| String::from_utf8(buf).unwrap())
}

pub(crate) fn trees(files: &Files) -> Vec<(usize, Role, String, String, Value)> {
    let mut out = vec![];
    for (i, (_, text)) in files.iter().enumerate() {
        let t = lex(text, &mut vec![], Seeds::default());
        crate::parse::tuning(t, false, |tag, ty, row| {
            let (key, v) = row.unwrap();
            out.push((i, role(tag), ty, key, v))
        });
    }
    out
}

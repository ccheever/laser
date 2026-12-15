use crate::{
    captures::{atomic_write, data_path, parse_frames},
    document::Node,
    engine::{read_for, Reading},
    geometry::{compare_all, Comparison, Frames},
    lc_inline_abi as k,
};

pub fn digest(family: &str, node: &Node) -> String {
    let (page, extra): (&[u8], &[u8]) = if k::lc_inline_paragraph(family.as_bytes()).unwrap() {
        (
            include_bytes!("../paragraph-page.mjs"),
            include_bytes!("../../data/flow-square.ttf"),
        )
    } else {
        (
            include_bytes!("../browser.mjs"),
            crate::scroll_hosts::OBSERVATION.as_bytes(),
        )
    };
    let html = node.browser_html();
    let mut scratch = vec![0; page.len() + extra.len().max(32) + html.len() + 2];
    let mut bytes = [0; 32];
    assert!(k::lc_controls_inline_control_digest(
        family.as_bytes(),
        page,
        extra,
        html.as_bytes(),
        &mut scratch,
        &mut bytes
    )
    .unwrap());
    String::from_utf8(bytes.to_vec()).unwrap()
}

pub fn expected(data: &str, pos: &mut [u32; 3], name: &str, digest: &str) -> Frames {
    assert_eq!(
        k::lc_controls_inline_compare_with_digest(
            data.as_bytes(),
            name.as_bytes(),
            digest.as_bytes(),
            pos
        )
        .unwrap(),
        0,
        "{name}"
    );
    let fields = &data[pos[1] as usize..pos[2] as usize];
    parse_frames(
        0,
        fields
            .split('\t')
            .take(if fields.is_empty() { 0 } else { usize::MAX }),
    )
    .unwrap()
}

pub fn compare(
    family: &str,
    cases: &[(String, Node)],
    digest: impl Fn(&Node) -> String,
    seed: impl Fn(&mut Frames),
) -> Vec<(String, Comparison)> {
    let data = std::fs::read_to_string(data_path(&format!("controls-{family}.tsv"))).unwrap();
    assert_eq!(
        k::lc_inline_rows(data.as_bytes()).unwrap() as usize,
        cases.len()
    );
    let mut pos = [0; 3];
    let mut out = Vec::new();
    for (name, node) in cases {
        let want = expected(&data, &mut pos, name, &digest(node));
        let got = read_for(super::inline::harness(), node);
        let mut result = Comparison::default();
        let frames = match got {
            Ok(Reading::Frames(mut actual)) => {
                seed(&mut actual);
                result = compare_all(&want, &actual);
                true
            }
            other => {
                println!("{name}: no frames: {other:?}");
                false
            }
        };
        match k::lc_controls_inline_compare(
            frames,
            result.difference.is_some(),
            result.unpublished.try_into().unwrap(),
        )
        .unwrap()
        {
            0 => continue,
            1 => (),
            2 => result.unpublished = 1,
            _ => unreachable!(),
        }
        out.push((name.clone(), result));
    }
    out
}

pub fn kept(file: &str, current: &str) {
    let path = data_path(file);
    let refresh = std::env::var_os("EXACT_CONTROLS_REFRESH").is_some();
    let kept = if refresh {
        String::new()
    } else {
        std::fs::read_to_string(&path).unwrap_or_default()
    };
    let mut report = [0; 82];
    match k::lc_controls_inline_matches_kept(
        kept.as_bytes(),
        current.as_bytes(),
        refresh,
        &mut report,
    )
    .unwrap()
    {
        0 => return,
        2 => {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            atomic_write(&path, current).unwrap();
            return;
        }
        1 => (),
        _ => unreachable!(),
    }
    let list = |src: &str, part: &[u32]| {
        let rows = part[1..]
            .chunks_exact(2)
            .take(part[0] as usize)
            .map(|p| &src[p[0] as usize..p[1] as usize])
            .collect::<Vec<_>>();
        format!("{} rows\n{}", part[0], rows.join("\n"))
    };
    panic!("{file} is not the list the controls give; refresh it with EXACT_CONTROLS_REFRESH=1 and read the change\nnot kept: {}\nkept and gone: {}",
        list(current,&report[..41]),list(&kept,&report[41..]));
}

pub fn render(
    corpus: crate::ranges::Corpus,
    cases: &[(String, Node)],
    captures: &[Frames],
) -> String {
    let mut out = Vec::new();
    for ((name, node), frames) in cases.iter().zip(captures) {
        let digest = crate::captures::document_digest(corpus, node);
        let reading = crate::captures::render_frames(frames);
        let mut buf = vec![0; name.len() + digest.len() + reading.len() + 3];
        let n = k::lc_controls_inline_render_row(
            name.as_bytes(),
            digest.as_bytes(),
            reading.as_bytes(),
            &mut buf,
        )
        .unwrap();
        assert_eq!(n as usize, buf.len());
        out.extend(buf);
    }
    String::from_utf8(out).unwrap()
}

pub fn capture(family: &str, rows: &str) {
    let path = data_path(&format!("controls-{family}.tsv"));
    let record = std::env::var_os("EXACT_CONTROLS_RECORD").is_some();
    let kept = if record {
        String::new()
    } else {
        std::fs::read_to_string(&path).unwrap()
    };
    match k::lc_controls_inline_browser_matches_capture_for(
        record,
        kept.as_bytes(),
        rows.as_bytes(),
    )
    .unwrap()
    {
        2 => atomic_write(&path, rows).unwrap(),
        0 => (),
        _ => panic!("browser capture differs for {family}"),
    }
}

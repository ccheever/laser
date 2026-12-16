use exact_cli::launch_abi as k;
use std::path::PathBuf;
pub(super) struct Options {
    build: exact_static_web::Build,
    previous: Option<PathBuf>,
    agent_manifest: bool,
    embed: Option<exact_static_web::EmbedBuild>,
}

fn options(args: &[String], utf8: bool, s: &mut [u32; 15]) -> Result<Options, String> {
    use exact_static_web::route_embed::HistoryMode;
    let line = k::line(args);
    let mut dst = vec![0; 144 + 10 * line.len()];
    let size = k::xcli_web_options(&line, utf8, s, &mut dst).unwrap();
    if size != 0 {
        let n = usize::try_from(size).expect("complete transfer");
        assert!(n <= dst.len());
        dst.truncate(n);
        return Err(String::from_utf8(dst).unwrap());
    }
    let word = |i: usize| s[i].checked_sub(1).map(|v| args[v as usize].clone());
    Ok(Options {
        build: exact_static_web::Build {
            app: word(1).unwrap().into(),
            out: word(2).unwrap().into(),
            development: s[7] != 0,
            fragment: word(3),
        },
        previous: word(4).map(PathBuf::from),
        agent_manifest: s[10] != 0,
        embed: (s[11] != 0).then(|| exact_static_web::EmbedBuild {
            history: match s[12] {
                0 => HistoryMode::Document,
                1 => HistoryMode::Memory,
                2 => HistoryMode::Hash,
                _ => unreachable!(),
            },
            custom_element: word(6),
        }),
    })
}
pub(super) fn parse(args: &[String]) -> Result<Options, String> {
    options(args, true, &mut [0; 15])
}

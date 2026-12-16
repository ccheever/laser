use policy::{ChunkCapabilities, DocumentCspPolicy};
use serde_json::json;

fn main() {
    for s in ["<script title='x src>y'>yes</script>","<script title='x type>y'>yes</script>", "<!--", "", "<", "a<!-->", "<!--broken", "<script", "<script>open",
        "<script>ok</script>", "<script>é</scriptfoo>", "<script src>x</script>",
        "<SCRIPT type='module'>a</script><script>b</script>",
        "<script type='importmap' type=x>p</SCRIPT>",
        "<script type=x type=module>p</SCRIPT>", "<script type>p</script>",
        "<script type=\"\" text='>'>x</script>", "<script type=modulex>x</script>",
        "<script type=\"text/javascript\">js</script>",
        "<script type=\"module\"src>j</script>", "<script\u{3000}src=z>j</script>",
        "<style><script>1</script></style>", "<title>x</title><textarea>x</textarea>",
        "<iframe>x</iframe><noembed>x</noembed><noscript>x</noscript><xmp>x</xmp>",
        "<!----><script lang='a>b'>\0</script>", "<scriptx>x</scriptx>",
        "01234567890123456789012345678901234567890😀<script>wide</script>",
        "<script type=''''''''''''''''''''''''''''''''module'''''''''''''''''''''''''''''>yes</script>"] {
        let output=policy::inline_scripts(s).map(|spans|spans.iter().map(|t|
            [t.as_ptr() as usize-s.as_ptr() as usize, t.len()]).collect::<Vec<_>>());
        println!("{}",json!(["html",s,output]));
    }
    for n in [
        0, 1, 55, 56, 63, 64, 65, 119, 120, 127, 128, 129, 255, 256, 257,
    ] {
        let data = "x".repeat(n);
        println!(
            "{}",
            json!([
                "hash",
                data,
                policy::digest(data.as_bytes()),
                policy::inline_digest(data.as_bytes())
            ])
        );
    }
    let h = policy::inline_digest(b"x");
    for (mode, flags, script, style, origins) in [
        (0, 0, vec![], vec![], vec![]),
        (0, 3, vec![h.as_str()], vec![], vec![]),
        (0, 0, vec!["x"], vec![], vec![]),
        (
            1,
            0,
            vec![h.as_str()],
            vec![],
            vec!["https://a", "https://a", "https://b"],
        ),
        (
            1,
            0,
            vec![h.as_str()],
            vec![],
            vec!["wss://abcdef", "http://x", "ws://foo", "ws://foo"],
        ),
        (1, 0, vec![h.as_str()], vec![], vec!["https://", "ws://x"]),
        (
            1,
            0,
            vec![h.as_str()],
            vec![],
            vec!["https://abcdefghijklmnopqrstuvwxyz0123456789/"],
        ),
        (
            1,
            0,
            vec![h.as_str()],
            vec![],
            vec![
                "https://abcdefghijklmnopqrstuvwxyz0123456789",
                "https://abcdefghijklmnopqrstuvwxyz0123456789",
            ],
        ),
        (2, 0, vec![], vec![], vec![]),
        (
            2,
            7,
            vec![h.as_str()],
            vec![h.as_str()],
            vec!["https://a", "https://b:65535"],
        ),
        (2, 0, vec![], vec!["bad"], vec!["bad"]),
        (2, 0, vec![], vec![], vec!["https://b:65536"]),
        (2, 1, vec![], vec![h.as_str()], vec![]),
    ] {
        let caps = ChunkCapabilities {
            links_wasm: flags & 1 != 0,
            links_verified_workers: flags & 2 != 0,
        };
        let result = match mode {
            0 => policy::build_document_csp(&script, caps),
            1 => policy::build_document_csp_with_connect(&script, caps, &origins),
            _ => policy::build_document_csp_v2(&DocumentCspPolicy {
                inline_script_digests: &script,
                inline_style_digests: &style,
                frame_origins: &origins,
                allow_self_scripts: flags & 4 != 0,
                caps,
            }),
        }
        .map_err(|e| format!("{e:?}"));
        println!(
            "{}",
            json!(["header", mode, flags, script, style, origins, result])
        );
    }
}

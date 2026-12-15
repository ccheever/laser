use std::fmt::Write;
include!(env!("PRIVATE_SCRIPT"));

fn script(s: &str, shape: &str, mode: usize) -> String {
    let history = [HistoryMode::Document, HistoryMode::Memory, HistoryMode::Hash][mode];
    sanitize_embed_body(unwrap_script(s), shape, history)
}

fn emit(kind: &str, fields: &[&str]) {
    let mut line = kind.to_owned();
    for s in fields {
        line.push('\t');
        for b in s.bytes() {
            write!(line, "{b:02x}").unwrap();
        }
    }
    println!("{line}");
}

const LOAD: &str = "const shapeData=document.currentScript.previousElementSibling,shapeSites=JSON.parse(shapeData.textContent);shapeData.remove();";
const HASH: &str = "addEventListener('hashchange',()=>{nav[5]=location.hash.slice(1);patch(r,view());});";

fn main() {
    for s in [
        "",
        "  \r\n\u{3000}",
        "\u{2028}<script>(()=>{document.activeElement})();</script>\u{85}",
        "<script>(() => {content})();</script>",
        "<script>plain</script>",
        "a</script>",
        "<script>",
        "<script></script>",
        "const r=document.currentScript.parentElement;document.currentScript.remove();document.currentScript.parentElement,document.currentScript.previousElementSibling,document.currentScript.previousSibling,document.currentScript",
        "document.head.insertAdjacentHTML('beforeend','<style>X</style>');document.body.dataset.exactMode=const r=document.body;document.documentElement.style.colorScheme=document.body.exactLaunchScript=",
        "document.activeElement document.getElementById( document.addEventListener('beforetoggle',document.querySelectorAll('[popover]:popover-open') document.head.querySelector( document.head.append(",
        "document.title=1;function documentHead(){document.title=2;else m?.remove();}tail",
        "function documentHead(){",
        "function documentHead(){else m?.remove();}",
        "window.scrollTo( scrollTo( location.replace( localStorage.setItem(routeAfKey,raw) localStorage.getItem(routeAfKey)",
        HASH,
        "document.addEventListener?.('visibilitychange',()=>{if(!document.hidden)routeFencePoll();}) document.addEventListener(' r.addEventListener(' routeSplitMedia.addEventListener('",
        "new ResizeObserver( new MutationObserver( new BroadcastChannel(",
        "document.activeElementdocument.activeElement",
        LOAD,
    ] {
        for m in 0..3 {
            emit(&format!("s{m}"), &[s, "", &script(s, "", m)]);
        }
    }
    for shape in [">", "></script>", ">1</script>", ">12345678</script>", ">z</script></script>", "<x>document.activeElement</script>!", "></scripT>", "xx</script>"] {
        emit("s1", &[LOAD, shape, &script(LOAD, shape, 1)]);
    }
    for n in [255,256,257,1024] {
        let suffix="docuconst r=document.currentScript.parentElement;ment.activeElement";
        let input="x".repeat(n-suffix.len())+suffix;
        emit("s1",&[&input,"",&script(&input,"",1)]);
    }
    let input="x".repeat(256)+LOAD;
    let shape="<s>document.activeElement;window.scrollTo(1)</script>";
    emit("s1",&[&input,shape,&script(&input,shape,1)]);
    for (root, scheme, mode, layout, html) in [
        ("a", None, "", "", ""),
        ("app", Some(""), "mode", "x", "<h1>Hi</h1>"),
        ("_1", Some("dark"), "", "</STYLE><!--", "é"),
        ("root", Some("light dark"), "q", "body{width:50%}", "🎯"),
    ] {
        let answer = fragment_document(root, scheme, mode, layout, html);
        emit(if scheme.is_some() {"f1"} else {"f0"}, &[root,scheme.unwrap_or_default(),mode,layout,html,&answer]);
    }
}

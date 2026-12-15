// Private-body oracle. Only the borrowed fields used by bundle_module are present.
struct Page {
    html: String,
    shape_data: String,
    activation: String,
    press_haptic: bool,
}
struct Plan {
    router: Option<()>,
}
mod route_window {
    pub fn app_id_hash(_: &super::Plan, supplied: Option<&str>) -> String {
        supplied.unwrap().to_owned()
    }
}
mod press_haptic {
    pub fn install(arguments: &str) -> String {
        format!("({})({arguments});", include_str!(env!("HAPTIC_JS")))
    }
}
mod history {
    include!(env!("PRIVATE_HISTORY"));
}
use history::{embed_adapter, light_scope_css, shadow_css, EmbedBuild, HistoryMode};
include!(env!("PRIVATE_BUNDLE"));

fn main() {
    for (i, history) in [HistoryMode::Document, HistoryMode::Memory, HistoryMode::Hash].into_iter().enumerate() {
        let page = Page {
            html: "<main>é\n\"</main><x>[]</script><script>document.activeElement</script>".into(),
            shape_data: "<x>[]</script>".into(),
            activation: "<script>document.activeElement</script>".into(),
            press_haptic: i==2,
        };
        let plan = Plan { router: (i!=0).then_some(()) };
        let embed = EmbedBuild { history, custom_element: (i==1).then(|| "x-notes-embed".into()) };
        let css = "html,body{color:red}:root{content:\"α\"}";
        let hash = "abcdef0123456789";
        let answer = bundle_module(&plan,&page,css,&embed,Some(hash));
        let fields = [&page.html[..], &page.shape_data, &page.activation, css, hash, embed.custom_element.as_deref().unwrap_or(""), &answer];
        println!("{}\t{}", i, fields.map(|s| s.as_bytes().iter().map(|b| format!("{b:02x}")).collect::<String>()).join("\t"));
    }
}

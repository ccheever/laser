// Extra application inputs pass through the public API in both builds.
// Only IDs, messages, spans and borrowed words cross the comparison boundary.
use contract_lower::{dataset, editor_grammar, vocab, Profile};
use std::{env, fs, path::Path};
fn main() {
    use contract_lower::part_colors;
    use exact_kernel_style::{PropId, StyleId};
    println!(
        "word {:?} {} {}",
        dataset::word("data-foo"),
        dataset::is_word("a-9"),
        dataset::reserved("exact-foo")
    );
    println!(
        "word-ok {} {:?}",
        dataset::is_word("hello"),
        dataset::word("no")
    );
    println!(
        "colors {:?} {:?}",
        part_colors::property("exact-scrollbar-color"),
        part_colors::components("scrollbar-color", "red blue")
    );
    println!(
        "grammar {:?} {:?}",
        editor_grammar::generate_textmate_grammar().to_string(),
        editor_grammar::generate_treesitter_grammar()
    );
    println!(
        "names {:?} {:?} {:?} {:?}",
        vocab::tags().iter().map(|p| p.0).collect::<Vec<_>>(),
        vocab::attrs().iter().map(|p| p.0).collect::<Vec<_>>(),
        vocab::renamed(),
        vocab::html_tags()
    );
    println!("descriptors {:?} {:?}", vocab::tags(), vocab::attrs());
    println!(
        "fields {:?} {:?} {:?} {:?} {:?}",
        vocab::compile_attr("unknown").map(|a| a.name),
        vocab::screen_lock_note("wakelock"),
        vocab::accepts(PropId::Target),
        vocab::tag_note("iframe"),
        vocab::collection_edge_refusal("reachstart")
    );
    println!(
        "roles {:?} {:?} {}",
        vocab::color_roles(),
        vocab::transition_properties(),
        vocab::detent_word("medium")
    );
    for id in StyleId::ALL {
        println!(
            "schema {:?} {:?} {:?} {:?} {:?} {}",
            id,
            vocab::default(id),
            vocab::codec(id),
            vocab::authored_names(id),
            vocab::style_hosts(id),
            vocab::takes_roles(id)
        );
    }
    for body in [
        "input type=\"text\" appearance=\"auto\" background-color=\"#ff0000\" aria-label=\"text\"",
        "button background-color=\"#ff0000\" aria-label=\"red\"",
        "column data-bad=\"ok\"",
        "column data-exact=\"x\"",
        "column\n      ::selection\n        color=\"red\"",
    ] {
        println!(
            "control {body:?} {:?}",
            editor_grammar::check_source(&format!("component App\n  view\n    {body}\n"), None)
        );
    }
    let path = env::var("RUST_TREE").unwrap() + "/contract/lower/src/dataset.rs";
    let src = fs::read_to_string(path).unwrap();
    for row in dataset::PAINT_PARTS {
        println!("paint {row:?}");
    }
    for row in contract_lower::part_colors::COLORS {
        println!("color {row:?}");
    }
    for row in vocab::COMPILE_ATTRS {
        println!("compile {:?}", (row.name, row.accepts, row.only, row.note));
    }
    println!(
        "notes {:?}",
        (vocab::CONTEXTUAL, vocab::TAG_NOTES, vocab::TRANSFER_FIELDS)
    );
    println!(
        "messages {:?}",
        (
            vocab::BUTTON_DEFAULT_NOTE,
            vocab::BOX_TRANSFORM_REFUSAL,
            vocab::MODULE_NOTE,
            vocab::DATA_NOTE
        )
    );
    for (name, value) in [
        ("box-shadow", "0 1px 2px red"),
        ("box-shadow", "bad"),
        ("transition", "box-shadow 110ms ease"),
        ("transition", "all 1s"),
    ] {
        let source = format!("component App\n  view\n    input type=\"range\" aria-label=\"Size\"\n      ::slider-thumb\n        {name}=\"{value}\"\n");
        println!(
            "slider {name} {value} {:?}",
            editor_grammar::check_source(&source, None)
        );
    }
    let examples = src.split("fn gesture_attr_lowers_to_").nth(1).unwrap();
    for case in examples.split("r#\"component App").skip(1) {
        let source = format!("component App{}", case.split("\"#").next().unwrap());
        println!(
            "gesture {:?} {:?}",
            source,
            editor_grammar::check_source(&source, None)
        );
    }
    for value in [
        "box-shadow 110ms ease",
        "all 1s",
        "width 1s",
        "box-shadow 1s, opacity 1s",
        "box-shadow 1s; color:red",
        "box-shadow 1s\n",
        "box-shadow 1s ease-in",
        "box-shadow 0s",
        "box-shadow 1s<",
        "box-shadow 1s\\",
        "box-shadow 1s\"",
    ] {
        println!(
            "motion {value:?} {}",
            dataset::part_value("transition", value)
        );
    }
    for s in [
        "bad",
        "data-",
        "data-time",
        "aria-thing",
        "map-view",
        "align-items",
        "column-span",
        "page-break-before",
        "page-break-inside",
        "page-break-after",
        "div",
        "colum",
        "app-grid",
        "writing-mode",
        "-exact-press-scale",
        "placeholder-color",
        "widht",
        "vieu",
        "qqqqzzzzxxx",
        "className",
        "view",
    ] {
        println!(
            "hints {s:?} {:?} {:?}",
            vocab::open_set(s),
            vocab::refusal(s)
        );
    }
    for name in [
        "border",
        "border-top",
        "border-right",
        "border-bottom",
        "border-left",
        "text-decoration",
        "columns",
        "column-rule",
        "outline",
        "column-count",
        "column-rule-width",
        "font",
        "text-box",
        "vertical-align",
        "scroll-timeline",
        "view-timeline",
    ] {
        println!("shorthand {name} {:?}", vocab::shorthand_rows(name));
    }
    for values in [
        "large medium",
        "fit-content 100%",
        "medium 50%",
        "0 1",
        "3 4 5",
        "80% 98% large",
        "12 medium",
        "1% 2",
        "large fit-content",
        "medium large",
        "bad 1",
    ] {
        let words: Vec<_> = values.split_whitespace().collect();
        println!("detents {values} {:?}", vocab::detent_out_of_order(&words));
    }
    let root = env::var("VOCAB_FIXTURE").unwrap();
    for class in ["Card", "(active ? Card : Plain)"] {
        let source = format!("style Card\n  mix-blend-mode=\"multiply\"\nstyle Plain\n  mix-blend-mode=\"normal\"\ncomponent App\n  state active = false\n  view\n    column class={class}\n      column class=Card\n");
        let file = contract_syntax::parse(&source).unwrap();
        let checked = contract_types::check(&file, contract_lower::tags::style).unwrap();
        let analysis = contract_analyze::check(&checked).unwrap();
        let mut warnings = Vec::new();
        let result = contract_lower::lower_all(
            &checked,
            &analysis,
            Some(Path::new(&root)),
            false,
            Profile::Web,
            Some(&mut warnings),
        );
        println!("class-host {class} {:?} {warnings:?}", result.map(|_| ()));
    }
    for body in [
        "column data-z=\"Z\" data-a=\"A\" hatch=\"card\"\n      text \"one\" data-t=\"T\"",
        "input type=\"range\" aria-label=\"Size\"\n      ::slider-thumb\n        width=24",
        "input type=\"range\" aria-label=\"Size\"\n      ::slider-thumb\n        width=3.5",
        "column data-title=\"t\"",
        "column hatch=\"123\"",
        "column mix-blend-mode=\"multiply\"",
        "column mix-blend-mode=\"normal\"",
        "column mix-blend-mode=\"multiply\"\n      column mix-blend-mode=\"screen\"",
        "column scrollbar-color=\"auto\"",
        "column scrollbar-color=\"red blue\"",
        "column scrollbar-color=\"red notacolor\"",
        "column scrollbar-color=\"notacolor blue\"",
        "column scrollbar-color=\"red\"",
    ] {
        let source = format!("component App\n  view\n    {body}\n");
        let file = contract_syntax::parse(&source).unwrap();
        println!(
            "words {body:?} {:?} {:?}",
            dataset::data_words(&file),
            dataset::hatch_words(&file)
        );
        let checked = contract_types::check(&file, contract_lower::tags::style).unwrap();
        let analysis = contract_analyze::check(&checked).unwrap();
        let mut warnings = Vec::new();
        let result = contract_lower::lower_all(
            &checked,
            &analysis,
            Some(Path::new(&root)),
            false,
            Profile::Web,
            Some(&mut warnings),
        );
        println!(
            "lower {:?} {:?}",
            result.map(|(plan, _)| (0..plan.bindings.len())
                .map(|i| {
                    let b = plan.binding(exact_plan::BindingsId(u32::try_from(i).unwrap()));
                    (
                        b.kind,
                        b.id,
                        b.expr.offset,
                        b.expr.len,
                        b.written,
                        plan.code(b.expr).to_vec(),
                    )
                })
                .collect::<Vec<_>>()),
            warnings
        );
    }
}

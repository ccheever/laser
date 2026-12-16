"""Reuse the crate collectors for the exact three groups of test inputs."""
from pathlib import Path
import shutil


def between(text, begin, end):
    return text[text.index(begin):text.index(end,text.index(begin))]


def prepare_vectors(harness, web, shared, env):
    manifest = harness/"Cargo.toml"
    manifest.write_text(manifest.read_text()+'observe = ["monitor"]\n'
                        '[[bin]]\nname="web-generate"\npath="generate.rs"\n')
    for f in ("codecs.rs","slot.rs","work.rs","slot_generated.rs"):
        shutil.copy(shared/f,harness)
    with (harness/"slot.rs").open("a") as out:
        fragment = between((shared/"slot.rs").read_text(),"fn head_case(", '    println!("\\tdst[0]=42')
        fragment = fragment.replace("fn head_case(", "fn selected_case(")
        fragment = fragment.replace('case("heads", i);','case("edges_work", 200+i);')
        fragment = fragment.replace("    let result =", "    web::take_crc32_bytes();\n    let result =")
        fragment = fragment.replace("    let code =", "    let charge=web::take_crc32_bytes();\n    let code =")
        out.write(fragment+Path("oracle/open.rs").read_text())
        out.write(Path("oracle/heads.rs").read_text())
        out.write(Path("oracle/list_roots.rs").read_text())
    slot = harness/"slot.rs"
    slot.write_text(slot.read_text().replace("    case(\"heads\", i);", "    selected_case(i,b,rule);\n    case(\"heads\", i);"))
    random = harness/"slot_generated.rs"
    random.write_text(random.read_text().replace("    let expected = web::read_slots(b, store);",
                                                  Path("oracle/open_generated.rs").read_text()))
    # Preserve the shared reader projection. Only writes need the extra word.
    slots=random.read_text()
    assert slots.count("let loan = layout_loan(&layout);")==1
    slots=slots.replace("let loan = layout_loan(&layout);",
                        "let loan = super::write_layout_loan(&layout);")
    count="        layout.list.count = r.next() as u32 | 1;"
    assert slots.count(count)==1
    slots=slots.replace(count, count+"""
        if i % 17 == 0 { layout.list.root.as_mut().unwrap().file = 0; }""")
    random.write_text(slots)
    # The randomized codec comparisons are independent of group H's clock trace.
    generated = (shared/"generate.rs").read_text()
    generated = generated.replace("mod clock_trace;", "").replace("    clock_trace::verify();","")
    generated = generated.replace("mod slot_generated;", "mod slot_generated; mod observe;")
    generated = generated.replace("0..1_000_000", "0..std::env::args().nth(1).unwrap().parse::<u32>().unwrap()")
    # Keep the original stream by default. Allow an independent replay
    # without editing the shared collector or its seed constant.
    assert generated.count("let mut r = Stream(SEED);")==1
    generated=generated.replace("let mut r = Stream(SEED);", """
    let seed = std::env::args().nth(2).map(|s| s.parse::<u64>().unwrap()).unwrap_or(SEED);
    let mut r = Stream(seed);""").replace("{SEED", "{seed")
    split="    let split = entry.len() / 2;"
    assert generated.count(split)==1
    generated=generated.replace(split,Path("oracle/format_generated.rs").read_text()+split)
    selector="    let selector = web::Selector {"
    assert generated.count(selector)==1
    generated=generated.replace(selector,Path("oracle/stream_generated.rs").read_text()+selector)
    (harness/"generate.rs").write_text(generated)
    (harness/"adapter").mkdir(exist_ok=True)
    shutil.copy(shared/"adapter/codec.rs",harness/"adapter")
    shutil.copytree(web/"src/format",harness/"format",dirs_exist_ok=True)
    shutil.copy(web/"src/format.rs",harness)
    shutil.copytree(web/"src/observe",harness/"observe",dirs_exist_ok=True)
    shutil.copy(web/"src/observe.rs",harness)
    heads = (web/"src/native/heads_tests.rs").read_text()
    layout = (web/"tests/native_parts/layout.rs").read_text()
    header = (web/"tests/checks/headers.rs").read_text()
    (harness/"heads.rs").write_text(between(heads,"const STORE","fn read("))
    (harness/"layout.rs").write_text(between(layout,"fn layout(","#[test]"))
    original = (web/"src/format.rs").read_text()
    counts = between(original, "thread_local! {", "fn scalar_span").rsplit("#[cfg",1)[0]
    corrupt = between(original, "    pub(crate) fn corrupt(", "    pub(crate) fn update(")
    (harness/"corrupt.rs").write_text(counts+"use format::Wide;\nimpl Wide {\n"+corrupt+"}\n")
    projections = (shared/"adapter/slot.rs").read_text().split("fn decode_slots(")[0]
    projections+=Path("oracle/adapter/write_layout.rs").read_text()
    (harness/"projections.rs").write_text('mod format;\nuse exact_store_web::native::{Slot,runs,parts};\n'+projections)
    env.update(SW_HEADS=str(harness/"heads.rs"), SW_LAYOUT=str(harness/"layout.rs"),
               SW_WORK=str(harness/"corrupt.rs"), SW_FORMAT=str(harness/"projections.rs"))
    main = (shared/"main.rs").read_text()
    arch = between((shared/"records.rs").read_text(),'    codecs::case("arch"', "    let mut i = 0;")
    meter = (shared/"meter.rs").read_text()
    multipart = meter[meter.index("fn multipart()"):].replace("observed_format::*","format::*")
    multipart = multipart.replace("space::{case, literal}", "codecs::case, literal")
    (harness/"main.rs").write_text(
        '#![allow(dead_code, unused_imports)]\nmod format; mod observe; mod codecs; mod slot; mod work; mod edges;\n'
        +between(header, "const LATER:", "];")+" ];\n"
        +between(main, "use exact_store_web::native", "fn main()")
        +main[main.index("fn matrix()"):] + multipart
        +"fn main(){\n"+arch+"crc(); matrix(); codecs::tests(); codecs::words(); slot::tests(); slot::edges(); slot::meters(); slot::list_roots(); multipart(); edges::tests(); }\n")
    shutil.copy("oracle/edges.rs",harness)


def host_vectors(fresh, recorded):
    """Replay both hosts if the CPU feature queries returned different answers."""
    import re
    def shape(text):
        # Only the arch query and the Rust observer's choice of CRC form
        # can vary. Every byte, size, table length and other answer must match.
        text = re.sub(r'return sw_ieee_instructions\(arm: (?:true|false), available: (?:true|false)\)==(?:true|false)',
                      'feature query', text)
        return re.sub(r'sw_a_form\(op: ([012]), available: (true|false), testing: false, size: (\d+)\)(!=[012]:)?',
                      lambda m: f'form({m[1]}, {m[3]})' + (':' if m[4] else ''), text)

    current = fresh.split("@export_abi")
    previous = recorded.split("@export_abi")
    more = []
    assert len(current)==len(previous), "different numbers of vector blocks"
    for live, saved in zip(current, previous):
        if live == saved:
            continue
        name = re.search(r'pub fn test_sw_(arch|edges_work)_0\(', live)
        assert name and shape(live) == shape(saved), live[:100]
        query = r"sw_ieee_instructions\(.*?\)" if name[1]=="arch" else r"sw_a_form\(op: 0, available: \w+"
        assert re.search(query, live)[0] != re.search(query, saved)[0]
        more.append("@export_abi" + saved.replace(name[0], name[0].replace("_0(", "_99(")))
    return fresh + "".join(more)


def check_vector_lengths():
    """Python 3.9 zip stops at the shorter input. Neither side may shrink."""
    short = "@export_abi\n"
    long = short + short
    for live, saved in ((long, short), (short, long)):
        try:
            host_vectors(live, saved)
        except AssertionError as mismatch:
            assert str(mismatch) == "different numbers of vector blocks"
        else:
            raise AssertionError("accepted a missing vector block")

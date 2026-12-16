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
        out.write(Path("oracle/heads.rs").read_text())
    # The randomized codec comparisons are independent of group H's clock trace.
    generated = (shared/"generate.rs").read_text()
    generated = generated.replace("mod clock_trace;", "").replace("    clock_trace::verify();","")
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
        +"fn main(){\n"+arch+"crc(); matrix(); codecs::tests(); codecs::words(); slot::tests(); slot::edges(); slot::meters(); multipart(); edges::tests(); }\n")
    shutil.copy("oracle/edges.rs",harness)

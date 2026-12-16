"""Route real publication through the joined archive, store and recipe workers."""
import store_overlay

case="changed_input_refuses_only_the_unverified_archive_and_catalogue"
entries={"publisher":("publish_with_compiler","catalogue_publication_tests.rs",case)}


def install(source,adapters,probes):
    a=source.index("fn publish_with_compiler(")
    b=source.index("\n}",a)+2
    body=(adapters/"publisher.rs").read_text()
    if probes:
        stock=source[a:b].replace("fn publish_with_compiler(","fn at_original_publisher(",1)
        anchor="        let action = k::at_publish_next("
        assert body.count(anchor)==1
        body=body.replace(anchor,'''        if std::env::var_os("AT_SKIP_publisher").is_some() {
            return Err("missing publication".into());
        }
'''+anchor).replace("        phase = action;",'''        if std::env::var_os("AT_REPLACE_publisher").is_some() {
            return Err("missing publication".into());
        }
        phase = action;''')
        start="    let parent = at_public_part(1, &catalogue.directory);"
        assert body.count(start)==1
        body=body.replace(start,'''    if std::env::var_os("AT_RETURN_RUST_publish_with_compiler").is_some() {
        return at_original_publisher(simulator, catalogue, handed_to, open_store, jobs, compile);
    }
'''+start)
        body+="\n"+stock
    if "fn at_public_path(" not in source:
        body+="\n"+(adapters/"destinations.rs").read_text()
    if "fn at_catalogue_label_bytes(" not in source:
        body+="\n"+(adapters/"select.rs").read_text().split("fn directory(")[0]
    source=source[:a]+body+source[b:]
    assert source.count('Err("prefix not found".into())')==1
    return source.replace('Err("prefix not found".into())','Err(at_publish_text(43, false, "", "").into())')


def providers(changed,build,original,adapters):
    target=build/"catalogue_store.rs"
    assert target.read_bytes()==(original/target.name).read_bytes() and target not in changed
    changed[target]=store_overlay.body(True)
    target=build/"catalogue_recipe_runner.rs"
    assert target.read_bytes()==(original/target.name).read_bytes() and target not in changed
    sibling=adapters.parents[2]/"catalogue_inputs/oracle/adapter"
    bridge=(sibling/"bridge.rs").read_text()
    # The provider's string writer forwards to the byte writer. Project
    # both complete functions without depending on the following helper.
    def function(name):
        a=bridge.index("pub fn "+name+"(")
        return bridge[a:bridge.index("\n}",a)+2]
    write=function("write")+"\n"+function("bytes")+"\n"
    changed[target]=("mod ci { pub use crate::at_bridge::*;\n"+write+"}\n"+
                     "fn entry_words(entry:&Entry)->&[String]{&entry.args}\n"+
                     (sibling/"runner.rs").read_text())

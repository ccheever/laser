"""Use the text group's platform and cache with the real engine constructor."""
import runpy

def bind(pkg,oracle,capture):
    text=oracle.parents[1]/"text/oracle"
    source=pkg/"src/measure.rs"
    body=source.read_text()
    if "ah_measure_start(" in body:
        # Text is already installed in the combined adapter.
        assert not capture and "ah_measure_continue(" in body
        return
    runpy.run_path(str(text/"setup.py"))["marshal"](pkg,text)
    if capture:
        # Keep stock Rust measurement. Feed exactly the constructed key
        # to the provider's seeded native differential in a separate test.
        hook="let now = self.clock.get().checked_add"
        assert body.count(hook)==1
        body=body.replace(hook,'''#[cfg(test)]
        if std::thread::current().name()==Some("ah_text_native::ah_generated") {
            trace_key(r,&key);
        }
        '''+hook)
        keys=(text/"keys.rs").read_text().split("#[test]")[0]
        body+="\n"+keys.replace("crate::ah_native::","crate::ah_text_native::")
        test=(text/"native.rs").read_text()
        test=test.replace('std::env::var("AH_RESULTS").unwrap()',
                          'std::path::Path::new(env!("AH_ABI")).join("text_metrics.txt")')
        (pkg/"src/ah_text_native.rs").write_text(test)
        with (pkg/"src/lib.rs").open("a") as out:
            out.write("\n#[cfg(test)] mod ah_text_native;\n")
    else:
        default=(text/"adapter/default.rs").read_text()
        platform=(text/"adapter/measure.rs").read_text()
        body=body[:body.index("    fn measure_paragraph(")]+default+body[body.index("\n}\n\n/// Deterministic"):]
        body=body[:body.index("impl AndroidMeasure for FixedMeasure")]+platform+body[body.index("#[cfg(test)]"):]
    source.write_text(body)

def metrics(work):
    rows=(work/"abi/text_metrics.txt").read_text().splitlines()
    assert {line.split()[0] for line in rows}=={"fixed","paragraph"}
    assert all(int(line.split()[1])==1_000_000 for line in rows)
    with (work/"metrics.txt").open("a") as out:
        out.write("\n".join(rows)+"\n")

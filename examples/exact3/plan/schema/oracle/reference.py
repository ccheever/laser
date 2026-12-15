"""Extract only unchanged Rust reference functions into the test program."""
def reference(work, rust):
    source=(rust/'plan/build.rs').read_text()
    def part(start,end):
        return source[source.index(start):source.index(end)]
    (work/'pascal.rs').write_text(part('fn pascal(','fn rust_type('))
    rows=(rust/'plan/build/rows.rs').read_text().split('r#"',1)[1].split('"#,',1)[0]
    digest=(rust/'plan/build/digest.rs').read_text()
    # Add only equality diagnostics to the harness copies of the structs.
    declarations=part('const LENT_TABLES','fn rust_type(').replace(
        '#[derive(Deserialize)]','#[derive(Deserialize, PartialEq, Debug)]')
    (work/'reference.rs').write_text(
        part('use serde','#[path')+declarations+
        part('fn codec_width(','fn read_at(')+part('fn validate(','fn main()')+
        digest[digest.index('fn strip_prose'):digest.index('/// Full schema')]+rows)

def grammar_flags(messages):
    # The build script's serde has derive + result. The test target can
    # have a second serde_json compiled with different serde_core features.
    import json
    from pathlib import Path
    libs={}
    paths=set()
    for line in messages.splitlines():
        if not line.startswith('{'): continue
        item=json.loads(line)
        for path in item.get('filenames',[]):
            if path.endswith(('.rlib','.dylib','.so')):
                paths.add(Path(path).parent)
                libs.setdefault(item['target']['name'],path)
    flags=['-Ldependency='+str(p) for p in sorted(paths)]
    for name in ('serde','serde_json','sha2'):
        flags+=['--extern',name+'='+libs[name]]
    return flags

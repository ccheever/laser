"""Use the exact same map forwarding module for integration and native comparisons."""
from pathlib import Path
import json

def imports():
    def module(path,name):
        return f'#[path = {json.dumps(str(path.resolve()),ensure_ascii=False)}]\nmod {name};\n'
    return (module(Path('../shared/adapter/file_map.rs'),'publication_map')+
            module(Path('oracle/adapter/files.rs'),'publication_files'))

def install(s):
    start=s.index('    let mut files = assets;')
    end=s.index('    if comparing.is_some()',start)
    s=s[:start]+'''    let mut emitted_pages = Vec::new();
    let mut elements = publication_files::Elements::default();
'''+s[end:]
    s=s.replace('    let mut document_files = std::collections::BTreeSet::new();\n','')
    s=s.replace('elements.insert(format!("{url}#{path}"), range);',
        'elements.push(url, &path, &range.file, [range.start,range.end,range.line,range.column]);')
    start=s.index('        if census.embed.is_none() {\n            document_files.insert')
    end=s.index('    census\n        .css_sheet',start)
    s=s[:start]+'''        publication_files::frame(&mut emitted_pages, file, html.as_bytes());
    }
    let (mut files, mut document_files) = publication_files::collect(
        &assets, route_table.as_deref(), &routes, &emitted_pages, snapshot.is_some(), census.embed.is_some());
    drop((assets, emitted_pages, route_table));
'''+s[end:]
    start=s.index('    let mut tab_scripted =')
    end=s.index('    let static_route_reasons =',start)
    s=s[:start]+'''    let (mut files, tab_scripted) = publication_files::seal(
        &files, &document_files, &tabs_by_document, options.fragment.as_deref());
'''+s[end:]
    start=s.index('    if !census.edit_only && census.embed.is_none() {\n        files.entry')
    end=s.index('    if census.agent_manifest',start)
    s=s[:start]+'''    files = publication_files::missing(&files, lang, census.edit_only, census.embed.is_some());
'''+s[end:]
    start=s.index('    if options.development && !census.edit_only {\n        let table = provenance::Provenance')
    end=s.index('    if style_candidate',start)
    s=s[:start]+'''    files = elements.provenance(&files, &hash, options.development, census.edit_only);
'''+s[end:]
    return s+'\nextern crate publication;\n'+imports()

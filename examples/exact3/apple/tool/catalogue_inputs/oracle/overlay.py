from workspace import tree, copy, tool, src, test, work
from pathlib import Path
import re, shutil, json, sys

adapter=Path("oracle/adapter")

def replace(source, body):
    sig=re.match(r'( *)(?:pub\(super\) )?fn (\w+)\(',body)
    indent,name=sig.groups()
    start=re.search(r'^'+indent+r'(?:pub\(super\) )?fn '+name+r'\(',source,re.M).start()
    end=source.index('\n'+indent+'}',start)+2+len(indent)
    return source[:start]+body+source[end:]

def original(path):
    return (tree/path.relative_to(copy)).read_text()

def install():
    shutil.copyfile(adapter/'build.rs',tool/'build.rs')
    shutil.copyfile(adapter/'bridge.rs',tool/'src/at_ci.rs')
    lib=tool/'src/lib.rs'
    lib.write_text(original(lib)+'\nmod at_ci;\n')
    archive=src/'archive_recipes.rs'
    text=original(archive)
    inline=text[text.index('#[cfg(test)]'):text.index('#[cfg(any(unix, test))]',text.index('#[cfg(test)]'))]
    archive.write_text((adapter/'archive.rs').read_text()+'\n'+inline)
    shutil.copyfile(adapter/'runner.rs',src/'catalogue_recipe_runner.rs')
    import discovery
    producer=src/'catalogue.rs'
    import execution
    text=execution.catalogue(discovery.catalogue(original(producer)))
    for body in (adapter/'host.rs').read_text().strip().split('\n\n'):
        text=replace(text,body[body.index('pub(super) fn '):])
    text=replace(text,(adapter/'manifest.rs').read_text().strip())
    producer.write_text(text)
    for module in ('recipe','inputs'):
        p=src/('catalogue_'+module+'.rs')
        text=original(p)
        for body in (adapter/(module+'.rs')).read_text().rstrip().split('\n\n'):
            text=replace(text,body)
        if module=='inputs':
            text=text.replace("declared_sources(&package.name).iter()", "declared_sources(&package.name).into_iter()")
            # catalogue.rs still accepts a sha2::Sha256 in the public frame
            # signature. Only callers inside this group use the K stream.
            text=text.replace('Sha256::','ci::Stream::')
            text=re.sub(r'(?<!fn )\bframe\(', 'ci::frame(',text)
            paths=set()
            for literal in re.findall(r'return at_ci_copy\(s: b"([^"]+)"',Path("inputs.lsrk").read_text()):
                paths.update(literal.split(r'\x00'))
            arms='\n'.join(f'        "{path}"=>"{path}",' for path in sorted(paths))
            text=text.replace('// INTERN_K_LITERALS',arms)
            import watch
            text=watch.load(text)
            a=text.index('    let Some(config) =',text.index('fn config_bypass('))
            b=text.index('        if build\n            .get("rustc")',a)
            text=text[:a]+"""    if let Some(reason)=ci::reason(ci::config(bytes,release as u32)){return Some(reason)}
    // Remaining target linker and Display handling still uses Rust TOML.
    let config=std::str::from_utf8(bytes).unwrap().parse::<toml::Table>().unwrap();
    let build=config.get("build").and_then(toml::Value::as_table);
    if let Some(build)=build {
"""+text[b:]
            a=text.index("fn source_groups<")
            b=text.index("fn scope_sources(",a)
            text=text[:a]+(adapter/'scope.rs').read_text()+'\n'+text[b:]
            a=text.index("        let nodes: BTreeMap<_, _> = metadata")
            b=text.index("        let mut roots =",a)
            text=text[:a]+"        let graph = CatalogueGraph::new(&metadata.resolve.nodes);\n"+text[b:]
            text=text.replace("let mut pending = vec![id];", "let walk=graph.walk(id)?;")
            text=text.replace("while let Some(id) = pending.pop() {", "for (id,found) in walk {")
            a=text.index('                let deps = nodes.get(id)')
            b=text.index('            }\n            roots.extend',a)
            text=text[:a]+'                if !found { return Err("missing archive dependency node".into()); }\n'+text[b:]
            import payload, storage
            text=storage.inputs(payload.inputs(discovery.inputs(text)))
        p.write_text(text)
    for name in ['catalogue_recipe_runner_tests','catalogue_metadata_tests','device_inputs_tests']:
        p=src/(name+'.rs')
        assert p.read_bytes()==(tree/p.relative_to(copy)).read_bytes()

def integrate():
    install()
    results=[]
    for package,name,filters in [
        ('exact-apple-tool','group',['recipe_runner_tests::','metadata_tests::','device_inputs::','both_sdk_catalogues_declare_fifty_archives']),
        *([('exact-apple-tool','sdk',['--ignored','build::catalogue::inputs::metadata_tests::'])] if sys.platform=='darwin' else []),
        ('exact-macos','dependent',[]),
        ('exact-apple-tool','library',[])]:
        row=test(package,name,filters)
        results.append(row)
        (work/'integration.json').write_text(json.dumps(results,indent=2))
        if 'passed' not in row and name=='group': break
    return results

if __name__=='__main__': integrate()

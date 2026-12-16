"""Install on the disposable test copy only. Test sources stay byte-identical."""
import os
from pathlib import Path

oracle = Path(__file__).resolve().parents[1]
src = Path(os.environ['RUST_TREE']) / 'contract/cli/src'


def body(source, name, replacement):
    pos = source.index('fn '+name)
    start = source.index('{', pos)+1
    end = source.index('\n}', start)
    return source[:start]+'\n'+replacement.replace('ORIGINAL', source[start:end])+source[end:]


def install(work, trace):
    dest = work/'tree/contract/cli/src'
    assert dest.resolve() != src.resolve()
    files = {path: (src/path).read_text() for path in
             ['lib.rs', 'module_targets.rs', 'preflight.rs', 'sources/preflight.rs']}
    files['preflight.rs'] += '\npub(crate) mod transport {\n'+(oracle/'adapter/transport.rs').read_text()+'\n}\n'
    if trace:
        files["module_targets.rs"] += "\n#[cfg(test)]\n"+(oracle/"cases.rs").read_text()
        instrument(files)
        files["module_targets.rs"] = target_trace(files["module_targets.rs"])
        files['lib.rs'] += '\npub(crate) mod targets_trace {\n'+(oracle/'capture.rs').read_text()+'\n}\n'
        files['preflight.rs'] = body(files['preflight.rs'], 'check_packages', """
    let input = transport::packages(manifest, target, used, saved, complete);
    let at = issues.diagnostics.len();
    ORIGINAL
    crate::targets_trace::record("packages", &input, &crate::targets_trace::findings(&issues.diagnostics[at..]));
""")
    else:
        adapt(files)
        files["module_targets.rs"] = body(files["module_targets.rs"], "check_target_with", (oracle/"adapter/target.rs").read_text())
    files["sources/preflight.rs"] = components(files["sources/preflight.rs"], trace)
    files['sources/preflight.rs'] = operations(files['sources/preflight.rs'],trace)
    if not trace:
        files["sources/preflight.rs"] = files["sources/preflight.rs"].replace("BTreeSet, HashMap","BTreeSet")
    if trace:
        files["sources/preflight.rs"] += refusal_cases()
    files["preflight.rs"] = projection(files["preflight.rs"], trace)
    files["module_targets.rs"] = ranges(files["module_targets.rs"],trace)
    files['module_targets.rs'] = providers(files['module_targets.rs'],trace)
    for path, data in files.items():
        (dest/path).write_text(data)


def instrument(files):
    source = files['sources/preflight.rs']
    source = body(source, 'has_manifest_refusal', """
    let input = crate::preflight::transport::findings(diagnostics);
    let result = { ORIGINAL
    };
    crate::targets_trace::record("refusal", &input, &[u8::from(result)]);
    result""")
    # Methods end with an indented closing brace.
    source = source.replace('fn primary_component_unit(&self) -> Option<usize> {', '''
    fn primary_component_unit(&self) -> Option<usize> {
        let input = self.units.iter().flat_map(|u| u32::try_from(u.file.components.len()).unwrap().to_le_bytes()).collect::<Vec<_>>();
        let result = self.targets_original_primary();
        let value = result.map(|i| i as u32).unwrap_or(u32::MAX);
        crate::targets_trace::record("primary", &input, &value.to_le_bytes());
        result
    }

    fn targets_original_primary(&self) -> Option<usize> {''')
    files['sources/preflight.rs'] = source
    target = files['module_targets.rs']
    target = body(target, 'portable_relative', """
    let mut input = vec![allow_parents.into()];
    input.extend(path.as_bytes());
    let result = { ORIGINAL
    };
    crate::targets_trace::record("portable", &input, &[u8::from(result)]);
    result""")
    target = body(target, 'implemented(', """
    let result = { ORIGINAL
    };
    crate::targets_trace::record("implements", specifier.as_bytes(), &(result.0.len() as u32).to_le_bytes());
    result""")
    files['module_targets.rs'] = target
    files['module_targets.rs'] = body(target, 'reached_module_slices', """
    let input = crate::preflight::transport::slices(plan);
    let result: Vec<(String, String)> = { ORIGINAL
    };
    let mut output = Vec::new();
    for (a,b) in &result {
        for x in [a,b] {
            output.extend((x.len() as u32).to_le_bytes());
            output.extend(x.as_bytes());
        }
    }
    crate::targets_trace::record("slices", &input, &output);
    result""")


def adapt(files):
    here = oracle/'adapter'
    files['lib.rs'] += '\npub(crate) mod targets_binding {\n'+(here/'bridge.rs').read_text()+'\n}\n'
    pf = body(files['preflight.rs'], 'check_packages', (here/'packages.rs').read_text())
    files['preflight.rs'] = body(pf, 'segment(', '''
    String::from_utf8(crate::targets_binding::write(key.as_bytes(), cli_k::cli_preflight_segment)).unwrap()''')
    source = body(files['sources/preflight.rs'], 'has_manifest_refusal', '''
    cli_k::cli_has_manifest_refusal(&crate::preflight::transport::findings(diagnostics)).unwrap()''')
    start = source.index('        self.units\n', source.index('fn primary_component_unit'))
    end = source.index('\n    }',start)
    files['sources/preflight.rs'] = source[:start]+'''
        let input = self.units.iter().flat_map(|u| u32::try_from(u.file.components.len()).unwrap().to_le_bytes()).collect::<Vec<_>>();
        let i = cli_k::cli_primary_component_unit(&input).unwrap();
        (i != u32::MAX).then_some(i as usize)'''+source[end:]
    target = body(files['module_targets.rs'], 'reached_module_slices', '''
    let input = crate::preflight::transport::slices(plan);
    let bytes = crate::targets_binding::write(&input, cli_k::cli_reached_module_slices);
    let mut fields = crate::targets_binding::Fields(&bytes);
    let mut result = Vec::new();
    while !fields.0.is_empty() {
        result.push((fields.read(), fields.read()));
    }
    result''')
    target = body(target, 'package_admission_path(', '''
    use std::os::unix::ffi::{OsStrExt,OsStringExt};
    std::ffi::OsString::from_vec(crate::targets_binding::write(plan.as_os_str().as_bytes(), cli_k::cli_package_admission_path)).into()''')
    target = body(target, 'portable_relative', '''
    cli_k::cli_targets_portable_relative(path.as_bytes(), allow_parents).unwrap()''')
    files['module_targets.rs'] = body(target, 'implemented(', '''
    let at = cli_k::cli_targets_implemented(specifier.as_bytes()).unwrap() as usize;
    (&specifier[..at], specifier.get(at+1..).unwrap_or_default())''')


def target_trace(source):
    start = source.index('fn check_target_with')
    end = source.index('\n}',start)
    f = source[start:end]
    f = f.replace('let mut seen', '''let mut lookup = Vec::new();
    let mut replies = Vec::new();
    let mut indices = Vec::new();
    let mut seen''')
    f = f.replace('let (id, message) = match declaration(pkg, digest)', '''
        crate::targets_trace::field(&mut lookup,pkg);
        crate::targets_trace::field(&mut lookup,digest);
        let answer=declaration(pkg,digest);
        replies.push(answer.clone().unwrap_or_default());
        let (id, message) = match answer''')
    f = f.replace('errors.push(error);','''indices.push(plan.modules.iter().position(|m|
            plan.str(m.package)==pkg && plan.str(m.request)==format!("schema:{slice}:{digest}")).unwrap());
        errors.push(error);''')
    f = f.replace('errors.is_empty().then_some', '''crate::targets_trace::target_results(plan,target,&lookup,&replies,&indices,&errors);
    errors.is_empty().then_some''')
    return source[:start]+f+source[end:]


def components(source, trace):
    pos = source.index('fn reached(')
    start = source.index('{',pos)+1
    end = source.index('\n    }',start)
    packet = (oracle/'adapter/components.rs').read_text()
    if trace:
        result = source[start:end].replace('        (roots, reached)', '''
        let mut output = Vec::new();
        for list in [&roots,&reached] {
            output.extend((list.len() as u32).to_le_bytes());
            for &(u,c) in list {
                output.extend((u as u32).to_le_bytes());
                output.extend((c as u32).to_le_bytes());
            }
        }
        crate::targets_trace::record("components", &buffer.0, &output);
        (roots, reached)''')
    else:
        result = '''
        let bytes = crate::targets_binding::write(&buffer.0, cli_k::cli_targets_reached);
        let mut words = bytes.chunks_exact(4).map(|w| u32::from_le_bytes(w.try_into().unwrap()) as usize);
        let mut read = || (0..words.next().unwrap()).map(|_| (words.next().unwrap(),words.next().unwrap())).collect();
        (read(), read())'''
    return source[:start]+'\n'+packet+result+source[end:]


def refusal_cases():
    return '''
#[cfg(test)]
#[test]
fn targets_manifest_refusals() {
    for code in ["manifest-", "manifest-target-unknown", "manifest", "source"] {
        let d = PreflightDiagnostic { code:code.into(),file:Default::default(),pointer:String::new(),remedy:String::new(),name:None };
        let _ = has_manifest_refusal(&[d]);
    }
}
'''


def projection(pf, trace):
    start = pf.index('        for entry in declaration["names"]')
    end = pf.index('        Ok(Self::Interface(requirements))',start)
    if trace:
        original = pf[start:end]
        observed = '''
        let before = requirements.operations.len();
''' + original + '''
        let mut output = Vec::new();
        for op in &requirements.operations[before..] {
            crate::targets_trace::field(&mut output,&op.name);
            output.extend((op.alternatives.len() as u32).to_le_bytes());
            for grant in &op.alternatives {
                crate::targets_trace::field(&mut output,grant);
            }
        }
        crate::targets_trace::record("interface",&transport::interface(declaration),&output);
'''
        return pf[:start]+observed+pf[end:]
    pf = pf[:start]+(oracle/'adapter/interface.rs').read_text()+pf[end:]
    start = pf.index('    pub fn to_json(')
    end = pf.index('\n}',start)
    return pf[:start]+(oracle/'adapter/diagnostic.rs').read_text()+pf[end:]


def ranges(source,trace):
    pos=source.index('fn satisfies(')
    if trace:
        function = '''
fn satisfies(version: &str, range: &str) -> Result<bool, semver::Error> {
    let answer = targets_rust_satisfies(version,range);
    let mut packet=Vec::new();
    crate::targets_trace::field(&mut packet,version);
    crate::targets_trace::field(&mut packet,range);
    let code = match answer { Ok(matched)=>u8::from(matched), Err(_)=>2 };
    crate::targets_trace::record("range",&packet,&[code]);
    answer
}
'''
    else:
        function = '''
fn satisfies(version: &str, range: &str) -> Result<bool, semver::Error> {
    match cli_k::cli_targets_satisfies(version.as_bytes(),range.as_bytes()).unwrap() {
        0 => Ok(false),
        1 => Ok(true),
        2 => targets_rust_satisfies(version,range),
        _ => unreachable!(),
    }
}
'''
    return source[:pos]+function+source[pos:].replace('fn satisfies(', 'fn targets_rust_satisfies(',1)


def providers(source, trace):
    here = oracle/'adapter'
    source += '\n'+(here/'provider_wire.rs').read_text()
    start = source.index('    let covers = |json: &Value| {')
    end = source.index('\n    };', start)
    if trace:
        original = source[source.index('\n',start):end]
        source = source[:start]+'''    let covers = |json: &Value| {
        let result = '''+original.strip()+''';
        crate::targets_trace::record("covers", &covers_packet(name,json), &[u8::from(result)]);
        result'''+source[end:]
        start = source.index('    if let Some(named)',source.index('fn select_installed_provider('))
        end = source.index('\n}',start)
        original = source[start:end].replace('resolve::member_declares(app, package)','consult(1,package).0')
        original = original.replace('installed(named)','consult(2,named).1').replace('installed(dependency)','consult(2,dependency).1')
        return source[:start]+(here/'provider_probe.rs').read_text().replace('ORIGINAL',original)+source[end:]
    source = source[:start]+'''    let covers = |json: &Value| {
        cli_k::cli_targets_covers(&covers_packet(name,json)).unwrap()'''+source[end:]
    return body(source,'select_installed_provider(', (here/'provider.rs').read_text())


def operations(source, trace):
    pos = source.index("fn packages<'a>")
    start = source.index('{',pos)+1
    end = source.index('\n    }',start)
    packet = (oracle/'adapter/operations_wire.rs').read_text()
    if trace:
        result = '''
        let uses: Vec<(usize,PackageUse<'a>)> = '''+source[start:end].strip()+''';
        let mut output = Vec::new();
        for (index, package) in &uses {
            output.extend((*index as u32).to_le_bytes());
            crate::targets_trace::field(&mut output,package.name);
            output.extend((package.operations.len() as u32).to_le_bytes());
            for op in &package.operations {
                crate::targets_trace::field(&mut output,op);
            }
        }
        crate::targets_trace::record("operations", &buffer.0, &output);
        uses'''
    else:
        result = (oracle/'adapter/operations.rs').read_text()
    return source[:start]+'\n'+packet+result+source[end:]

"""Preserve external compiler and filesystem calls in the scratch checkout."""
from pathlib import Path

def install(s):
    root=Path(__file__).parent/'adapter'
    a=s.index('#[derive(Default)]\npub struct DevSession')
    b=s.index('fn build_cached(',a)
    s=s[:a]+(root/'cache.rs').read_text()+'\n'+s[b:]
    s=s.replace('assets: &mut std::sync::Arc<crate::assets::Cache>,',
                'assets: &mut Option<std::sync::Arc<crate::assets::Cache>>,')
    s=s.replace('Some(std::mem::take(assets))','Some(assets.take().unwrap_or_default())')
    a=s.index('    if result.exit_code == 0 {')
    b=s.index('    result\n',a)
    s=s[:a]+'    *assets = census.asset_cache;\n'+s[b:]
    a=s.index('                    for warning in &prepared.warnings {')
    b=s.index('                    if !prepared.control_needs.is_empty()',a)
    s=s[:a]+'                    let mut control_notes=String::new();\n'+s[b:]
    s=s.replace('outcome.text += &control::admission::notes(', 'control_notes = control::admission::notes(')
    a=s.index('                    if !prepared.layout_warnings.is_empty()')
    b=s.index('                        outcome.result["layout_warnings"]',a)
    return s[:a]+'''                    outcome.text=publication_notes(&outcome.text,
                        prepared.warnings.iter().map(|w|(w.id.as_str(), w.message.as_str())),
                        &control_notes, prepared.layout_warnings.iter().map(String::as_str));
                    outcome.findings=prepared.warnings;
                    if !prepared.layout_warnings.is_empty() {
'''+s[b:]+'\n'+(root/'notes.rs').read_text()

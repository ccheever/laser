"""Test-only checks on the Cargo overlay, independent of vector replay."""
import os
from pathlib import Path
import re
import subprocess

EXTRA = {'ce_fault','ce_editor_flags','ce_sort_removals','ce_markdown_text'}
# Each name has a calling original test in the respective product.
# Check all those observations again even when the tests return stock answers.
WORKER = set("""ce_button_policy ce_control_type_of ce_editor_flags ce_extent
    ce_fields_bind_step ce_fields_binding ce_fields_keyed_patch ce_fields_keyed_present
    ce_fields_record_equal ce_fields_side_visit ce_fields_site_facts ce_header_flags
    ce_is_split_placeholder ce_markdown ce_navigates ce_repeated_site ce_sort_removals
    ce_keyed_holds ce_remove_rows ce_merge_sides""".split())
STOCK = WORKER | {'ce_fields_index_get','ce_fields_index_edit','ce_keyed_put','ce_fields_keyed_find','ce_fields_video_flags','base_sha256','ce_image_edges','ce_image_is_lazy','ce_fields_slot'}
NATIVE = set("""ce_uses_pointer ce_separator_role ce_keyboard_hints ce_fields_motion_document
    ce_range_bounds_from_props ce_press_feedback_row ce_uses_reorder ce_fields_shadow_list
    ce_transform_row ce_form_control_row ce_keyframe_anim_row ce_publish_refresh ce_material_row""".split())
STOCK_PROBE = {'ce_fields_dialog_target','ce_pointer_target','ce_journal_lines','ce_place',
               'ce_retained_strings','ce_scroll_edge_row','ce_merge_sides','ce_keyed_holds'}


def require(observed, needed):
    if missing:=needed-observed:
        raise RuntimeError('tests skipped K: '+str(sorted(missing)))


def gate(output, needed):
    observed=symbols(output)
    require(observed,needed)
    # Remove each individual return trace with all equality results intact.
    rejected=[]
    for name in sorted(needed):
        try:
            require(observed-{name},needed)
        except RuntimeError:
            rejected.append(name)
        else:
            raise RuntimeError('accepted missing trace for '+name)
    return dict(returned=sorted(observed),missing_trace_rejected=rejected)


def test_module(source):
    helpers=(source/'publication_helpers.rs').read_text()
    carried=(source/'carried.rs').read_text()
    def original(code,name):
        start=code.index('fn '+name+'(')
        return 'pub(super) '+code[start:code.index('\n}',start)+2]+'\n'
    return ('\n#[cfg(test)]\nmod fields_probes {\nmod stock {\n'
            'use super::super::{StringProperty,TextNode,Order};\n'
            +original(helpers,'fault')+original(helpers,'editor_flags')
            +original(helpers,'sort_removals')+original(carried,'markdown_text')
            +'}\n'+Path('oracle/probes.rs').read_text()+'\n}\n')


def traced_bindings(src):
    # Only after the return status has been checked can a call count.
    # Cargo captures these diagnostics in the calling test's own output.
    def instrument(m):
        name=m[1]
        damage = {
            'ce_fault': 'if out_ret > 0 { dst[0] ^= 1; }',
            'ce_markdown_text': 'if out_ret > 0 { dst[0] ^= 1; }',
            'ce_editor_flags': 'out_ret ^= 1;',
            'ce_sort_removals': 'if keys.len() >= 2 { keys.swap(0, 1); }',
        }
        inject = ''
        if name in damage:
            inject = f"""
    if std::env::var("FIELDS_DAMAGE").as_deref() == Ok("{name}") {{
        {damage[name]}
        eprintln!("FIELDS_DAMAGED {name}");
    }}"""
        return m[0].replace('    let mut out_ret =', '''
    if crate::fields_skip() { return Ok(Default::default()); }
    let mut out_ret =''')+'''
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| eprintln!("FIELDS_FFI '''+name+'''"));'''+inject
    src,n=re.subn(r'(?ms)^pub fn (ce_\w+|base_sha256)\([^\n]*\{[^}]*?let st = unsafe \{ laser_\1\(.*?\n    LaserError::from_status\(st\)\?;',instrument,src)
    assert n==len(re.findall(r'(?m)^pub fn (ce_\w+|base_sha256)\(',src))
    return src+'''
fn fields_skip() -> bool {
    static SKIP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *SKIP.get_or_init(|| std::env::var_os("FIELDS_SKIP").is_some())
}
'''


def symbols(output):
    return set(re.findall(r'FIELDS_FFI (\w+)',output))


def check(output,root,native=False):
    exe=re.search(r'Running unittests src/lib\.rs \((.+)\)',output)
    if not exe:
        raise RuntimeError('no Cargo library executable')
    needed=STOCK|EXTRA|{'ce_remove_table_key'}|(NATIVE|STOCK_PROBE if native else {'ce_carried'})
    record=gate(output,needed)
    # Reuse the exact binary. One run bypasses every FFI entry, another
    # supplies the original Rust answers to the four added comparisons.
    def seed(name,*filters):
        cmd=[exe[1],'--show-output',*filters]
        trial=subprocess.run(cmd,cwd=root,env={**os.environ,name:'1'},stdout=subprocess.PIPE,
                             stderr=subprocess.STDOUT,text=True)
        if symbols(trial.stdout):
            raise RuntimeError('seed did not skip K')
        return trial
    filters=['fields_adapter_probe','video_controls_do_not_change','sha256_matches_standard_vector']
    if native: filters+=['material_tests::']
    skip=seed('FIELDS_SKIP',*filters)
    failed=re.findall(r'(?m)^test (\S+) \.\.\. FAILED$',skip.stdout)
    if not skip.returncode or not all(any(f in case for case in failed) for f in filters):
        raise RuntimeError('bypassed bindings went unnoticed: '+skip.stdout[-1500:])
    stock=seed('FIELDS_STOCK','fields_adapter_probe')
    if stock.returncode or 'fields_adapter_probe ... ok' not in stock.stdout:
        raise RuntimeError('Rust fallback control failed: '+stock.stdout[-1200:])
    # An equality-only check would accept this run. Apply the same
    # trace requirement to both the real and the substituted answers.
    if EXTRA.issubset(symbols(stock.stdout)):
        raise RuntimeError('Rust fallback passed the call gate')
    # A trace alone accepts an adapter which discards a successful
    # call. Perturb one output at a time *after* returning from K. Each
    # assertion must depend on its own result. Then repeat with the
    # deliberately discarding adapter, which still emits all four traces.
    rejected=[]
    for name in sorted(EXTRA):
        def damage(discard):
            env={**os.environ, 'FIELDS_DAMAGE':name}
            if discard: env['FIELDS_DISCARD']='1'
            trial=subprocess.run([exe[1],'--show-output','fields_adapter_probe'],
                cwd=root,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
            if name not in symbols(trial.stdout) or 'FIELDS_DAMAGED '+name not in trial.stdout:
                raise RuntimeError('missing output perturbation '+name+trial.stdout[-500:])
            return trial
        changed=damage(False)
        if not changed.returncode or 'result '+name not in changed.stdout:
            raise RuntimeError('adapter discarded '+name+changed.stdout[-600:])
        fallback=damage(True)
        require(symbols(fallback.stdout),EXTRA)
        if fallback.returncode or 'fields_adapter_probe ... ok' not in fallback.stdout:
            raise RuntimeError('discard control failed '+name)
        rejected.append(name)
    return dict(**record,discard_rejected=rejected,early_return_failures=failed,
                rust_fallback_missing=sorted(EXTRA-symbols(stock.stdout)))


def bodies(code):
    # Rust source at the pin uses one closing brace at the declaration's
    # indentation. Ignore local visit methods and unit tests.
    bodies={}
    code=code.split('mod material_tests {')[0].split('mod fields_probes {')[0]
    for m in re.finditer(r'(?m)^([ ]{0,4})(?:pub(?:\(\w+\))? )?fn (\w+)',code):
        name=m[2]
        if name in ('side','sha256_matches_standard_vector','video_columns'): continue
        if name in bodies: name+='_release'
        stop=code.index('\n'+m[1]+'}',m.end())
        bodies[name]=code[code.index('{',m.end())+1:stop].strip()
    return bodies


def delegated(body):
    if re.match(r'return\b',body): return False
    return bool(re.search(r'fields_bindings::\w+|\b(?:ce_site_\w+|fields_carried|fields_apply|fields_sort)\(',body))


def coverage(root,source):
    # A complementary installation check for methods with no caller in
    # this Cargo configuration. Never count these as executed K calls.
    checked={}
    for file in ('carried.rs','publication_helpers.rs','sites.rs'):
        stock=bodies((source/file).read_text())
        here=bodies((root/'engine/core-engine/src'/file).read_text())
        if file=='sites.rs':
            # Three private reader helpers were folded into ce_site_read.
            for key in ['take','public_path','read_entry']: del stock[key]
        for key in stock:
            if key not in here:
                raise ValueError(f'missing adapter {file} {key}')
        for name,body in here.items():
            if not delegated(body):
                raise ValueError(f'missing K delegation in {file} {name}')
            if delegated('return Default::default();\n'+body) or delegated(stock.get(name,'')):
                raise ValueError(f'accepted bypass of {file} {name}')
        checked[file]=sorted(here)
    return checked

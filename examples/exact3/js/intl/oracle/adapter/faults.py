"""Inject one selectable early return per public entry in a disposable copy."""
import os
import re
import shutil
import subprocess

def skips(work, integrated, example, reference, log):
    path = work/'faults'
    if path.exists():
        shutil.rmtree(path)
    shutil.copytree(integrated, path)
    faults = []
    returns = {
        'BlobBuilder.default':'Self(Err("skipped".into()))',
        'new':'Self(Err("skipped".into()))',
        'register_marker':'()', 'insert_entry':'()', 'finish':'Ok(Vec::new())',
        'from_bytes':'Err("skipped".into())',
        'load_data':'Err(DataErrorKind::MarkerNotFound.with_req(marker, req))',
        'marker_count':'0', 'unique_payload_count':'0', 'marker_byte_breakdown':'vec![]',
        'provider':'Box::leak(Box::new(crate::PostcardBlobProvider {bytes: vec![], index: vec![0,0]}))',
        'NumberOptions.default':'Self {style: NumberStyle::Percent, notation: NumberNotation::Standard, use_grouping:false, min_fraction_digits:None, max_fraction_digits:None}',
        'NumberNotation.default':'Self::CompactLong',
        'DateTimeOptions.default':'Self {date_style:None, time_style:None, time_zone:None}',
        'eq':'false', 'formatter_builds':'0', 'cache_len':'(0,0,0,0,0)',
        'from_postcard':'Err("skipped".into())',
        'select_plural':'Ok("other")',
    }

    def inject(m):
        key = m[1]
        if key == 'default':
            key = re.findall(r'impl Default for (\w+)', m.string[:m.start()])[-1]+'.default'
        if key in faults:
            raise RuntimeError(key)
        faults.append(key)
        if key.startswith("validate_"):
            answer = 'Ok(())'
        elif key.startswith(('format_', 'to_locale_')):
            answer = 'Ok(String::new())'
        else:
            answer = returns[key]
        return m[0] + f'\nif std::env::var("INTL_SKIP").as_deref()==Ok("{key}") {{ return {answer}; }}'

    for module in ('blob','catalogue'):
        src = path/'intl/src'/(module+'.rs')
        # Exclude test functions and private helpers.
        src.write_text(re.sub(r'(?m)^    (?:pub fn |fn (?=(?:load_data|default|eq)\())(\w+)\([^{}]*\{',
                              inject, src.read_text()))
    if set(returns)-set(faults):
        raise RuntimeError('missing adapter entries')
    probe = example(path,'probe')
    env = dict(os.environ, INTL_ASSET=str(work/'data/pruned.bin'))
    rejected = []
    for key in [''] + faults:
        log.append(f'INTL_ASSET=$WORK/data/pruned.bin INTL_SKIP={key} $WORK/faults-probe')
        p = subprocess.run([probe], env=dict(env, INTL_SKIP=key), text=True, capture_output=True)
        if key == '':
            if p.returncode or p.stdout != reference:
                raise RuntimeError('instrumented control failed '+p.stderr)
        elif p.returncode or p.stdout != reference:
            rejected.append(key)
        else:
            raise RuntimeError(f'skipped adapter entry survived: {key}')
    print(len(rejected),'adapter bypasses rejected',flush=True)
    return rejected

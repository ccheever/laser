"""Record actual sanitizer calls while running the original tests in a scratch copy."""
from pathlib import Path
import re
import shutil
import os
import subprocess
import sys

r = Path(os.environ['RUST_TREE'])
w = Path(os.environ['CARGO_TARGET_DIR']).resolve()/'web-sanitize'
tree = w/'integration'
paths = ['web/src/sanitize_tests.rs','web/tests/llp1184_regressions.rs','web/tests/llp1184_web_p1.rs']


def cases():
    return [[('sanitize::tests::' if i==0 else '')+name for name in
             re.findall(r'#\[test\]\s+fn (\w+)\(', (r/p).read_text())] for i,p in enumerate(paths)]


def copy():
    if tree.exists():
        shutil.rmtree(tree)
    shutil.copytree(r,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))


def observe(src):
    args = {
        'escape_inline_script':'0, raw','escape_inline_style':'0, raw',
        'image_runtime_js':'0','media_runtime_js':'0',
        'wrap_fragment_href':'0, source',
        'admit_dynamic_svg_tag':'depth as u64, tag',
        'namespace_svg_def_id':'sub_arena_id as u64, raw_id',
        'svg_local_ref':'sub_arena_id as u64, raw_id',
        'admit_dynamic_svg_attr':'0, attr, value',
        'admit_dynamic_css_value':'0, value',
        'admit_mathml_tag_and_attr':'attr.is_some() as u64, tag, attr.unwrap_or_default().0, attr.unwrap_or_default().1',
    }
    for name in ['href_runtime_js','route_href_runtime_js','fragment_href_runtime_js']:
        args[name]='0, "", "", "", declared_custom_schemes'
    args.update(admit_url_scheme='sink as u64, raw, "", "", custom',
                allowed_schemes='sink as u64, "", "", "", custom',
                allowed_schemes_pattern='sink as u64, "", "", "", custom',
                runtime_safe_href_js='0, "", "", "", custom')
    for name,values in args.items():
        i = src.index('{',src.index('fn '+name+'('))+1
        values += ', ""'*max(0,3-values.count(',')) + (', &[]' if values.count(',')<4 else '')
        src = src[:i]+f'\n    observe("{name}", {values});'+src[i:]
    return src+'\n'+Path('oracle/trace.rs').read_text()


def capture():
    copy()
    mod = tree/'web/src/sanitize.rs'
    src = re.sub(r'pub use contract_types::url::\{[^}]+\};','''pub use contract_types::url::{UrlSink, UrlRefusal, RASTER_DATA_IMAGE_PATTERN};
pub fn admit_url_scheme(raw: &str, sink: UrlSink, custom: &[&str]) -> Result<(), UrlRefusal> {
    contract_types::url::admit_url_scheme(raw,sink,custom)
}
pub fn allowed_schemes(sink: UrlSink, custom: &[&str]) -> Vec<String> {
    contract_types::url::allowed_schemes(sink,custom)
}
pub fn allowed_schemes_pattern(sink: UrlSink, custom: &[&str]) -> String {
    contract_types::url::allowed_schemes_pattern(sink,custom)
}
pub fn runtime_safe_href_js(custom: &[&str]) -> String {
    contract_types::url::runtime_safe_href_js(custom)
}''',mod.read_text())
    mod.write_text(observe(src))
    cmd = ['cargo','test','--offline','--locked','--no-fail-fast','--manifest-path',str(tree/'Cargo.toml'),
           '-p','exact-static-web','--lib','--test','llp1184_regressions','--test','llp1184_web_p1',
           '--','--exact',*sum(cases(),[])]
    if sys.platform.startswith('linux'):
        cmd = [sys.executable,'-B','../oracle/offline.py']+cmd
    trace = w/'stock.tsv'
    trace.write_text('')
    with (w/'stock.log').open('w') as stream:
        status = subprocess.run(cmd,stdout=stream,stderr=subprocess.STDOUT,
            env=dict(os.environ,SANITIZE_TRACE=str(trace),TMPDIR=str(w),CARGO_PROFILE_TEST_DEBUG='0',RUST_TEST_THREADS='2'))
    rows = sorted(set(line.split('\t',1)[1] for line in trace.read_text().splitlines()))
    print('unique inputs',len(rows))
    if rows:
        Path('oracle/inputs.tsv').write_text(''.join(row+'\n' for row in rows))
    return status.returncode


if __name__ == '__main__':
    sys.exit(capture())

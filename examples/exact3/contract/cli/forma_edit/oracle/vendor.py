"""Stage the syntax state API without bringing in the whole syntax parser."""
from pathlib import Path

def stage_syntax(directory):
    stage_shared(directory)
    stage_lower(directory)
    root=Path('vendor/syntax')
    def get(path):return (root/path).read_text()
    def helper(file,name):
        s=get('lex/'+file+'.lsrk')
        start=s.index('fn '+name+'(')
        return s[start:s.index('\n\n',start)]
    none=next(line for line in get('shared.lsrk').splitlines() if line.startswith('const CS_NONE:'))
    parts=['from "text.lsrk" import base_validate',none,
           helper('text','cs_invalid_utf8'),helper('grammar_table','cs_matches'),
           helper('grammar_table','cs_table_index'),helper('lib','cs_bytes'),get('tree/state.lsrk')]
    (directory/'fe_syntax.lsrk').write_text('\n\n'.join(parts))

def verify_base():
    """Check upstream when present and the published digest in detached exports."""
    import hashlib,json
    here=Path(__file__).resolve().parent
    root=here.parent
    expected=json.loads((here/'base.json').read_text())
    directory=root/'../../../base/snapshot'
    snapshot=max(directory.iterdir()) if directory.is_dir() else None
    if snapshot is not None:assert snapshot.name==expected['snapshot'],snapshot
    check={}
    for file in sorted((root/'vendor').glob('**/base/*.lsrk')):
        data=file.read_bytes()
        if snapshot is not None:assert data==(snapshot/file.name).read_bytes(),file
        check[str(file.relative_to(root))]=hashlib.sha256(data).hexdigest()
    assert check==expected['sha256'],check
    return expected['snapshot']

def stage_shared(directory):
    # Import the lead's exact modules. No private copies or renamed records.
    root=Path(__file__).resolve().parents[2]
    for key in (Path(__file__).parent/'shared.txt').read_text().split():
        path=root/key
        assert path.is_file(),path
        dest=directory/path.name
        if dest.is_symlink() or dest.exists():dest.unlink()
        __import__("os").link(path,dest)

def stage_lower(directory):
    """Link only the immutable name index and fold selector from lower."""
    import re
    root=Path('vendor/lower')
    parts=['from "cursor.lsrk" import base_append',
           'from "text.lsrk" import base_validate, base_compare, base_find']
    for file,names in [
        ('foundation/bytes','CL_NONE cl_text cl_same cl_put'),
        ('params/params','CL_PARAMS_PREFIX cl_params_file_hash cl_params_after'),
        ('params/text','ClParamsPair cl_params_pair'),
        ('types','ClRange'),
        ('params/resolve','cl_params_binding cl_params_is_identity cl_params_bindings cl_params_identity_end cl_params_next_owner cl_params_ambiguous cl_params_resolve'),
        ('params/index','cl_params_bucket cl_params_insert cl_params_resolver_new cl_params_resolver_resolve'),
        ('params/shown','cl_params_shown_new cl_params_shown_text cl_params_folds')]:
        text=(root/(file+'.lsrk')).read_text()
        for name in names.split():
            m=re.search(r'(?m)^(?:pub )?(?:fn|record|const) '+name+r'\b.*(?:\n[ \t]+[^\n]*)*',text)
            assert m,name
            parts.append(m[0])
    (directory/'fe_lower.lsrk').write_text('\n\n'.join(parts)+'\n')

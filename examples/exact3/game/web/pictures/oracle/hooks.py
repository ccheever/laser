# The candidate catalogue harvest only writes its vectors; a poisoned site
# counts as refused when the suite fails or the vectors differ.
def hook_suite():
    vectors=Path(env['VECTORS'])
    if vectors.exists(): vectors.unlink()
    failed=_try('-p',(oracle/'dependent').read_text().strip())
    if not vectors.exists() or vectors.read_bytes()!=(oracle/'vectors.lsrk').read_bytes():
        failed.append('port_oracle::harvest catalogue differs from oracle/vectors.lsrk')
    return failed

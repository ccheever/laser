"""Challenge each native boundary after K returns, including mutable output."""
# Probe the returned data, never the status of the call. A call counter
# would miss e.g. an adapter calling K and then using String::replace.
FAULTS = {
    'cp_variant':'if !dst.is_empty() && dst[0] < 128 { dst[0] = b\'!\'; }',
    'cp_fixture':'if out_ret>0 { dst[0]=b\'!\'; }',
    'cp_job':'out_ret=0;',
    'cp_bindings':'written.fill(1); out_ret=false;',
    'cp_find':'out_ret=u32::MAX;',
    'cp_input':'if out_ret>0 {dst[0]=b\'!\';}',
    'cp_metric':'out_ret=0.;',
    'cp_resume':'out_ret=14;',
    'cp_step':'out_ret=14;',
    'cp_viewport':'out_ret=0;',
    'cp_product':'out_ret^=1;',
    'wf_query':'out_ret=0;',
    'wf_export':'out_ret^=1;',
    'cl_export':'out_ret^=1;',
    'hd_query':'if !dst.is_empty() && dst[0] < 128 { dst[0]=b\'!\'; }',
    'jp_check':'out_ret=0;',
    'jp_global':'if out_ret>0 {dst[0]=b\'!\';}',
    'ir_scrolled':'request[1]^=1;',
    'ir_return':'out_ret=!out_ret;',
    'ah_request':'out_ret=0;',
    'ah_step':'out_ret=0;',
    'ah_watch':'out_ret=!out_ret;',
    'ah_message':'if out_ret>0 {dst[0]=b\'!\';}',
    'ah_missing':'out_ret^=1;',
    'ah_digest':'dst[0]=b\'!\';',
    'ah_line':'if out_ret>0 {dst[0]=b\'!\';}',
}
def instrument():
    # Derive entries from the calls in this crate. If a new entry has no
    # challenge, fail before allowing the record to be published.
    files=list((root/'oracle/adapter').glob('*.rs'))+[root/'oracle/main.rs']
    if (root/'oracle/names.rs').exists():files.append(root/'oracle/names.rs')
    entries=sorted(set(re.findall(r'\bffi::(\w+)\s*\(', '\n'.join(f.read_text() for f in files))))
    assert entries
    text=P(env['BINDINGS']).read_text()
    for entry in entries:
        a=text.index('pub fn '+entry+'(')
        i=text.index('    Ok(out_ret)',a)
        code=FAULTS[entry]
        text=text[:i]+f'''
    static CHALLENGE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *CHALLENGE.get_or_init(|| std::env::var("R9").as_deref()==Ok("{entry}")) {{
        {code}
    }}
'''+text[i:]
    (work/'instrumented.rs').write_text(text)
    env['BINDINGS']=str(work/'instrumented.rs')
    ev['controls']={'entries':entries,'refused':[]}

def challenge(entry,command,reference=None,folder=None,observe=None,extra=None):
    # Observing the pristine Rust result in response to a challenge is a
    # failure. Replacing the entire answer after the K call must also fail.
    envs=dict(env,R9=entry,**(extra or {}))
    result=subprocess.run(command,cwd=folder or work,env=envs,capture_output=True,timeout=300)
    def depends_on_k(response):
        if response==reference: raise AssertionError(entry+' Rust substitution accepted')
    actual=observe(result) if observe else result.returncode
    if reference is None:reference=0
    depends_on_k(actual)
    if command in (['./compare','compare'],['./names']):
        restored=subprocess.run(command,cwd=work,env=dict(envs,R9_RUST='1'),capture_output=True,timeout=300)
        assert restored.returncode==0,(entry,restored.stderr[-800:])
        if observe:assert observe(restored)==reference
        ev['controls'].setdefault('rust_substitutions',[]).append(entry)
    print('challenged',entry,flush=True)
    ev['controls']['refused'].append(entry)

def ordinary_controls():
    for entry in ev['controls']['entries']:
        if entry=='jp_global':
            challenge(entry,['./names'],(work/'names.rs').read_bytes(),observe=lambda p:p.stdout)
        elif entry in ('cp_metric','cp_variant','cl_export','wf_export','wf_query','hd_query','jp_check',
                       'ir_scrolled','ir_return','ah_digest','ah_request','ah_line','ah_missing'):
            challenge(entry,['./compare','compare'])

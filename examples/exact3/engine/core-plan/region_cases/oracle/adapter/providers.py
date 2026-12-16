"""Build the same owner graphs as the lead plus the evaluator's native facade."""
import ast
import os
from pathlib import Path
import re
import shutil

PLAN = Path(__file__).resolve().parents[3]
EVAL = PLAN/'region_cases/vendor/eval'
PROVIDER = PLAN/'vendor/engine/core-eval'


def evaluator_sources():
    parts = []
    for path in (EVAL/'modules').read_text().split():
        if path.endswith('_test.lsrk'):
            continue
        if path.startswith('vendor/base/'):
            text = (PLAN/path).read_text().replace('@export_abi\n','')
        elif path.startswith('vendor/route/'):
            text = (EVAL/path[7:]).read_text()
        else:
            text = (PROVIDER/path).read_text()
        if path=='calls.lsrk':
            # In core-regions a route loan is itself observable. Ask inside
            # the reached call, after its stack and arity checks. One byte
            # past the type table records an absent response.
            start = '\t// A fifth field in the scope descriptor'
            assert text.count(start)==1
            text = text.replace(start, """\tif f.op==33 and ((id>=8 and id<=19) or id==61):
\t\tif plan.len==24+4*plan.read_u32_le(12): return CE_BAD-8
""" + start)
        parts.append(text)
    from paging import pages
    parts.append(pages((PROVIDER/'wire.lsrk').read_text()))
    base = (PLAN/'vendor/base/text.lsrk').read_text().replace('@export_abi\n','')
    redirect = [re.sub(r'^\t+',lambda m:'  '*len(m[0]),base,flags=re.M)]
    route = EVAL/'core-route'
    for stem in (route/'order').read_text().split():
        redirect.extend(line for line in (route/(stem+'.lsrk')).read_text().splitlines()
                        if not line.startswith(('from ', '@export_abi')))
    redirect.append((PROVIDER/'redirect.lsrk').read_text())
    return {'ce': '\n'.join(parts), 'redirect': '\n'.join(redirect)}


def libraries(work, run, laser):
    # Provider modules resolve inputs relative to their own crate directory.
    os.chdir(PLAN)
    from session.oracle.source import implementation, timer_owner, live_owner
    from schema import imported_owner
    from oracle.trace import join
    import regions
    for name, text in evaluator_sources().items():
        (work/(name+'.lsrk')).write_text(text)
        run(1,laser,'build',name+'.lsrk','--release','--lean','--symbol-prefix','cp_'+name+'_','--emit-abi','out',
            '--static-lib','out/lib'+name+'.a')
    shutil.copy('types.lsrk',work)
    for name,owner,prefix,abi,lib,text in [
        ('idx','CpSizeIndex','cpi_','abi','cpindex',imported_owner(join())+Path('index/owner.lsrk').read_text()),
        ('timer','CpTimerStore','cpt_','timer_abi','timer',timer_owner()),
        ('live','CpLiveStore','cpl_','live_abi','live',live_owner()),
        ('session','CpSession','cps_','session_abi','session',
         imported_owner(implementation())+Path('session/owner.lsrk').read_text()),
    ]:
        (work/(name+'.lsrk')).write_text(text)
        run(1,laser,'build',name+'.lsrk','--release','--lean','--owner',owner,
            '--symbol-prefix',prefix,'--emit-abi',abi,'--static-lib',abi+'/lib'+lib+'.a')
    from .trace_calls import instrument
    def regions_run(rung,*args):
        if args[0]=='rustc':
            instrument(work/'regions_abi/regions.rs')
        return run(rung,*args)
    regions.build(work,regions_run,laser)


def facade(dest):
    """Reproduce the provider's prepare.py directly in the copied Cargo workspace."""
    route = dest/'engine/core-route/src/lib.rs'
    text = route.read_text()
    start = text.index('struct StoredRedirect')
    end = text.index('    rooted: bool,',start)+len('    rooted: bool,')
    fields = re.sub(r'^    (\w+:)',r'    pub \1',text[start:end],flags=re.M)
    route.write_text(text[:start]+fields.replace('struct Stored','pub struct Stored')+text[end:])
    src = dest/'engine/core-eval/src/lib.rs'
    home = EVAL/'oracle/adapter'
    shutil.copy(home/'build.rs',src.parents[1]/'build.rs')
    decl = src.read_text().replace('Opcode, Operand, Plan','Opcode, Plan').splitlines(True)
    harvest = (EVAL/'oracle/harvest.rs').read_text()
    with src.open('w') as out:
        out.write('extern crate alloc;\n')
        for a,z in [(33,33),(42,159),(340,446),(458,470)]:
            out.writelines(decl[a-1:z])
        out.write(harvest[harvest.index('fn word'):harvest.index('fn vecrow')].replace(
            'u32::try_from(n).expect("wire length")','narrow(n)'))
        out.write(harvest[harvest.index('fn enc('):harvest.index('mod strings_observer')])
        out.write((EVAL/'oracle/route.rs').read_text().replace(
            'seq(&[Value::list(rows), text(r.identity_queries()), n(0)])',
            'scope_table(r, Value::list(rows), text(r.identity_queries()))'))
        for name in ['redirect','handles','bridge']:
            part = (home/(name+'.rs')).read_text()
            if name=='bridge':
                # The standalone evaluator defines a local mirror. Core-plan passes
                # the same error directly to the original core's ActionError.
                start = part.index('#[derive(Clone, Copy)]\npub enum ValueError')
                part = part[:start]+'pub use exact_core::vm::action::ValueError;\n'+part[part.index('pub fn check_value(',start):]
                part = page_adapter(answer_control(demand_routes(part), ''.join(decl)))
            out.write(bounded(part))
        for name in ['strings','lists','expressions']:
            out.write('pub mod '+name+' {\n'+bounded((home/(name+'.rs')).read_text())+'\n}\n')
        entries = []
        wire = (PROVIDER/'wire.lsrk').read_text().splitlines()
        for module,table in [('op','CE_HANDLERS'),('calls','CE_CALLS')]:
            line, = [l for l in wire if l.startswith('const '+table+':')]
            names = ast.literal_eval(line.split('=')[1]).decode().split('\0')
            out.write('pub mod '+module+' {use super::*;\n')
            if module=='calls':
                out.write('pub fn supports(id:exact_plan::Stdlib)->bool{k::ce_roster(id as u32).unwrap()!=BAD}\n')
                out.write('pub fn handler(id:exact_plan::Stdlib)->Option<Handler>{symbol(k::ce_handler(id as u32,true).unwrap())}\n')
            for index,name in enumerate(names):
                if not name:
                    continue
                token = index if module=='op' else 33|(index<<8)
                if name not in names[:index]:
                    out.write(f"#[inline(never)] pub fn {name}(f:&mut Frame<'_>,s:&Step)->Result<(),Trap>{{(f.dispatch)(f.scope,{token},s)}}\n")
                entries.append(f'({token},{module}::{name})')
            out.write('}\n')
        entries.append('(62,projected)')
        out.write('static SYMBOLS:&[(u32,Handler)]=&['+','.join(entries)+'];\n')


def install(work,rust,target):
    os.chdir(PLAN)
    import integrate, regions
    dest = work/'overlay'
    integrate.overlay(rust,dest,target)
    facade(dest)
    env = dict(os.environ, S=str(work), CARGO_TARGET_DIR=str(target/'cp_region_linked'),
               SESSION_ABI=str(work/'session_abi'), TIMER_ABI=str(work/'timer_abi'),
               LIVE_ABI=str(work/'live_abi'), INDEX_ABI=str(work/'abi'))
    regions.configure(env,work/'regions_abi')
    return dest, env


def catalogue(work, run, laser):
    from catalogue.oracle.join import join
    os.chdir(PLAN/'catalogue')
    directory = work/'catalogue'
    directory.mkdir()
    tables = (PLAN/'native/tables.lsrk').read_text()
    stop = '@export_abi\npub fn cp_native_tables_selection('
    assert tables.count(stop)==1
    (directory/'catalogue.lsrk').write_text(join('../types.lsrk')+'\n'+tables.split(stop)[0])
    run(1,laser,'build','catalogue.lsrk','--release','--lean','--emit-abi','abi',
        '--static-lib','abi/libcatalogue.a',cwd=directory)
    os.chdir(PLAN)


def install_catalogue(work,rust,dest,env,run):
    from catalogue.oracle.adapter.prepare import prepare
    from .trace_calls import probes
    os.chdir(PLAN/'catalogue')
    directory = work/'catalogue'
    (directory/'overlay').symlink_to(dest,target_is_directory=True)
    build = dest/'engine/core-plan/build.rs'
    original = (rust/'engine/core-plan/build.rs').read_text()
    stanza = build.read_text().split('fn main() {',1)[1]
    tail = original.split('fn main() {',1)[1]
    assert stanza.endswith(tail)
    def local(rung,*args):
        return run(rung,*args,cwd=directory)
    prepare(directory,rust,local)
    build.write_text(build.read_text().replace('fn main() {','fn main() {'+stanza[:-len(tail)]))
    env['CP_CATALOGUE_ABI'] = str(directory/'abi')
    native = dest/'engine/core-plan/src/native_tables.rs'
    body = native.read_text()
    start = body.index('pub fn selection_for_native(')
    end = body.index('\n}',start)+2
    forwarding = (PLAN/'native/oracle/adapter/native_tables.rs').read_text()
    wrapper = forwarding.split('pub fn selection_for_native(',1)[1].split('\n}',1)[0]
    wrapper = wrapper.replace('k::','crate::k::').replace('&bindings(p)',
        '&p.bindings.iter().map(|b| ((b.kind as u32)<<16) | u32::from(b.id)).collect::<Vec<_>>()')
    wrapper = wrapper.replace('&events(p)', '&p.handlers.iter().map(|h| h.event as u8).collect::<Vec<_>>()')
    native.write_text(body[:start]+'pub fn selection_for_native('+wrapper+'\n}'+body[end:])
    probes(work)
    os.chdir(PLAN)


def demand_routes(part):
    eager = """    if let Some(r) = scope.routes() {
        plan.extend(table_bytes(r))
    }
"""
    assert part.count(eager)==1
    part = part.replace(eager,'')
    part = part.replace('fn advance(&mut self, code:', 'fn advance(&mut self, scope: &dyn Scope, code:')
    part = part.replace('io.advance(code,', 'io.advance(scope, code,')
    part = part.replace('let mut before = *state;', 'let mut routed = None; let mut before = *state;')
    part = part.replace('k::ce_drive(\n                code,\n                plan,',
                        'k::ce_drive(\n                code,\n                routed.as_deref().unwrap_or(plan),')
    part = part.replace('if tag == BAD - 7 {', """if tag == BAD - 8 {
                assert!(routed.is_none());
                let mut data = plan.to_vec();
                if let Some(r) = scope.routes() {
                    data.extend(table_bytes(r));
                } else {
                    data.push(0);
                }
                routed = Some(data);
            } else if tag == BAD - 7 {""")
    assert 'routed.as_deref()' in part and 'io.advance(scope,' in part
    return part


def bounded(part):
    # A valid u32 request just beyond half the ABI range must not double
    # to an unrepresentable length. Keep the upstream files unchanged.
    part = re.sub(r'(\b(?:self\.)?\w+)\.resize\(\1\.len\(\) \* 2, 0\);',
                  r'assert!(\1.len() < u32::MAX as usize, "wire capacity exhausted");\n'
                  r'\1.resize((\1.len() * 2).min(u32::MAX as usize), 0);',part)
    return part.replace('bytes.resize(256 + 2 * bytes.len(), 0);',
                        'assert!(bytes.len() < u32::MAX as usize, "wire capacity exhausted");\n'
                        'bytes.resize((256 + 2 * bytes.len()).min(u32::MAX as usize), 0);')


def answer_control(part, original):
    # Only the negative control can take this path. The reference is the
    # function in the untouched oracle, including its original held_bits.
    start = original.index('pub fn one_nan(value: Value)')
    end = original.index('\n}',start)+2
    body = original[start:end].replace('pub fn one_nan(', 'fn stock_one_nan(')
    hook = '    assert!(k::ce_one_nan(&mut data).unwrap());'
    assert part.count(hook)==1
    part = part.replace(hook, '''    let accepted = k::ce_one_nan(&mut data).unwrap();
    if std::env::var_os("CP_CASE_STOCK_NAN").is_some() {
        eprintln!("@stock ce_one_nan");
        return stock_one_nan(v);
    }
    assert!(accepted);''')
    return part+'\n'+body.replace('fn stock_one_nan(value: Value) -> Value {',
        'fn stock_one_nan(value: Value) -> Value {\n    use exact_core::vm::action::{held_bits, ONE_NAN};')+'\n'


def page_adapter(part):
    # The two legacy paths allocate from byte length, before they call K.
    # Only use those paths for a bounded single page.
    for signature,code in [
        ('pub fn linked_body(bytes: &[u8]) -> Result<String, String> {',
         'return page_rows(bytes,PAGE).map(|pages| page_text(&pages));'),
        ('pub fn lower(bytes: &[u8]) -> Result<Vec<Step>, String> {','''
        let mut out = Vec::new();
        for page in page_rows(bytes,PAGE)? {
            out.extend(page.chunks_exact(3).map(|row| Step {
                run: symbol(u32::try_from(row[1]).unwrap()).unwrap(),
                pc: usize::try_from(row[0]).unwrap(),
                operand: row[2],
            }));
        }
        return Ok(out);''')]:
        assert part.count(signature)==1
        part = part.replace(signature,signature+'\n    if bytes.len()>PAGE { '+code+' }')
    return part+'\n'+Path(__file__).with_name('pages.rs').read_text()

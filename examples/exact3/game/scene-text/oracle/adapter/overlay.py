"""Build a scratch workspace, retaining the pinned manifests and tests."""
import re, shutil, json, hashlib
from pathlib import Path

def integrate(here, out, root, run, env, timings=False):
    adapter=here/'oracle/adapter'
    tree=out/'tree'
    shutil.copytree(root,tree,symlinks=True,copy_function=shutil.copyfile,ignore=shutil.ignore_patterns('.git','target'))
    src=tree/'game/scene-text/src'
    from adapter.runtime import private_cases
    if not timings:
        reference_tests=private_cases(tree,run)
    content=here/'vendor/game/core/content/oracle/adapter'
    command=(content/'command_value.rs').read_text()
    command=command.replace('use crate::content_k as k;', 'use st_k as k;').replace('impl Description {',"impl super::Commands<'_> {")
    command=command.replace('#[path = "pack.rs"]\nmod pack;\nuse pack::Packed;', 'use super::pack::Packed;')
    (src/'desc').mkdir(exist_ok=True)
    (src/'desc/commands.rs').write_text(command)
    def replace(module,start,end,fragment=None):
        f=src/(module+'.rs')
        text=f.read_text()
        a=text.index(start)
        b=text.index(end,a) if end else len(text)
        f.write_text(text[:a]+(adapter/((fragment or module)+'.rs')).read_text()+'\n'+text[b:])
    replace('lex','pub fn lex(',None)
    replace('parse','pub(crate) fn is_ident(', '/// Whether `text` is one value')
    replace('parse','pub(crate) fn parsed_value(',None,'tree')
    replace('edit','pub fn canonical_path(', '/// The file a path')
    replace('edit','/// Each reason', '/// A rewrite refused','empty')
    replace('edit','impl Refusal {','/// A rewrite:','refusal')
    replace('edit','/// The file a path','#[cfg(test)]','find')
    replace('describe','        Node::Str(_) => {','        Node::Option(item) =>')
    replace('describe','            if unit == "srgb8"', '            } else {','color')
    with (src/'describe.rs').open('a') as f: f.write((adapter/'literal.rs').read_text())
    replace('describe','    while let Node::Record', '/// One traversal', 'unwrap')
    replace('describe','    let Node::Record(_, _, _, members)', 'fn hints(', 'members')
    replace('describe','fn hints(', 'pub(crate) fn fields(', 'empty')
    replace('describe','fn own_fields(', 'pub(crate) fn describe(', 'controls')
    replace('describe','            Some(format!(', '        })\n        .collect()', 'block')
    replace('inspect','pub(crate) fn values(',None)
    replace('development','pub(crate) fn describe(', '#[cfg(all(test')
    replace('value','                let mut slot: Vec<Option<usize>>', '                            let message = format!("`{short}` has no field', 'bind')
    replace('value','                        Some(i) => slot[i] = Some(w),', '            }\n            _ => {\n                let form = match form', 'bind_steps')
    value=src/'value.rs'
    value.write_text(value.read_text().replace('Some(i) if slot[i].is_some() => {','2 => {'))
    replace('value','        let n = if self.near.has(Seed::ColourOfFour)', '    /// `turn(z,', 'srgb')
    replace('value','pub(crate) fn digits(', '/// Why an integer')
    replace('value','        let (whole, frac) = number.split_once', '        let Some(next) = ticks.checked_add', 'ticks')
    replace('value','        let lower = word.to_ascii_lowercase();','        let refuse = |me:', 'empty')
    replace('value','        if ["nan", "inf"', '        self.put(out, &bits.to_le_bytes()', 'float')
    replace('near','use crate::',None)
    replace('lib','    pub(crate) fn nearest(', '/// A refusal in a file.', 'fault')
    replace('lib','    pub fn report(', '/// A behaviour broken', 'report')
    lib=src/'lib.rs'
    lib.write_text(lib.read_text().replace('format!("{found} is not allowed here")','Self::text(found,2)'))
    replace('lib','impl fmt::Display for Diagnostic', '/// What a check gives','diag')
    shutil.copyfile(content/'pack.rs',src/'st_pack.rs')
    replace('desc','fn well_formed(', 'impl Desc {','nodes')
    replace('desc','    pub fn type_name(', '    /// Fields as', 'type')
    replace('desc','    pub fn fills(', '\n}\n\n/// Under the seed', 'fit')
    desc=src/'desc.rs'
    desc.write_text(desc.read_text().replace('if !well_formed(&description) {','let result=structure(&description); assert_ne!(result,-2); if result<0 {').replace('let depth = deepest(&description);','let depth=u32::try_from(result).expect("invalid graph depth");'))
    desc.write_text(desc.read_text().replace('description\n            .check_command_extents()', 'Commands(&description).check_command_extents()'))
    replace('desc','        let Some(split) = bytes.len()', '        let description: Description')
    replace('desc','            let past = t.path.match_indices', '            if past.is_some()', 'path')
    replace('bake','        let mut keyed: Vec<(u64, usize)>', '        self.charged = self.charged.saturating_add(rows.len()', 'baked_table')
    bake=src/'bake.rs'
    body=bake.read_text().replace('keys: keyed.iter().map(|(k, _)| *k).collect(),','keys,')
    body=body.replace('parts.sort_by_key(|p| p.id);', 'parts = crate::index::ordered(parts, |p| ("", p.id, 0));')
    body=body.replace('tables.sort_by_key(|t| t.row);', 'tables = crate::index::ordered(tables, |t| ("", t.row, 0));')
    body=body.replace('rows.sort_unstable_by_key(|r| (r.row, r.key));', 'rows = crate::index::ordered(rows, |r| ("", r.row, r.key));')
    bake.write_text(body)
    replace('bake','        let total = self.schema_bytes.checked_add', '        let desc = self.desc;', 'schema')
    replace('bake','                charged = charged.zip', '            Some(c) => {','row_credit')
    bake=src/'bake.rs'
    bake.write_text(bake.read_text().replace('shape_sizes: Vec<Option<u64>>,','shape_sizes: Vec<u64>, packed: crate::desc::pack::Packed,').replace('shape_sizes: vec![None;', 'packed: crate::desc::pack::Packed::from_description(&desc.description), shape_sizes: vec![0;'))
    replace('bake','    fn shape_size(', '    fn record_id(', 'size')
    replace('bake','    let mut emits = vec![None;', '    let mut parts = Vec::new();')
    replace('bake','/// Whether each checked part makes an entity', "impl<'a> Baker<'a>",'empty')
    replace('bake','        let mut hash = exact_game_core::data::Hasher::new();',None,'digest')
    shutil.copyfile(adapter/'index.rs',src/'index.rs')
    with lib.open('a') as f: f.write('\nmod index;\n')
    replace('scene','    let mut order: Vec<usize>', '    let bytes = files.iter()', 'scene_files')
    replace('scene','        let mut ids: HashMap<u64, usize>', '        let mut declared', 'scene_declare')
    replace('scene','            self.probe(2);', '            if let Some(fault) = refused', 'scene_declared')
    replace('scene','        let mut keys: HashSet<&str>', '            let mut ctx = Ctx::new(self.desc, Err("a table', 'scene_rows')
    replace('scene','    /// Whether a row\'s key', '    /// Refuses each include', 'empty')
    replace('scene','        let mut seen: HashMap<u64, usize>', '        self.infos[i].paths = paths;', 'scene_ids')
    scene=src/'scene.rs'
    body=scene.read_text().replace('names: HashMap<String, usize>,','names: crate::index::Index,').replace('names: HashMap::new(),','names: crate::index::Index::default(),')
    body=body.replace('ids.insert(id, index);','accepted[ordinal] = index;').replace('self.names.insert(name.clone(), index);','self.names.push(name, 0, 0);')
    body=body.replace('        declared\n', '        self.names.build();\n        declared\n')
    body=body.replace('self.names.get(&u.name.text).copied()', 'self.names.find(&u.name.text).first().map(|&i| i as usize)')
    for name in ('assets','diagnostics'):
        body=body.replace(name+'.sort_by(|a, b| (&a.file, a.pos).cmp(&(&b.file, b.pos)));',
                          name+' = crate::index::ordered('+name+', |v| (&v.file, v.pos.line as u64, v.pos.col as u64));')
    scene.write_text(body.replace('use std::collections::{HashMap, HashSet};','use std::collections::HashMap;'))
    replace('scene','        let n = self.infos.len();','        for (i, u, chain) in found','cycles')
    replace('scene','            let (mut depth, mut made', '                    let message = format!(', 'expand')
    replace('scene','                    refused = true;', '                let message = format!(', 'charge')
    replace('scene','                refused = true;', '                let message = format!(', 'hold')
    replace('scene','            self.infos[i].held = self.hold(i);', '    /// The chain of includes', 'held')
    replace('scene','fn chain(names:',None)
    replace('resident','pub(crate) fn no(', 'fn diagnostics(', 'response')
    replace('resident','fn diagnostics(', '/// Answers each request', 'diagnostics')
    replace('resident','    let hex: String = part.iter()', None, 'baked_fields')
    replace('resident','    let digest = format!', '        if let Some(message) = crate::edit::ambiguous_blocks','routing')
    replace('resident','    match op {','        _ => no(', 'checked')
    resident=src/'resident.rs'
    resident.write_text(resident.read_text().replace('op == "command"','verb==4').replace('op == "edit"','verb==5').replace('op == "rewrite"','verb==6').replace('op == "splice"','verb==7'))
    replace('resident','    let line = std::str::from_utf8(header)', 'pub(crate) fn opt')
    replace('resident','    let mut held = None;', 'fn answer(', 'session')
    replace('resident','    let supplied = path.strip_prefix', '    let bytes = match supplied', 'inline')
    replace('resident','    if held\n', '        match Desc::read(&bytes)', 'refresh')
    replace('command','    if args == ["--resident"]', '        return crate::resident', 'args')
    replace('command','    let (mut out, mut looks', '    let (description, dir)')
    replace('command','    let (_bundle_lock, staging)', '    println!(\n        "{} files checked','publish')
    replace('command','fn lock_bundle(', 'fn bundle_parent(', 'lease')
    replace('command','/// Opens a temporary file', 'fn publication_failed(', 'stage')
    replace('command','    let mut files = Vec::new();','    let verdict = check(&desc, &files);','directory')
    replace('desc','#[derive(Default)]\nstruct Listed', 'fn schema(message:', 'listed')
    replace('desc','        let exact = listed', '        near.probe(1 + found.len()', 'listed_find')
    body=desc.read_text().replace("use std::borrow::Borrow;","").replace("use std::hash::Hash;","")
    body=body.replace('        for t in &description.tools {', '        for group in &mut listed { group.seen.resize(description.tools.len()*4, 0); }\n        for t in &description.tools {')
    body=body.replace('        Commands(&description).check_command_extents()', '        for group in &mut listed { group.finish(); }\n        Commands(&description).check_command_extents()')
    desc.write_text(body)
    replace('scene','    fn visit(&self)', '    /// Names every scene', 'charge_work')
    replace('scene','    let work = Work {','    let mut diagnostics:', 'work')
    body=scene.read_text().replace('    values: u64,','    work: Cell<st_k::StWork>,').replace('    nodes: Cell<u64>,','')
    body=body.replace('        values: 0,','        work: Cell::new(st_k::StWork::default()),').replace('        nodes: Cell::new(0),','')
    body=body.replace('let (mut parsed, mut tokens, mut joined) = (Vec::new(), 0, 0);','let mut parsed = Vec::new();')
    body=body.replace('tokens += lexed.len() as u64;', 'let tokens = lexed.len() as u64;').replace('joined += bytes;', 'c.charge_work(0, tokens, bytes);')
    body=body.replace('self.values += ctx.visited;', 'self.charge_work(1, ctx.visited, 0);')
    for amount in ['work[0]', 'summary[4]']:
        body=body.replace('self.nodes.set(self.nodes.get()+'+amount+');','self.charge_work(2, '+amount+', 0);')
    scene.write_text(body)
    # Public limits and the implementation must read the same K constants.
    limits=dict(re.findall(r'^const ST_(\w+): u(?:32|64)=(\d+)$',(here/'types.lsrk').read_text(),re.M))
    lib=src/'lib.rs'
    body,count=re.subn(r'^pub const (\w+): (u32|u64|usize) = .*?;$',
        lambda m:f'pub const {m[1]}: {m[2]} = {limits[m[1]]};',lib.read_text(),flags=re.M)
    assert count==11
    lib.write_text(body)
    replace('resident','        let path = q(at);','        return done.unwrap_or_else','spliced')
    replace('resident','#[derive(Default)]\nstruct Work', '/// Both edits and saves','change')
    replace('describe','fn shape(desc:', '/// The textual record','display')
    rate=re.search(r'const ST_NEAR_PER_BYTE: u64=(\d+)',(here/'types.lsrk').read_text())[1]
    with (out/'abi/st.rs').open('a') as abi:
        abi.write('\npub const NEAR_PER_BYTE:u64='+rate+';\n')
    from adapter.runtime import instrument, calls, bypass, isolate
    instrument(out)
    run('rustc','--edition=2021','--crate-name=st_k','--crate-type=rlib','-O','abi/st.rs','-Lnative=.','-lstatic=st')
    env['CARGO_ENCODED_RUSTFLAGS']='--extern=st_k='+str(out/'libst_k.rlib')+'\x1f-Ldependency='+str(out)
    env['CARGO_ENCODED_RUSTDOCFLAGS']=env['CARGO_ENCODED_RUSTFLAGS']
    env['CARGO_TARGET_DIR']=str(out/'integrated')
    env['CARGO_PROFILE_DEV_DEBUG']='0'
    timing=out/'measurements.json'
    digest=hashlib.sha256((out/'st.lsrk').read_bytes()).hexdigest()
    def measure():
        trace=out/'measurements.trace'
        env['ST_TRACE']=str(trace)
        trials=[]
        raw=run('cargo','test','--offline','--locked','--release','-p','exact-game-scene-text',
                '--test','measure','--test','resident','--','--ignored','--nocapture','--test-threads=1',cwd=tree/'game',trials=trials)
        lines=[line for line in raw.splitlines() if 'bar ' in line or 'warm median' in line or ' exported in ' in line]
        tests=sum(map(int,re.findall(r'test result: ok. (\d+) passed;',raw)))
        # The sole ignored resident test drives a child process. Only
        # attribute it after observing that process and both test passes.
        measured=calls(trace)
        reached={}
        for suite in ('measure','resident'):
            module=(src.parent/'tests'/(suite+'.rs')).read_text()
            names=re.findall(r'#\[ignore\]\s*fn (\w+)',module)
            assert names and all('test '+name+' ...' in raw for name in names), suite
            reached[suite]=names
        assert tests==sum(map(len,reached.values())) and lines
        assert any(case=='checker_bars' for _,case,_ in measured)
        assert any(case=='main' and Path(exe).name=='scene-check' for exe,case,_ in measured)
        receipt=dict(source_sha256=digest,rustc=run('rustc','--version',cwd=tree/'game').strip(),
            compiler_pin=env['K_PIN'],exact3_pin=env['EXACT3_PIN'],passed=tests,output=lines,reached=reached,trials=trials,
            runtime_entries=sorted({row[2] for row in calls(trace)}))
        timing.write_text(json.dumps(receipt,indent=2)+'\n')
        print(receipt)
        return receipt
    if timings:
        return measure()
    totals={}
    for name in ['exact-game-scene-text','exact-game-lantern-isle']:
        trace=out/(name+'.trace')
        env['ST_TRACE']=str(trace)
        raw=run('cargo','test','--offline','--locked','-p',name,'--','--test-threads=1',cwd=tree/'game')
        rows=re.findall(r'test result: ok. (\d+) passed; (\d+) failed; (\d+) ignored;',raw)
        totals[name]=dict(zip(['passed','failed','ignored'],(sum(map(int,col)) for col in zip(*rows))))
        assert totals[name]['passed']>0 and totals[name]['failed']==0
        print(name,totals[name],flush=True)
        entries=sorted(set(row[2] for row in calls(trace)))
        assert 'st_lex' in entries and 'st_parse' in entries
        totals[name]['runtime_entries']=entries
    env.pop('ST_TRACE')
    private_trace=out/'private.trace'
    env['ST_TRACE']=str(private_trace)
    mixed_tests=private_cases(tree,run)
    env.pop('ST_TRACE')
    assert mixed_tests==reference_tests
    totals['private_cases']=dict(reference=reference_tests,integrated=mixed_tests)
    totals.update(bypass(out/'exact-game-scene-text.trace',tree,out,env,private_trace))
    totals['isolated']=isolate(out/'exact-game-scene-text.trace',tree,out,run)
    totals['separate_release_measurements']=measure()
    env.pop('ST_TRACE')
    return totals

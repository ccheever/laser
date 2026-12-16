from pathlib import Path
import os, shutil

work = Path(os.environ["TMPDIR"]).resolve()
def rust_tree():
    return Path(os.environ["RUST_TREE"]).resolve(strict=True)

overlay = work / "overlay"
src = overlay / "js/ibex/src"


def reset():
    (src.parent / "build.rs").unlink(missing_ok=True)
    shutil.copytree(rust_tree()/"js/ibex/src", src, dirs_exist_ok=True)


def harvest():
    rust = rust_tree()
    if overlay.exists():
        shutil.rmtree(overlay)
    def ignore(path, files):
        # Both roots are canonical and copytree preserves symlinks.
        # Exclude the output tree without resolving every source file.
        skipped = {".git"}
        directory = Path(path)
        if directory == rust:
            skipped.add("target")
        if directory == work.parent:
            skipped.add(work.name)
        return skipped
    shutil.copytree(rust,overlay,symlinks=True,ignore=ignore)
    reset()
    inputs = (src / "wire/string_tests.rs").read_text()
    inputs = inputs.replace("    let frame =", """
    let (raw, wide, _, _) = unsafe {
        ibex_vm::string::string_parts(&vm.heap, value.as_ptr().unwrap())
    };
    capture(raw, wide);
    let frame =""").replace("    for limit in [expected.", """
    capture(&raw, true);
    for limit in [expected.""")
    (src / "wire/harvest.rs").write_text(inputs + Path("oracle/harvest.rs").read_text()
        + '\nmod wire_vectors { use super::super::*;\n' + Path("oracle/wire.rs").read_text().replace("use super::*;", "") + "}\n")
    with (src / "wire.rs").open("a") as f:
        print("#[cfg(test)] mod harvest;", file=f)




def link(abi):
    with (src / 'lib.rs').open('a') as f:
        print(f'#[path="{abi}/ibx.rs"] mod k;', file=f)
        print(f'#[link(name="ibx",kind="static")] unsafe extern "C" {{}}', file=f)
    os.environ["IBX_LINK_DIR"]=str(abi)
    (src.parent / "build.rs").write_text(
        'fn main() {println!("cargo:rerun-if-env-changed=IBX_LINK_DIR");'
        'println!("cargo:rustc-link-search=native={}",std::env::var("IBX_LINK_DIR").unwrap());}\n')


def adapt(abi):
    reset()
    link(abi)
    shutil.copy('oracle/adapter/strings.rs', src / 'wire/strings.rs')
    replace_bodies('wire')
    name_storage()
    budget_storage()
    change('wire',[(expr+'.min(RESERVE)','crate::k::ibx_reserve('+expr+' as u64).unwrap() as usize')
                   for expr in ['items.len()','fields.len()','count']])
    replace_bodies('reader')
    with (src/'wire.rs').open('a') as f:
        print(Path('oracle/adapter/read_helper.rs').read_text(),file=f)
    replace_bodies('typed')
    replace_bodies('response')
    engine()
    hosts()
    prelude_names()
    dispatch()
    source_parameters()


def replace_bodies(stem):
    import re
    path = src / {'reader':'wire.rs','typed':'wire.rs','response':'capsec_carriers.rs'}.get(stem,stem+'.rs')
    code = path.read_text()
    patch = Path('oracle/adapter',stem+'.rs').read_text()
    for fn in re.finditer(r'^fn (\w+)\(.*?^}',patch,re.S|re.M):
        name = fn[1]
        old = re.compile(r'^( *)[^\n]*?\bfn '+name+r'\(.*?^\1}',re.S|re.M).search(code,code.index('impl ReplyWriter') if name=='finish' else 0)
        assert old,name
        opening = code.index('{',old.start())
        body = fn[0].split('{',1)[1]
        code = code[:opening+1]+body+code[old.end():]
    path.write_text(code)


def extra_harvest(names, adapted=False):
    for name in names:
        extra = Path('oracle',name+'.rs').read_text()
        if name=='local_calls':
            client = "adapter/local_calls.rs" if adapted else "paused_stock.rs"
            extra = extra.replace("// INSERT_PROVIDER", Path("oracle",client).read_text())
            with (src/'carrier/local.rs').open('a') as f:
                print('\n#[cfg(test)] mod shared_harvest {',extra,'}',file=f)
            continue
        if name=='payloads':
            with (src/'carrier/local.rs').open('a') as f:
                print('#[cfg(test)] mod payload_harvest {',extra,'}',file=f)
            continue
        if name=='methods':
            with (src/'capsec_carriers.rs').open('a') as f:
                print('#[cfg(test)] mod methods_harvest {',extra,'}',file=f)
            continue
        if name=='bindings':
            extra=extra.replace('// INSERT_BINDING_TABLES',binding_vectors())
            with (src/'web_events.rs').open('a') as f:
                print('#[cfg(test)] mod bindings_harvest {',extra,'}',file=f)
            continue
        if name=='telemetry':
            with (src/'lib.rs').open('a') as f:
                print('#[cfg(test)] mod meter_harvest {',extra,'}',file=f)
            continue
        if name=='reader':
            with (src/'wire.rs').open('a') as f:
                print('#[cfg(test)] mod reader_harvest {',extra,'}',file=f)
            continue
        if name=='names':
            with (src/'lib.rs').open('a') as f:
                print('#[cfg(test)] mod names {mod harvest {',extra,'}}',file=f)
            continue
        if name=='origins':
            with (src/'actor.rs').open('a') as f:
                print('#[cfg(test)] mod origins {use super::*; mod harvest {',extra,'}}',file=f)
            continue
        if name == 'capsec':
            cases=(src.parent/'tests/capsec_phase_b.rs').read_text()
            extra+=cases[cases.index('const POLICY_JSON:'):cases.index('struct MapResolver')]
        if name == 'response':
            cases=(src.parent/'tests/capsec_phase_b.rs').read_text()
            extra+=cases[cases.index('const POLICY_JSON:'):cases.index('struct MapResolver')]
            with (src/'capsec_carriers.rs').open("a") as f:
                print('#[cfg(test)] mod responses { use super::*; mod harvest {',extra,'}}',file=f)
            continue
        if name == 'typed':
            fixtures=(src.parent/'tests/carrier_direct_bytes.rs').read_text()
            extra += fixtures[fixtures.index('struct Fixture {'):fixtures.index('/// Reference oracle')]
            extra += 'fn refusals()->Vec<Vec<u8>> {\n'
            extra += fixtures[fixtures.index('    // 1. Contract'):fixtures.index('    for (label, payload) in &cases')]
            extra += 'cases.into_iter().map(|(_,bytes)| bytes).collect() }\n'
            with (src/'wire/harvest.rs').open("a") as f:
                print('mod typed {',extra,'}',file=f)
            continue
        if name == 'lib':
            inputs = (src.parent/'tests/ibc_fuzz.rs').read_text()
            extra += 'use ibex_bc::{Opcode, LineEntry, format::{FuncBuild, ModuleBuilder}};\n'
            extra += inputs[inputs.index('fn function(name_str'):inputs.index('/// Each artifact loads')]
        with (src/('carrier/local.rs' if name=='local' else name+'.rs')).open("a") as f:
            print('#[cfg(test)] mod harvest {',extra,'}',file=f)


def change(stem, edits):
    path = src/(stem+'.rs')
    code = path.read_text()
    for old,new in edits:
        assert old in code,old
        code = code.replace(old,new)
    path.write_text(code)


def engine():
    replace_bodies('actor')
    replace_bodies('lib')
    change('lib', [
        ('let end = ibc_end(&view).ok_or_else(|| invalid("unbounded last section".into()))?;',
         '''let end = ibc_end(&view).unwrap_or_default();
    let extra = k::ibx_trailing(bytes.len() as u64,end as u64).unwrap();
    if extra == u64::MAX {return Err(invalid("unbounded last section".into()))}'''),
        ('if end != bytes.len() {', 'if extra != u64::MAX-1 {'),
        ('bytes.len().saturating_sub(end)', 'extra')])
    cache_projection()
    meter_storage()
    change('lib',[('(self.config.max_stack_bytes / 256).clamp(8, 4_096)',
                   'k::ibx_frames(self.config.max_stack_bytes as u64).unwrap() as usize')])
    with (src/'lib.rs').open('a') as f:
        print(Path("oracle/adapter/message.rs").read_text(),file=f)
    path=src/'actor.rs'
    code=path.read_text().split('fn parse_actor_origin(')[0]
    fields=code[code.index('    mode: ExecutionMode,'):code.index('\n}',code.index('pub struct IbexActorRuntime'))]
    code=code.replace(fields,"""    engine: Option<IbexEngine>,
    keys: Vec<u8>,
    clock: [u64; 6],
    slots: Vec<u64>,
    labels: Vec<crate::k::IbxLabel>,
    label_bytes: Vec<u8>,""")
    path.write_text(code+Path("oracle/adapter/origins.rs").read_text())
    change('actor',[('if self.state != ActorState::Running {',
                   'let gate=crate::k::ibx_can_turn(&self.clock,epoch).unwrap(); if gate==1 {'),
                   ('if epoch != self.account_partition_epoch {','if gate==2 {'),
                   ('self.state)', 'self.state())'),
                   ('self.account_partition_epoch\n','self.account_partition_epoch()\n'),
                   ('self.mode == ExecutionMode::BuildBake && outcome.entropy_draws > 0',
                    '!crate::k::ibx_actor_result(&self.clock,outcome.entropy_draws).unwrap()')])


def hosts():
    for mod in ['capsec','capsec_carriers','host']:
        replace_bodies(mod)
    for name,adapter in [('capsec','usage'),('host','seed')]:
        with (src/(name+'.rs')).open('a') as f:
            print(Path('oracle/adapter',adapter+'.rs').read_text(),file=f)
    change('capsec', [
        ('state.revoked || expected.is_some_and(|epoch| epoch != state.session_epoch)',
         '!crate::k::ibx_live(state.session_epoch,expected.unwrap_or_default(),expected.is_some(),state.revoked).unwrap()'),
        ('state.revoked || state.session_epoch != lease.session_epoch',
         '!crate::k::ibx_live(state.session_epoch,lease.session_epoch,true,state.revoked).unwrap()'),
        ('!app_ok || !pkg_ok','!crate::k::ibx_commit(app_ok,pkg_ok).unwrap()'),
        ('''if state.session_epoch != self.session_epoch {
            return;
        }''','let current=state.session_epoch;'),
        ("""struct BudgetUsage {
    calls: u64,
    request_bytes: u64,
    response_bytes: u64,
    bytes_out: u64,
    in_flight: u32,
}""", "struct BudgetUsage([u64;5]);"),
        ('acc.in_flight = acc.in_flight.saturating_sub(1);',
         'assert!(crate::k::ibx_drop_lease(&mut acc.0,self.session_epoch,current,self.holding_concurrency).unwrap());'),
        ('|acc| acc.in_flight','|acc| u32::try_from(acc.0[4]).expect("bounded K gauge")')])
    change('capsec_carriers',[
        ('k.eq_ignore_ascii_case(name)', 'if name == "location" {u32::try_from(k.len()).is_ok() && crate::k::ibx_location(k.as_bytes()).unwrap()} else {k.eq_ignore_ascii_case(name)}')])
    change('host',[
        ('agent: Option<AgentStream>', 'agent: Option<[u32;33]>'),
        ('AgentStream::new(seed, "typescript")','ibx_agent(seed,false)'),
        ('AgentStream::new(seed, "")','ibx_agent(seed,true)'),
        ('while !out.is_empty() {','loop { let request=crate::k::ibx_draw(out.len() as u64,false,true,u32::try_from(self.offset).expect("bounded entropy offset")).unwrap(); if request==0 {return Ok(())}'),
        ('if self.offset == ENTROPY_BUFFER_BYTES {','if request==3 {'),
        ('self.offset = 0;', 'self.offset=crate::k::ibx_refilled(u32::try_from(self.offset).expect("bounded entropy offset"),true).unwrap() as usize;'),
        ('data_ptr.is_null() || byte_offset.saturating_add(byte_len) > avail',
         '!crate::k::ibx_view(byte_offset as u64,byte_len as u64,ab_len as u64,ept_len as u64,!data_ptr.is_null()).unwrap()'),
        ('''            let count = out.len().min(ENTROPY_BUFFER_BYTES - self.offset);
            let (head, tail) = out.split_at_mut(count);
            head.copy_from_slice(&self.bytes[self.offset..self.offset + count]);''',
         '''            let count=crate::k::ibx_entropy(&self.bytes[..],u32::try_from(self.offset).expect("bounded entropy offset"),out).unwrap() as usize;
            let (_,tail)=out.split_at_mut(count);'''),
        ('let uuid = crypto::format_uuid(bytes);','''let mut uuid_bytes=[0;36];
        assert_eq!(crate::k::crypto_format_uuid(&bytes,&mut uuid_bytes).unwrap(),36);
        let uuid=std::str::from_utf8(&uuid_bytes).unwrap();'''),
        ('let digest = crypto::digest(sha, input).into_boxed_slice();','''let kind=match sha{Sha::Sha256=>256,Sha::Sha384=>384,Sha::Sha512=>512};
        let mut digest=vec![0;kind as usize/8].into_boxed_slice();
        assert_eq!(crate::k::ibx_digest(kind,input,&mut digest).unwrap(),kind/8);''')])


    path=src/'host.rs'
    s=path.read_text()
    a=s.index('let sha = match alg_str')
    b=s.index('let data_live =',a)
    s=s[:a]+"""let sha=match crate::k::ibx_algorithm(alg_str.as_bytes()).unwrap(){
            256=>Sha::Sha256,384=>Sha::Sha384,512=>Sha::Sha512,
            _=>{vm.pop_roots(saved);return Err(vm.make_type_error(&format!("unsupported digest algorithm: {}",alg_str.to_ascii_uppercase())));}
        };
        """+s[b:]
    a=s.index('let cbs: [CapCallback; PRELUDE_CAP_COUNT]')
    b=s.index('for (name, cb)',a)
    s=s[:a]+'let cbs:[CapCallback;PRELUDE_CAP_COUNT]=std::array::from_fn(|i|ibx_prelude_cb(&st,i));\n'+s[b:]
    path.write_text(s.replace('for name in names {','for (i,name) in names.into_iter().enumerate() { assert_eq!(crate::k::ibx_prelude(u32::try_from(i).expect("fixed prelude index"),true).unwrap(),8);'))


def dispatch():
    replace_bodies('turn_host')
    change("turn_host",[("Rc<Cell<BoundHost>>","Rc<RefCell<(u32,BoundHost)>>")])
    with (src/"turn_host.rs").open("a") as f:
        print(Path("oracle/adapter/turn_helper.rs").read_text(),file=f)
    replace_bodies('intl')
    option_projection()
    intl_bindings()
    change('intl',[('if min > max {','if !crate::k::ibx_digits(min.into(),max.into()).unwrap() {')])
    replace_bodies('runtime')
    replace_bodies('carrier')
    change('carrier', [('''if exact_plan::host_owned_source(name)
                || plan.module_named(name).is_some()
                || plan.fetch_named(name).is_some()''',
        '''if !crate::k::ibx_app_source(name.as_bytes(),plan.module_named(name).is_some(),
                plan.fetch_named(name).is_some()).unwrap()''')])
    change('carrier/local', [
        ('format!("{package}#{operation}")','ibx_request_key(package,operation)'),
        ('''!package.starts_with("local/") || !row.send || operation.contains('.')''',
         '''!crate::k::ibx_local_allowed(package.as_bytes(),operation.as_bytes(),row.send).unwrap()'''),
        ('''        if op == "poll" {
            return Ok(self.response.take().unwrap_or_default());
        }
        let (options, result) = self
            .allowed
            .get(op)
            .ok_or_else(|| format!("undeclared operation {op}"))?;
        let (package, operation) = op.split_once('#').ok_or("invalid local operation")?;
        let args = match options {
            Some(shape) => vec![from_json_text(text, shape)?],
            None if text == "{}" => Vec::new(),
            None => return Err(format!("{op} takes no arguments")),
        };''',
         '''        let spec = self.allowed.get(op);
        let action = crate::k::ibx_local_op(op.as_bytes(),text.as_bytes(),spec.is_some(),
            spec.is_some_and(|s|s.0.is_some())).unwrap();
        let args = match action {
            1 => return Ok(self.response.take().unwrap_or_default()),
            2 => return Err(format!("undeclared operation {op}")),
            3 => return Err("invalid local operation".into()),
            4 => return Err(format!("{op} takes no arguments")),
            5 => vec![from_json_text(text,spec.unwrap().0.as_ref().unwrap())?],
            6 => Vec::new(),
            _ => unreachable!(),
        };
        let (_,result)=spec.unwrap();
        let next=crate::k::ibx_parts(op.as_bytes()).unwrap() as usize;
        let (package,operation)=(&op[..next-1],&op[next..]);''')])
    change('intl',[
        ('!(code.len() == 3 && code.bytes().all(|b| b.is_ascii_alphabetic()))',
         '!crate::k::ibx_currency(code.as_bytes()).unwrap()'),
        ('if !n.is_finite() || !(0.0..=21.0).contains(&n) {',
         'let digits=crate::k::ibx_fraction(n.to_bits()).unwrap(); if digits==256 {'),
        ('Ok(Some(n as u8))','Ok(Some(u8::try_from(digits).expect("validated fraction digits")))')])
    replace_bodies('web_events')
    event_receivers()
    with (src/'web_events.rs').open('a') as f:
        print(Path('oracle/adapter/visit.rs').read_text(),file=f)
    change('web_events',[
        ('(FIRST_LISTENER..stored_array_len(vm, list)).enumerate()', 'ibx_visit(FIRST_LISTENER,stored_array_len(vm,list)).enumerate()'),
        ('(snap_base..snap_end).enumerate()', 'ibx_visit(snap_base,snap_end).enumerate()'),
        ('array_len(vm, arr_ptr).min(backing)',
         'crate::k::ibx_stored(u32::try_from(array_len(vm, arr_ptr)).expect("guest array length"),u32::try_from(backing).expect("guest backing length")).unwrap() as usize'),
        ('if (step & 63) == 0 {','let charge=crate::k::ibx_poll(step as u64).unwrap(); if charge!=0 {'),
        ('vm.charge_runtime_fuel(64)','vm.charge_runtime_fuel(charge)'),
        ('vm.budget_exhausted() || vm.memory_exhausted()',
         'crate::k::ibx_propagate(vm.budget_exhausted(),vm.memory_exhausted()).unwrap()'),
        ('''            if callback.is_undefined() {
                continue;
            }''',
         '''            let action=crate::k::ibx_listener(!callback.is_undefined(),
                array_get(vm,entry,LISTENER_ONCE)==Value::TRUE).unwrap();
            if action==0 { continue; }'''),
        ('if array_get(vm, entry, LISTENER_ONCE) == Value::TRUE {','if action==2 {')])
    change("carrier/local", [
        ("pending: BTreeMap<u64, Shape>,","pending: Vec<Option<Shape>>,"),
        ("next: u64,", "ids: [u64;2], rows: Vec<crate::k::IbxPending>,"),
        ("Ok(id.to_string())", """let mut digits=[0;20];
        let at=crate::k::ibx_index(id,&mut digits).unwrap() as usize;
        Ok(std::str::from_utf8(&digits[at..]).unwrap().to_owned())"""),
        ("""        self.next += 1;
        let id = self.next;
        self.pending.insert(id, result.clone());""",
         """        let id=self.issue(result.clone())?;"""),
        ("""        let shape = host
            .pending
            .remove(&id)
            .ok_or("unknown or duplicate provider completion")?;""",
         """        let shape=host.consume(id)?;"""),
        ("""        host.response = Some(match payload {
            Ok(json) => format!("{id}:+{json}"),
            Err(msg) => format!("{id}:-{msg}"),
        });""","        host.frame(id,payload);"),
        ("if !self.host.borrow().pending.is_empty() =>",
         "if crate::k::ibx_local_wait(&self.host.borrow().ids,true).unwrap() =>")])
    with (src/"carrier/local.rs").open("a") as f:
        print(Path("oracle/adapter/local.rs").read_text(),file=f)


def option_projection():
    import re
    path=src/'intl.rs'
    groups=iter([1,2,3,4,5,6,7,7,8])
    tags=iter([1,2,1,2,1,2,3,1,2,3,2,1,1,2,3,1,2,3,1,2,3,1,2])
    code=re.sub(r'match (read_opt_str\(.*?\?\.|style_str\.)as_deref\(\)',
                lambda m:f'match pick({next(groups)}, {m[1]}as_deref())',path.read_text())
    code=re.sub(r'(?:None \| )?Some\("[A-Za-z]+"\) =>',lambda m:f'Ok({next(tags)}) =>',code)
    assert not list(groups) and not list(tags) and code.count("Some(other) =>")==9
    code=code.replace("Some(other) =>","Ok(_)=>unreachable!(), Err(other) =>")
    path.write_text(code+"""
fn pick(group:u32,word:Option<&str>)->Result<u32,&str>{
    let text=word.unwrap_or_default();
    match crate::k::ibx_option(group,word.is_some(),text.as_bytes()).unwrap(){
        0=>Err(text), n=>Ok(n)
    }
}
""")


def cache_projection():
    path=src/'lib.rs'
    code=path.read_text()
    a=code.index('        match init_res {')
    b=code.index('                    // Module drew entropy',a)
    code=code[:a]+"""        let micro=if init_res.is_ok(){init_vm.drain_microtasks().err()}else{None};
        let err=init_res.as_ref().err().or(micro.as_ref());
        let action=k::ibx_cache(init_res.is_err(),matches!(init_res,Err(VmError::Thrown(_))),
            err.is_some_and(|e|is_containment(e,&init_vm)),micro.is_some(),
            init_rng_draws.load(Ordering::Relaxed),init_clock_reads.load(Ordering::Relaxed),
            init_cap_calls.load(Ordering::Relaxed)).unwrap();
        match action {
            3=>{
                let fault=self.map_vm_error(err.unwrap().clone(),Some(&init_vm));
                Err(self.finalize_fault(fault))
            }
            2=>{
"""+code[b:]
    a=code.index('                init_vm.set_deadline(None);',a)
    code=code[:a]+"""            1=>{
                let exports_val=init_res.unwrap();
"""+code[a:]
    a=code.index('            Err(err) if is_containment',a)
    b=code.index('    /// Prepare a fresh',a)
    path.write_text(code[:a]+"""            _=>unreachable!()
        }
    }

"""+code[b:])


def generated(abi):
    """Leave all Rust bodies in place and attach private differential tests."""
    reset()
    link(abi)
    attach_table()
    with (src/"carrier/local.rs").open("a") as f:
        print('\n#[cfg(test)] mod differential {',Path("oracle/generated_local.rs").read_text(),'}',file=f)
    with (src/"capsec_carriers.rs").open("a") as f:
        print("""
#[cfg(test)]
pub(crate) fn ibx_stripped(name: &str) -> bool {
    let mut headers = vec![(name.to_owned(), String::new())];
    strip_cross_origin_credentials(&mut headers);
    headers.is_empty()
}
#[cfg(test)]
pub(crate) fn ibx_has_location(name: &str) -> bool {
    find_header(&[(name.into(),String::new())], "location").is_some()
}
""",file=f)
    with (src/'web_events.rs').open('a') as f:
        predicate = "kinds.iter().any(|&kind| f64::from(kind) == k)"
        assert predicate in (src/'web_events.rs').read_text()
        print("#[cfg(test)] pub(crate) fn ibx_stock_receiver(group:u32,k:f64)->bool {",
              "let kinds:&[i32]=match group {1=>&[KIND_TARGET,KIND_SIGNAL],2=>&[KIND_SIGNAL],3=>&[KIND_CONTROLLER],_=>unreachable!()};",
              predicate, "}",file=f)
    wire=Path('oracle/adapter/wire.rs').read_text().split('\nfn charge(')[0]
    wire+=Path('oracle/adapter/read_helper.rs').read_text().split("impl PlanBytesReader")[0]
    typed=Path('oracle/adapter/typed.rs').read_text().replace('fn validate_plan_args_bytes()', 'fn validate_plan_args_bytes(bytes: &[u8],plan: &Plan,params: &[TypesId]) -> Result<(),RuntimeFault>')
    projections=(wire+typed).replace('fn validate_plan_', 'pub(super) fn validate_plan_')
    tests=(src.parent/'tests/ibc_fuzz.rs').read_text()
    fixtures=tests[tests.index('fn function(name_str'):tests.index('/// Each artifact loads')]
    with (src/'wire.rs').open('a') as f:
        print('\n#[cfg(test)] mod differential {',file=f)
        print('use ibex_bc::{Opcode, LineEntry, format::{FuncBuild, ModuleBuilder}};',file=f)
        print(fixtures,file=f)
        print('mod projection {use super::*;',projections,'}',file=f)
        print(Path("oracle/reader.rs").read_text().split("use super::*;")[0],
              Path("oracle/generated_reader.rs").read_text(),file=f)
        print(Path("oracle/generated_numeric.rs").read_text(),file=f)
        print(Path("oracle/generated_methods.rs").read_text(),file=f)
        print(Path("oracle/generated.rs").read_text(), Path("oracle/generated_names.rs").read_text(),'}',file=f)


def local_trace(adapted=False):
    test = Path("oracle/local_trace.rs").read_text()
    profile = Path("oracle/overflow.rs").read_text()
    if adapted:
        for old, field in [("template_captures","captures"), ("template_resets","resets"),
                           ("fresh_fallbacks","fallbacks"), ("last_used_template","reused")]:
            assert profile.count(f"meter.{old} = ") == 1
            profile = profile.replace(f"meter.{old} = ", f"meter.meter.{field} = ")
        profile = profile.replace("meter.meter.reused = true", "meter.meter.reused = 1")
        profile=profile.replace("host.next","host.ids[0]").replace(
            "host.pending.keys().copied()", "host.rows.iter().filter(|r|r.live!=0).map(|r|r.id)")
    if adapted:
        test = test.replace("host.next =", "host.ids[0] =")
    with (src/'carrier/local.rs').open("a") as f:
        print('\n#[cfg(test)] mod counter_probe {',profile,'}',file=f)
        print('\n#[cfg(test)] mod harvest_trace {',test,'}',file=f)


def attach_table():
    with (src/"lib.rs").open("a") as f:
        print("mod ibx_names {", Path("oracle/adapter/names.rs").read_text(), "}", file=f)


def name_storage():
    attach_table()
    change("carrier", [
        ("sources: BTreeMap<String, SourceSpec>", "sources: crate::ibx_names::Names<SourceSpec>"),
        ("let mut sources = BTreeMap::new();", "let mut sources = crate::ibx_names::Names::default();"),
        ("            );\n        }\n        let engine =", "            )?;\n        }\n        let engine ="),
        (".sources.keys().cloned()", ".sources.keys().map(str::to_owned)"),
        ("self.sources.keys().map(String::as_str)", "self.sources.keys()")])
    change("carrier/local", [
        ("allowed: BTreeMap<String, (Option<Shape>, Shape)>", "allowed: crate::ibx_names::Names<(Option<Shape>, Shape)>"),
        ("            );\n        }\n        Ok(host)", "            )?;\n        }\n        Ok(host)")])


def meter_increment(event, field):
    # K returns a candidate. Only a transition through MAX produces zero.
    # Apply the package overflow setting before publishing any of its fields.
    return f"""let next = k::ibx_meter(&self.meter,{event},0,0).unwrap();
        if next.{field} == 0 {{ let _ = self.meter.{field} + 1; }}
        self.meter = next;"""


def meter_storage():
    path = src/'lib.rs'
    s = path.read_text()
    a = s.index("    template_resets: u64,")
    b = s.index("    fixed_now_ms:",a)
    s = s[:a]+"    meter: k::IbxMeter,\n"+s[b:]
    a = s.index("            template_resets: 0,")
    b = s.index("            fixed_now_ms:",a)
    s = s[:a]+"            meter: k::IbxMeter::default(),\n"+s[b:]
    path.write_text(s)
    change('lib', [
        ("    last_pumps: u64,",""), ("            last_pumps: 0,",""),
        ("self.template_captures += 1;", meter_increment(1, 'captures')),
        ("self.template_resets += 1;\n            self.last_used_template = true;",
         meter_increment(2, 'resets')),
        ("self.fresh_fallbacks += 1;\n        self.last_used_template = false;",
         meter_increment(3, 'fallbacks')),
        ("self.last_pumps = 0;", "self.meter = k::ibx_meter(&self.meter,4,0,0).unwrap();"),
        ("self.last_pumps = pumps;", "self.meter = k::ibx_meter(&self.meter,5,pumps,0).unwrap();"),
        ("self.last_fuel_spent = vm.fuel_spent();\n            self.last_charged_bytes = vm.heap.charged_bytes();",
         "self.meter = k::ibx_meter(&self.meter,6,vm.fuel_spent(),vm.heap.charged_bytes() as u64).unwrap();"),
        ("self.template_captures\n", "self.meter.captures\n"),
        ("self.template_resets\n", "self.meter.resets\n"),
        ("self.fresh_fallbacks\n", "self.meter.fallbacks\n"),
        ("self.last_used_template\n", "self.meter.reused != 0\n"),
        ("self.last_pumps\n", "self.meter.pumps\n"),
        ("self.last_fuel_spent\n", "self.meter.fuel\n"),
        ("self.last_charged_bytes\n", "self.meter.charged as usize\n")])



def budget_storage():
    # App families and each principal's families have independent K
    # indexes. No delimiter encoding or temporary concatenated key.
    change('capsec', [
        ("app_accounts: BTreeMap<String, BudgetUsage>",
         "app_accounts: crate::ibx_names::Names<BudgetUsage>"),
        ("pkg_accounts: BTreeMap<(String, String), BudgetUsage>",
         "pkg_accounts: crate::ibx_names::Names<crate::ibx_names::Names<BudgetUsage>>"),
        ("app_accounts: BTreeMap::new()", "app_accounts: Default::default()"),
        ("pkg_accounts: BTreeMap::new()", "pkg_accounts: Default::default()"),
        (".get_mut(&(self.principal.clone(), self.family.clone()))",
         ".get_mut(&self.principal).and_then(|group|group.get_mut(&self.family))"),
        (".get(&(principal.to_string(), family.to_string()))",
         ".get(principal).and_then(|group|group.get(family))"),
        (".entry(family.to_string())\n                        .or_default()", ".account(family)"),
        (".entry((principal.to_string(), family.to_string()))\n                            .or_default()",
         ".account(principal).account(family)")])


def event_receivers():
    change('web_events',[
        ('kinds: &[i32], what: &str','group: u32, what: &str'),
        ('&[KIND_TARGET, KIND_SIGNAL], "EventTarget"', '1, "EventTarget"'),
        ('&[KIND_SIGNAL], "AbortSignal"', '2, "AbortSignal"'),
        ('&[KIND_CONTROLLER], "AbortController"', '3, "AbortController"'),
        ('kinds.iter().any(|&kind| f64::from(kind) == k)',
         'crate::k::ibx_receiver(group,k.to_bits()).unwrap()'),
        ('if stored_array_len(vm, list) >= 1_000_000 {',
         '''let size=stored_array_len(vm,list) as u64;
    if crate::k::ibx_registration(size,false,false).unwrap()==0 {'''),
        ('if find_listener(vm, list, &ev_type, vm.root_at(r_a1))?.is_some() {',
         '''let duplicate=find_listener(vm, list, &ev_type, vm.root_at(r_a1))?.is_some();
    if crate::k::ibx_registration(size,true,duplicate).unwrap()==2 {''')])



def intl_bindings():
    p=src/'intl.rs'
    s=p.read_text()
    a=s.index('    vec![',s.index('pub(crate) fn build_intl_callbacks('))
    b=s.index('\n}',a)
    s=s[:a]+'''    slots.iter().enumerate().map(|(i,slot)| {
        (*slot, ibx_intl_entry(&IntlMode::Live(provider),i).1)
    }).collect()'''+s[b:]
    a=s.index('    let names = [',s.index('pub(crate) fn install_intl_globals('))
    b=s.index('    let mut scope',a)
    s=s[:a]+'''    let (names,cbs):(Vec<_>,Vec<_>)=(0..INTL_CAP_COUNT)
        .map(|i|ibx_intl_entry(&mode,i)).unzip();
'''+s[b:]
    a=s.index('    let cbs: [CapCallback; INTL_CAP_COUNT]')
    b=s.index('    for (name, cb)',a)
    p.write_text(s[:a]+s[b:]+Path('oracle/adapter/intl_binding.rs').read_text())


def binding_vectors():
    # Extract the exact static tables from the pinned functions for
    # the private stock fixture. Production consumes only K literals.
    code=(rust_tree()/'js/ibex/src/intl.rs').read_text()
    a=code.index('    let names = [',code.index('fn install_intl_globals('))
    b=code.index('];',a)+2
    host=(rust_tree()/'js/ibex/src/host.rs').read_text()
    c=host.index('    let names = [',host.index('fn install_prelude_globals('))
    d=host.index('];',c)+2
    return host[c:d]+'write_names(&mut f,"host",&names,255);'+code[a:b]+'''
    write_names(&mut f,"intl",&names,255);'''


def prelude_names():
    path=src/'host.rs'
    s=path.read_text()
    a=s.index('    let names = [',s.index('fn install_prelude_globals('))
    b=s.index('    let mut scope',a)
    path.write_text(s[:a]+'''    let probe=matches!(&mode,PreludeMode::Probe(_));
    let names:[String;PRELUDE_CAP_COUNT]=std::array::from_fn(|i|ibx_prelude_name(i,probe));
'''+s[b:])
    change('host', [
        ('names.into_iter().enumerate()', 'names.iter().enumerate()'),
        ('["log", "info", "warn", "error"].iter().enumerate()', 'names[..4].iter().enumerate()'),
        ('atoms.intern("digest")', 'atoms.intern(&names[6])'),
        ('atoms.intern("getRandomValues")', 'atoms.intern(&names[4])'),
        ('atoms.intern("randomUUID")', 'atoms.intern(&names[5])'),
        ("level: &'static str) -> CapCallback", "level: String) -> CapCallback"),
        ('record_console(level, &msg)', 'record_console(&level, &msg)')])


def source_parameters():
    path=src/'carrier.rs'
    s=path.read_text().replace("params: Vec<TypesId>,", "params: crate::k::IbxParams,")
    a=s.index("            let start = row.params.start")
    b=s.index("                .collect::<Result<Vec<_>, _>>()?;",a)
    s=s[:a]+'''            let params = crate::k::ibx_params(row.params.start,row.params.len,
                plan.source_params.len() as u64).unwrap();
            if params.valid == 0 {
                return Err("app.ts source parameters run past the plan table. Rebuild the app.".into());
            }
            let args = plan.source_params[params.begin as usize..params.stop as usize]
                .iter()
                .map(|param| shapes.shape(param.ty))
'''+s[b:]
    path.write_text(s)
    change('wire',[
        ("params: &[TypesId],","params: &crate::k::IbxParams,"),
        ("let arity = u32::try_from(params.len()).map_err(|_| framing())?;", "let arity = params.count;"),
        ("3 => params[index],", "3 => plan.source_params[params.begin as usize + index].ty,"),
        ('format!("pass one plan list with {} arguments", params.len())',
         'format!("pass one plan list with {} arguments", params.count)')])

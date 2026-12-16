"""Poison the result of each binding and build a Rust-return control for every operation."""
import re,shutil

def stage(work,oracle,modules):
    body=(work/'generate_main.rs').read_text()
    body=body.replace('mod providers;', '#[path="providers.rs"] mod provider_cases;').replace('providers::cases()', 'provider_cases::cases()')
    body=body.replace('mod placed;', '#[path="placed.rs"] mod placed_cases;').replace('placed::cases()', 'placed_cases::cases()')
    body=body.replace('fn main(){generate::run()}', 'mod controls;\npub fn run(){controls::run()}')
    body=body.replace('fn read(&self, _: &Path) -> std::io::Result<String> { unreachable!() }',
                      'fn read(&self, _: &Path) -> std::io::Result<String> { std::fs::read_to_string(&self.key) }')
    body=body.replace('fn read_under(_: &Path,_: &Path) -> std::io::Result<String> { unreachable!() }',
                      'fn read_under(_: &Path,p: &Path) -> std::io::Result<String> { std::fs::read_to_string(p) }')
    for f in ('json','files','reader','placed','providers'):
        shutil.copyfile(oracle/f'adapter/{f}.rs',work/f'probe_{f}.rs')
    if work!=oracle: shutil.copyfile(oracle/'controls.rs',work/'controls.rs')
    plan=(oracle/'placed.rs').read_text()
    fixture=plan[plan.index('    let property='):plan.index('    let found=')]
    (work/'probe_plan.rs').write_text('''{use exact_kernel_style::PropId;
        use exact_plan::BindingKind;
    '''+fixture+'''    compare("cli_placed",super::views::placed(&plan),||placed(&plan));
        compare("cli_package_project_16",super::views::placed(&plan),||placed(&plan));}''')
    for old,new in [('file_k','files'),('json_k','json_types'),('reader_k','reader'),('placed_k','placed'),('provider_k','providers')]:
        body+=f'\nuse {old} as {new};'
    body+='\nuse generated_shapes as pkg_types;'
    entries=set()
    callers='\n'.join(p.read_text() for p in (oracle/'adapter').glob('*.rs'))
    callers+='\n'+(oracle/'adapter/install.py').read_text()
    for module in modules:
        code=(work/f'abi/{module}.rs').read_text()
        def intercept(m):
            entry=m[1]
            if entry not in callers: return m[0]
            default={'cli_json_holds':'false','cli_is_json':'false','cli_capture_begin':'1',
                     'cli_placed':'-1','cli_package_project':'-2','cli_declaration_shapes':'-2'}.get(entry,'0')
            if entry in ['cli_package_project','cli_package_query']:
                pattern=r'\.project\(\s*(\d+),' if entry=='cli_package_project' else r'pkg_adapter::(?:query|names)\((\d+),'
                ops=set(re.findall(pattern,callers))
                assert ops
                entries.update(f'{entry}_{v}' for v in ops)
                key='&format!("'+entry+'_{op}")'
            else:
                entries.add(entry)
                key=f'"{entry}"'
            return m[0]+f'\n    if crate::controls::visited({key}) {{return Ok({default});}}'
        code=re.sub(r'pub fn (cli_\w+)\([^{}]*?\{',intercept,code)
        (work/f'probe_abi_{module}.rs').write_text(code)
        body=body.replace('abi/'+module+'.rs','probe_abi_'+module+'.rs')
    (work/'control_lib.rs').write_text(body)
    args=(work/'generate.args').read_text().replace('generate_main.rs\n-o\ngenerate\n','--crate-name\ncontrol_lib\n--crate-type=rlib\ncontrol_lib.rs\n')
    (work/'control.args').write_text(args)
    paths=re.findall(r'(?m)^dependency=.*',args)
    (work/'driver.args').write_text('--edition=2024\n--extern\ncontrol_lib=libcontrol_lib.rlib\n'+'-L\n'+'\n-L\n'.join(paths)+'\ndriver.rs\n-o\nprobe\n')
    return entries

def controls(modules):
    from group_runner import run,evidence,work,oracle
    entries=stage(work,oracle,modules)
    run(2,'compile_control',['rustc','@control.args'])
    def build(entry):
        (work/'driver.rs').write_text('fn main(){unsafe{std::env::set_var("RESTORE","'+entry+'")}; control_lib::run()}')
        run(2,'link_'+(entry or 'normal'),['rustc','@driver.args'])
    build('')
    log=run(2,'binding_probe',['./probe'],POISON='')
    checked=log.splitlines()
    assert checked and set(checked)==entries and len(checked)==len(entries),(checked,entries)
    for entry in checked:
        log=run(2,'poison_'+entry,['./probe'],exits=(101,),POISON=entry)
        assert 'panicked at' in log
    restored=[]
    for entry in checked:
        build(entry)
        log=run(2,'restore_'+entry,['./probe'],exits=(101,),POISON='')
        assert 'missing runtime binding '+entry in log
        restored.append(entry)
    evidence['binding_controls']=dict(entries=checked,poison_refused=len(checked),rust_return_refused=len(restored))

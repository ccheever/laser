from pathlib import Path
import re
def dependencies():
    world=Path('../world')
    files=['escape.lsrk','bytes.lsrk','sets.lsrk','vendor/base/007/fields.lsrk',
        'vendor/base/007/number.lsrk','vendor/base/007/radix.lsrk','vendor/base/007/pull.lsrk',
        'vendor/base/007/json.lsrk','manifest.lsrk','target.lsrk']
    return [world/f for f in files]

def strip_imports(data):
    return re.sub('^from .*import .*','',data,flags=re.M)

def world():
    return '\n'.join(strip_imports(p.read_text()) for p in dependencies())+'\n'

def compile_driver(tree,work,run,serde,deps):
    from jobs import section
    tool=tree/'apple/tool/src/build'
    driver=Path('oracle/generate.rs').read_text()
    def part(file,a,b):
        return section((tool/file).read_text(),a,b)
    source=part('products.rs','let source = root().join(format!("apps/', 'compile_app_from(options, app, &source)')
    driver=driver.replace('    // DIRECTORY', '    pub fn source(app:&str)->PathBuf { '+source+'source }\n    // DIRECTORY')
    jobs=(work/'jobs.rs').read_text()
    session=(work/'session.rs').read_text()
    driver=driver.replace('// PUBLICATION',part('publication.rs','pub(super) fn worlds(', 'pub fn outcome('))
    driver=driver.replace('// CONTACTS',part('world.rs','pub(super) fn contact_surfaces(', 'fn contact_header('))
    driver=driver.replace('// DIRECTORY',part('products.rs','pub fn product_directory(', '/// Compile'))
    driver=driver.replace('// IDENTITY',section(jobs,'let platform =', 'println!("identity'))
    driver=driver.replace('// HEADER',section(session,'if resident.is_none() && selected_inputs.is_some()', 'println!("header'))
    driver+='\n'+section(jobs,'fn fixtures(', 'mod catalogue {')+section(jobs,'struct Engine','fn identity(')
    driver+='\n'+section(jobs,'mod origin_product {','mod origin_product_tests')
    rows=Path("oracle/manifest.cases").read_text().splitlines()
    raw=','.join('b"'+''.join(f'\\x{b:02x}' for b in v.encode())+'" as &[u8]' for v in ['']+rows)
    driver=driver.replace('// CASES','''for s in ['''+raw+'''] {
        let (code,answer)=match expected(s) {Ok(b)=>(0,b),Err(e)=>(1,e.into_bytes())};
        println!("{}\\t{}\\t{}",hex(s),code,hex(&answer));
    }''')
    (work/'generate.rs').write_text(driver)
    run(['rustc','--edition=2021','-O','generate.rs','-L','.','-lstatic=products',
         *[f'-Ldependency={d}' for d in sorted(deps)],'--extern',f'serde_json={serde}'])
    return run(['./generate','0'])

def tests(lit):
    from jobs import test
    s=Path('oracle/manifest.lsrk').read_text()
    for i,row in enumerate(Path('oracle/manifest.tsv').read_text().splitlines()):
        raw,code,out=row.split('\t')
        s+=test('manifest_'+str(i),f'\treturn at_products_json_case(s: {lit(bytes.fromhex(raw))}, bad: {str(code=="1").lower()}, expected: {lit(bytes.fromhex(out))})')
    return s

def generated(run,count):
    output=run(['./generate',str(count)])
    print(output,flush=True)
    result={}
    for row in output.splitlines():
        name,checked,refused=row.split()
        assert int(checked)>=count and 0<=int(refused)<=int(checked)
        result[name]=dict(checked=int(checked),refused=int(refused))
    assert set(result)=={'directory','need_root','source','manifest','identity','fixtures','declaration'}
    return dict(seed='0x67a4f9',command='./generate '+str(count),entries=result)

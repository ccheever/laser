import os, sys, subprocess
from pathlib import Path
root=Path(os.environ['RUST_TREE'])/'js/ts-build'
tmp=Path(os.environ['TMPDIR'])
def extract(file,name):
    text=(root/file).read_text()
    a=text.index("fn "+name+"(")
    return text[a:text.index("\n}",a)+2]+"\n"
body=Path('oracle/env.rs').read_text()
for name in ('define_args_are_mode_specific_sorted_json_literals','public_env_bounds_and_replacement_are_atomic','seeded_public_env_refuses_reserved_bare_process_and_invalid_keys'):
    body+=extract('tests/seeded.rs' if name.startswith('seeded') else 'src/tests.rs',name)
(tmp/'env.rs').write_text('use exact_js_ts_build as reference;\n'+body)
import re
common=body[body.index('use std::sync'):body.index('#[derive(Default)]')]
admit=(root/'src/admit.rs').read_text()
private=admit[admit.index('fn malformed_map'):admit.index('pub fn admit_bundle_with_origins')]
private+=extract('src/lib.rs','node_module_pkg')
cases=''
for name in ['simple_sourcemap','encode_vlq','assert_admit_cost_law','synth_two_origin_bundle','seeded_excess_per_line_admit',
             'seeded_admission_bypass_is_refused','seeded_unmapped_code_between_dependency_lines_stays_strict',
             'seeded_malformed_source_map_refuses','seeded_intl_witnesses_are_references',
             'seeded_origin_attribution_separates_app_and_node_modules','seeded_authored_strings_cannot_spoof_origin_or_intl',
             'seeded_w10_linear_admission_cost_law_and_excess_work_refused',
             'seeded_post_tree_shake_env_branch_admitted_while_bare_process_refused']:
    cases+=extract('tests/seeded.rs',name)
cases+=extract('src/admit_tests.rs','admission_refusal_maps_back_to_source_location_and_hints_dynamic_indexing').replace('super::','')
(tmp/'maps.rs').write_text(common+private+cases+Path('oracle/maps.rs').read_text()+'\nfn main(){map_cases()}\n')
helpers=extract('src/lib.rs','node_module_pkg')+extract('src/lib.rs','sha256_hex')
helpers+=extract('src/check.rs','byte_column')+extract('src/admit.rs','is_intl_member_method')
for name in ['normalize_relative','types_package_name','split_package_specifier','strip_query_and_fragment','is_reserved_top_level']:
    helpers+=extract('src/snapshot.rs',name)
snapshot=(root/'src/snapshot.rs').read_text()
helpers+=snapshot[snapshot.index('const SOURCE_EXTENSIONS'):snapshot.index('fn collect_exports_targets')]
helpers+=Path('oracle/candidates.rs').read_text()
(tmp/'rules.rs').write_text(common[common.index('fn literal'):]+helpers+Path('oracle/rules.rs').read_text())
local=(root/'src/local.rs').read_text()
stage=local[local.index('    let mut text ='):local.index('    fs::write(stage.join(format!')].replace('        fs::write(stage.join(BRIDGE), BRIDGE_TS)?;', '')
stage='fn stage(schema:&ModuleSchema,id:&str,runtime:bool)->String {\n'+stage+'    text\n}\n'
stage+=local[local.index('fn fields('):local.index('// This module lives')]
stage+=local[local.index('const BRIDGE_TS'):local.index('/// Bind a graph')]
stage+='const BROWSER_TS:&str='+local[local.index('r##"'):local.index('"##,')+3]+';\n'
codec=(root/'src/local/bytes.rs').read_text().replace('use exact_module_schema::{FieldDecl, ModuleSchema, TypeRef};','use super::{FieldDecl,ModuleSchema,TypeRef};')
loan=Path('oracle/adapter/schema.rs').read_text().split('        let mut buf =')[0]
loan=loan[:loan.index('    fn generate(')]+'    fn pack(schema:&ModuleSchema)->Self {\n'+loan[loan.index('        let mut view ='):]+'        view\n    }\n}\n'
(tmp/'local.rs').write_text(common[common.index('fn literal'):]+Path('oracle/local.rs').read_text()+loan+stage+'mod bytes {\n'+codec+'\n}\n')
for name in ('flows','direct'):
    (tmp/(name+'.rs')).write_text(common[common.index('fn literal'):]+Path('oracle/'+name+'.rs').read_text())
prefix=Path('oracle/maps.rs').read_text()
prefix=prefix[prefix.index('use exact_js_admit'):prefix.index('fn map_case(')]
(tmp/'exercise.rs').write_text('use std::path::{Path,PathBuf,Component};\n'+prefix+private+helpers[helpers.index('fn sha256_hex'):helpers.index('const SOURCE_EXTENSIONS')]+Path('oracle/exercise.rs').read_text()+'\nuse sha2::{Digest,Sha256};\n')
check=(root/'src/check.rs').read_text()
lib=(root/'src/lib.rs').read_text()
h=check[check.index('const HARNESS'):check.index('pub fn types(')]
h+='fn files(req:Req,work:Work)->(String,String,usize){\n'
h+=check[check.index('    let stem ='):check.index('    let small =')]+'(harness,config.to_string(),first)}\n'
h+='fn bind(bundle:&str)->String{'+local[local.index('    Ok(format!(')+7:local.rindex(')')]+'}\n'
def args(s):
    return s.split('.args([',1)[1].split('])',1)[0]
h+='fn commands()->Vec<Vec<&\'static str>>{vec![vec!['+args(check)+'],vec!["./app.ts",'+args(lib)+'"--define:test","--target=es2020","--outfile=app.bundle.mjs"],vec!['+args(local)+'],vec!["--version"]]}\n'
(tmp/'driver.rs').write_text(common[common.index('fn literal'):]+h+Path('oracle/driver.rs').read_text())
cli=(root/'src/main.rs').read_text()
(tmp/'cli.rs').write_text(common[common.index('fn literal'):]+cli[cli.index('use serde::Deserialize'):cli.index('fn main()')].replace('use std::io;', '')+Path('oracle/cli.rs').read_text())
fmt=admit[admit.index('use oxc_allocator'):admit.index('use serde::Deserialize')]
fmt=fmt.replace('ExportNamedDeclaration, ','').replace('Statement,','')
fmt+=admit[admit.index('fn is_intl_member_method'):admit.index('#[derive(Clone, Debug, PartialEq, Eq)]',admit.index('fn detect_uses_intl'))]
fmt+='fn collapse(src:&str)->String { '+admit[admit.index('        let clause = bundle['):admit.index('        let start = export.range.start')].replace('bundle[export.range.clone()]','src')+'clause }\n'
fmt+='fn site(row:&str)->Option<(&str,u32,u32,&str)>{'+check[check.index('        let Some((site, message))'):check.index('        let Some(resolved) = checker_input')].replace('messages.push(row.to_owned());\n            continue;', 'return None;')+'Some((file,line,col,message))}\n'
(tmp/'format.rs').write_text(common[common.index('fn literal'):]+fmt+Path('oracle/format.rs').read_text())
columns=Path('oracle/adapter/manifest.rs').read_text()
columns=columns[columns.index('struct Columns'):columns.index('pub(super) fn publish')]
diff=lib[lib.index('    let mut expected: BTreeSet'):lib.index('    let raw = fs::read_to_string(stage.join(BUNDLE_FILENAME))')]
(tmp/'manifest.rs').write_text(common[common.index('fn literal'):]+columns+Path('oracle/manifest.rs').read_text()+
    'fn difference(req:Req,out:Out,local:bool)->Result<(),BuildError>{\n'+diff+'Ok(())}\n')

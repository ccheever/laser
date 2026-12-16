"""Install bindings only in an isolated Cargo workspace."""
from pathlib import Path
import os, re, shutil

base=Path(__file__).parent
src=Path('contract/cli/src')
assert (Path('.mf-copy')).exists()
shutil.copyfile(base/'bridge.rs',src/'manifest/bridge.rs')
with (src/'manifest.rs').open('a') as f:
    f.write('\n#[allow(dead_code,unused_imports)]\nmod bridge;\n')

def replace(path,name,body):
    file=src/(path+'.rs')
    text=file.read_text()
    m=re.search(r'(?m)^([ \t]*)(?:pub(?:\(crate\))? )?fn '+name+r'\([^{}]*?\{',text)
    assert m, name
    # Match the end of this item at the declaration's indentation.
    stop=text.index('\n'+m[1]+'}',m.end())
    file.write_text(text[:m.end()]+'\n'+m[1]+'    '+body+text[stop:])

for module,name,adapter in [
    ('activities','live_activities','activities'),
    ('widgets','widgets','widgets'),
    ('watch','watch','watch'),
    ('auth','secret_grant','grant_text'),
    ('auth','auth_required_construct','construct')
]:
    replace('manifest/'+module,name,'super::bridge::'+adapter+'(self)')

for lib in ['entries','grant_text']:
    assert (Path(os.environ['MF_WORK'])/('lib'+lib+'.a')).is_file()
import subprocess
work=Path(os.environ['MF_WORK'])
(work/'binding.rs').write_text('''pub mod bindings {include!("abi/entries.rs");}
pub mod grant {include!("abi/grant_text.rs");}
''')
subprocess.run(['rustc','--crate-name','manifest_k','--edition=2024','--crate-type=rlib',
                'binding.rs','-O','-Lnative=.','-lstatic=entries','-lstatic=grant_text'],cwd=work,check=True)
replace('manifest/auth','auth','super::bridge::auth(self)')
replace('manifest/auth','web_auth','super::bridge::web(json)')
replace('manifest/auth','web_account_refusal','super::bridge::web_refusal(json)')
for name,body in {
    'rust_mode':'Ok(bridge::static_word(&bridge::request(if development {8} else {7}, &self.json,platform,"",None)?))',
    'placement':'bridge::placement(self,language,platform)',
    'host':'bridge::request(10,&self.json,platform,"",None).unwrap().as_object().unwrap().clone()',
    'painter':'let v=bridge::request(13,&self.json,platform,"",None)?; Ok((!v.is_null()).then(||bridge::static_word(&v)))',
    'windows_window':'Ok(bridge::text(&bridge::request(14,&self.json,"","",None)?))',
    'keys':'bridge::request(15,&self.json,"","",None)',
    'channel':'bridge::channel(self)',
    'appdrop_origin':'Ok(bridge::text(&bridge::request(17,&self.json,"","",Some("EXACT_APPDROP_ORIGIN"))?))',
    'activate':'bridge::text(&bridge::request(18,&self.json,"","",None).unwrap())',
    'store':'bridge::text(&bridge::request(19,&self.json,platform,"",None).unwrap())',
}.items():
    replace('manifest',name,body)
replace('manifest/widgets','json','super::bridge::configuration_json(self)')
replace('manifest','version','bridge::borrowed(self,11,"")')
replace('manifest','build_number','bridge::borrowed(self,12,platform)')
replace('manifest','inspect_bytes','bridge::inspect_bytes(app_dir,path,input)')
replace('manifest','inspect_in','bridge::inspect_in(app_dir,policy)')
replace('manifest','generated_matches','!manifest_k::bindings::cli_manifest_generated_stale(authored.unwrap_or_default(),record.unwrap_or_default(),authored.is_some(),true).unwrap()')

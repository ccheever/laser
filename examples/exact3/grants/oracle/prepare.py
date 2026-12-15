"""Create the instrumented input collector in scratch. No reference edits."""
import os,pathlib,shutil
root=pathlib.Path(os.environ["RUST_TREE"])
source=root/"grants/src"
work=pathlib.Path(os.environ["GR_WORK"])/"oracle"
work.mkdir(exist_ok=True)
shutil.copy("oracle/unicode.inc",work/"unicode.rs")
for p in pathlib.Path("oracle").glob("*.rs"):
    shutil.copy(p,work/p.name)
for name in ("Cargo.toml","Cargo.lock"):
    shutil.copy("oracle/"+name,work/name)
manifest=work/'Cargo.toml'
import json
manifest.write_text(manifest.read_text().replace('"@GRANTS@"',json.dumps(str(root/'grants'))))
for p in source.glob("*.rs"):
    text=p.read_text()
    def hook(signature,stmt):
        global text
        off=text.index("{",text.index(signature))+1
        text=text[:off]+"\n"+stmt+"\n"+text[off:]
    if p.name=="lib.rs":
        text+='\nmod harvest;\n'
        hook('pub fn parse(spec:', 'harvest::parse(spec);')
        for name,tag in [('readable_env',5),('kept_secrets',7),('kv_scopes',8)]:
            hook('pub fn '+name+'(',f'harvest::projection(self,{tag});')
        hook('pub fn permits(', 'harvest::permit(self,operation);')
        hook('pub fn new(path:', 'harvest::path(path);')
        hook('pub fn covers(', 'harvest::cover(self,path);')
        hook('pub fn origin_of(', 'harvest::origin(url);')
        hook('pub fn valid_name(', 'harvest::name(name);')
        # The callback is invoked once, in reference order.
        text=text.replace('let real = resolve(&spelt);','let real = resolve(&spelt); harvest::mapping(&spelt,&real);')
    if p.name=="windows_path.rs":
        hook('pub fn validate_component(', 'crate::harvest::component(value);')
        hook('pub fn parse(', 'crate::harvest::windows(path, normalize);')
    if p.name=="sha256.rs":
        hook('pub fn sha256(', 'crate::harvest::digest(data);')
    if p.name=="local.rs":
        hook('pub fn is_local_network(', 'crate::harvest::host(host,loopback);')
        hook('pub fn is_service_type(', 'crate::harvest::service(kind);')
    if p.name=="process.rs":
        hook('pub fn parse(', 'crate::harvest::spawn(target);')
        hook('pub fn admits(', 'crate::harvest::admit(self,program);')
        hook('pub fn validate(', 'crate::harvest::validate(line);')
        hook('pub fn is_process_line(', 'crate::harvest::line(line);')
        for name in ('spawns','login_variables','held_secrets','named_twice','admitting'):
            hook('pub fn '+name,'crate::harvest::process(spec,'+('program' if name=='admitting' else '""')+');')
    if p.name=="presence.rs":
        hook('pub fn line_presence(', 'crate::harvest::presence_line(line);')
        hook('pub fn presence_words(', 'crate::harvest::presence(words);')
    if p.name=="subsumes.rs":
        hook('fn host_strictly_under(', 'crate::harvest::under(host,suffix);')
        hook('pub fn grant_set_subsumes(', 'crate::harvest::sub(wider,narrower);')
        hook('pub fn grant_subsumes(', 'crate::harvest::single(wider,narrower);')
        hook('pub fn set_subsumes_grant(', 'crate::harvest::one(wider,narrower);')
    if p.name=="policy.rs":
        hook('pub fn parse_json(', 'crate::harvest::policy(input);')
        hook('pub fn resolve(', 'crate::harvest::graph(self,graph);')
        hook('pub fn diff_resolved(', 'crate::harvest::diff(before,after);')
        hook('pub fn validate_ota_ceiling(', 'crate::harvest::ota(store_ceiling,ota_policy);')
        hook('pub fn verify_module_load(', 'crate::harvest::load(self,ibc_bytes,policy);')
        hook('pub fn allows_capability_binding(', 'crate::harvest::binding(self,principal,cap_spec);')
    (work/p.name).write_text(text)

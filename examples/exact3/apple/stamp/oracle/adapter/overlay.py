"""Only edit an isolated copy. Tests and dependent sources are copied byte for byte."""
import shutil, os, subprocess, sys
from pathlib import Path

here=Path(__file__).resolve().parent
work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'ast_work'
dest=work/'overlay'
src=Path(os.environ['RUST_TREE']).resolve()
if dest.exists():
    shutil.rmtree(dest)
shutil.copytree(src,dest,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
stamp=dest/'apple/stamp'
# Keep the generated unsafe bindings outside the forbid(unsafe_code) crate.
bindings=dest/'apple/stamp-abi'
bindings.mkdir()
(bindings/'Cargo.toml').write_text('''[package]
name = "ast"
version = "0.1.0"
edition = "2021"
[lib]
path = "ast.rs"
''')
shutil.copyfile(work/'watched.rs',bindings/'ast.rs')
(bindings/'build.rs').write_text('''fn main() {
    println!("cargo:rustc-link-search=native={}", std::env::var("AST_LINK").unwrap());
    println!("cargo:rustc-link-lib=static=ast");
}
''')
p=stamp/'Cargo.toml'
p.write_text(p.read_text().split('[build-dependencies]')[0]+'\n[dependencies.ast]\npath = "../stamp-abi"\n')
p=dest/'Cargo.lock'
lock=p.read_text()
i=lock.index('dependencies = [',lock.index('name = "exact-apple-stamp"'))+len('dependencies = [')
p.write_text(lock[:i]+'\n "ast",'+lock[i:]+'\n[[package]]\nname = "ast"\nversion = "0.1.0"\n')
p=stamp/'src/lib.rs'
p.write_text(p.read_text()+'\nextern crate ast;\n')
p=stamp/'src/manifest_impact.rs'
prefix=p.read_text().split('include!')[0].replace(', Serialize, Deserialize)]',')]')
prefix=prefix.replace('#[serde(rename_all = "kebab-case")]','')
subprocess.run(['rustc','--edition=2021',here/'constants.rs','--extern',f'ast={work}/libast.rlib','-o',work/'constants'],check=True)
constants=subprocess.check_output([work/'constants'],text=True)
p.write_text(prefix+constants+(here/p.name).read_text())
(stamp/'build.rs').unlink()

# Replace only the named functions of partial rows. Any remaining body stays Rust.
def cut(text,start,end,body=''):
    a=text.index(start)
    b=text.index(end,a+len(start))
    return text[:a]+body+text[b:]

def adapt(name, transform):
    p=stamp/'src'/f'{name}.rs'
    s=transform(p.read_text())
    adapter=here/p.name
    if adapter.exists():
        s+='\n'+adapter.read_text()
    p.write_text(s)

def host(s):
    s=cut(s,'    pub fn for_admitted_mask','    /// Check that this host contract')
    s=cut(s,'pub fn current_kernel_schema_digest','pub fn sha256_hex')
    s=cut(s,'impl SdkMetadata {','#[derive(')
    s=cut(s,'    pub fn supports_surface','}\n\npub fn parse_style_column(raw:')
    s=s.replace('self.core_digest == expected_core','crate::ast::ast_matches(self.core_digest.as_bytes(),exact_plan::FORMAT_DIGEST).unwrap()')
    s=s.replace('self.optional_table_digests.get(name).map(String::as_str) == Some(want.as_str())','crate::ast::ast_matches(self.optional_table_digests.get(name).map(String::as_bytes).unwrap_or_default(),digest).unwrap()')
    s=cut(s,'        let (id, engine, admission) = match sdk','        Self {','''        let field=|id|host_text(sdk,id);
        let id=field(7);
        let digest=field(9);
        let admission=(!digest.is_empty()).then_some(digest);
''')
    for old,new in [('id: id.into(),','id: id.clone(),'),('engine: engine.into(),','engine: field(8),'),('format!("apple/{id}/Hello.app")','field(10)'),('"Hello".into()','field(11)'),('"web".into()','field(12)'),('"development".into()','field(13)'),('"0".repeat(40)','field(14)'),('"0".repeat(64)','field(15)')]:
        s=s.replace(old,new)

    s=s.replace('use sha2::{Digest, Sha256};','')
    s=cut(s,'pub fn sha256_hex','pub fn empty_surface_set')
    s=cut(s,'pub fn parse_style_column(raw:', '#[derive(')
    s=cut(s,'    pub fn validate_schema_and_abi','    pub fn load_and_verify')
    s=cut(s,'        let admitted = u128','            return Err(StampError::new(\n                "stamp.abi-mismatch",\n                format!(\n                    "host does', '''        let mask = plan.populated_tables_mask();
        let missing = crate::ast::ast_admit(self.admitted_tables_mask.as_bytes(),mask as u64,(mask>>64) as u64).unwrap();
        if missing == -2 {
            return Err(StampError::new("stamp.abi-mismatch",format!("invalid admitted_tables_mask {:?}",self.admitted_tables_mask)));
        }
        if missing>=0 {
            let tid=missing as u8;
''')
    return cut(s,'        let mut unpinned_host_pack','        let template = manifest.select_template','''        let core_commit=expected_commit.unwrap_or_default();
        let unpinned_host_pack=match crate::ast::ast_commit(manifest.commit.as_bytes(), core_commit.as_bytes(), expected_commit.is_some(),allow_unpinned_host_pack).unwrap(){
            0=>false,
            1=>true,
            _=>return Err(StampError::new("stamp.commit-mismatch",format!("host pack commit `{}` != core `{core_commit}`; pass --allow-unpinned-host-pack to override",manifest.commit))),
        };
''')

def plist(s):
    s=cut(s,'use std::fmt::Write','pub fn xml_escape')
    s=cut(s,'pub fn derive_plan_grants','#[derive(Clone, Copy, Default)]')
    s=cut(s,'pub fn xml_escape','pub fn validate_bundle_id')
    s=cut(s,'    let labels:', '    if ok {','    let ok=crate::ast::ast_id(id.as_bytes()).unwrap();\n')
    s=cut(s,'    let parts:', '    if ok {','    let ok=crate::ast::ast_version(raw.as_bytes()).unwrap();\n')
    s=cut(s,'/// Resolve the same', '#[derive(')
    s=cut(s,'fn phone_orientations','impl PlistOptions')
    s=cut(s,'        self.orientations = phone_', '        self.with_app_names', '''        let word=manifest.json["orientation"].as_str().unwrap_or_default();
        let mask=crate::ast::ast_preferences(word.as_bytes()).unwrap();
        self.orientations=ALL_ORIENTATIONS.iter().enumerate().filter(|(i,_)| mask&(1<<i)!=0).map(|(_,s)|s.to_string()).collect();
''')
    s=cut(s,'struct XmlPlist', '#[derive(')
    s=cut(s,'pub fn render_entitlements_plist','/// Discover bundled')
    s=cut(s,'        let lower = raw.', '            continue;', '''        if !crate::ast::ast_fonts(raw.as_bytes(),false).unwrap() {
''')
    s=cut(s,'                let name = entry.file_name();','                    if let Ok(rel)', '                {\n')
    s=s.replace('exact_plan::is_portable_asset_path(&portable)','crate::ast::ast_fonts(portable.as_bytes(),true).unwrap()')
    return cut(s,'fn parse_ver','fn apple_category')

def common(s):
    s=s.replace('write!(f, "{}: {}", self.code, self.message)','''let mut d=vec![0;self.code.len()+self.message.len()+2];
        let n=crate::ast::ast_error(self.code.as_bytes(),self.message.as_bytes(),&mut d).unwrap();
        f.write_str(std::str::from_utf8(&d[..n as usize]).unwrap())''')

    s=cut(s,'        match raw.to_ascii_lowercase()', '                "stamp.unknown-sdk",','''        let folded=raw.to_ascii_lowercase();
        let other=&folded;
        match crate::ast::ast_sdk(raw.as_bytes()).unwrap(){
            1=>Ok(Self::Device),
            2=>Ok(Self::Simulator),
            _=>Err(StampError::new(
''')
    for i,word in enumerate(['device','simulator','ios-dev-host','ios-sim-host','aarch64-apple-ios','aarch64-apple-ios-sim','development','release']):
        s=s.replace(f'=> "{word}",',f'=> AST_LABELS[{i}],')
    s=s.replace('event: "build.step",','event: AST_LABELS[8],')
    for done in [False,True]:
        phase='Done' if done else 'Start'
        a=s.index('        Self {',s.index('    pub fn '+phase.lower()+'('))
        s=s[:a]+'        let flags=crate::ast::ast_event('+str(done).lower()+').unwrap();\n'+s[a:]
        s=s.replace('phase: StepPhase::'+phase+',','phase: if flags&1!=0 {StepPhase::Done} else {StepPhase::Start},')
    return s.replace('status: Some(status),','status: (flags&2!=0).then_some(status),').replace('elapsed_ms: Some(elapsed_ms),','elapsed_ms: (flags&4!=0).then_some(elapsed_ms),')+'\nmod wire;\nuse manifest_impact::AST_LABELS;\n'
adapt('lib',common)
adapt('gesture',lambda s:'')
adapt('plist',plist)
adapt('host_manifest',host)
(stamp/'src/wire.rs').write_text((here/'wire.rs').read_text().replace('exact_apple_stamp::','crate::'))

def classify(s):
    s=s.replace('use crate::manifest_impact::{self, ManifestImpact};','')
    s=s.replace('flavor == Flavor::Development && reasons.is_empty()', 'crate::ast::ast_classify(flavor==Flavor::Development,reasons.len().try_into().unwrap()).unwrap()')
    s=cut(s,'fn classify_manifest(', 'fn classify_plan(')
    s=cut(s,'fn vector_descendants(', 'pub fn has_heading(')
    s=s.replace('b.kind == BindingKind::Prop && u32::from(b.id) == exact_scene::UIKIT_HEADING_PROPERTY','crate::ast::ast_heading(b.kind as u32, b.id.into()).unwrap()')
    s=cut(s,'    let carried = carried', '    (name, carried)', '''    let carried=crate::ast::ast_carried(id,glyph_conflict,
        trim_label(plan,site),carried,crate::gesture::presentation_style(plan,binding,gesture),
        exact_core_plan::presentation::scale_origin(plan,&node,binding),exact_scene::uikit_style(id).is_some_and(|r|r.1),
        native_row_default(plan,&node,binding,glyph_conflict),exact_core_plan::plain_text_style(plan,&node,binding)==Some(true),
        exact_core_plan::selectable_group(plan,site,binding),exact_core_plan::selection_binding(plan,binding),
        exact_core_plan::selectable_text::<{u32::MAX}>(plan,site),exact_core_plan::visibility::carried(plan,&node,binding),
        heading_only,has_heading(plan,&node)).unwrap();
''')
    return s[:s.index('/// UILabel wraps')]
adapt('classify',classify)

def fs(s):
    s=cut(s,'/// Validates','/// Reads a regular')
    s=s.replace('if meta.file_type().is_symlink() {','let action=crate::ast::ast_read(meta.file_type().is_symlink(),meta.is_file()).unwrap();\n    if action==1 {',1)
    s=s.replace('if !meta.is_file() {','if action==2 {',1)
    s=s.replace('if fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink()) {','let mode=crate::ast::ast_write(fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink()),executable).unwrap();\n    if mode==0 {')
    s=s.replace('let mode = if executable { 0o755 } else { 0o644 };','')
    s=s.replace('if forbid_code_signature && name == "_CodeSignature" {','if crate::ast::ast_copy(name.as_encoded_bytes(),forbid_code_signature,false,false,false).unwrap()==1 {')
    s=s.replace('if ft.is_symlink() {','let action=crate::ast::ast_copy(name.as_encoded_bytes(),false,ft.is_symlink(),ft.is_dir(),ft.is_file()).unwrap();\n        if action==2 {')
    s=s.replace('if ft.is_dir() {','if action==3 {').replace('else if ft.is_file() {','else if action==4 {')
    return s.replace('files.iter().map(|(_, n)| *n).sum()', 'crate::ast::ast_sizes(&files.iter().map(|(_,n)|*n).collect::<Vec<_>>()).unwrap()')
adapt('fs_confined',fs)
adapt('vectors',lambda s:'')

def publication(s):
    s=s.replace('Err(e) if e.kind() == std::io::ErrorKind::NotFound => RenameFlags::NOREPLACE,','Err(e) if crate::ast::ast_publish(e.kind()==std::io::ErrorKind::NotFound,false,false).unwrap()==1 => RenameFlags::NOREPLACE,')
    s=s.replace('Ok(meta) if meta.is_dir() =>','Ok(meta) if crate::ast::ast_publish(false,meta.is_dir(),true).unwrap()==2 =>')
    s=s.replace('if entries.next().transpose().map_err(io)?.is_some() {','if crate::ast::ast_publish(false,true,entries.next().transpose().map_err(io)?.is_none()).unwrap()==3 {')
    s=cut(s,'                    if previous.bundle.extension()', '                        return Err(io(','''                    if !crate::ast::ast_prior(bundle.as_encoded_bytes(),out.join(bundle).join("exact-cohort.json").is_file()).unwrap() {
''')
    return cut(s,'                        if name != bundle', '                            return Err(io(format!', '''                        if !crate::ast::ast_owned(name.as_encoded_bytes(),bundle.as_encoded_bytes()).unwrap(){
''')
adapt('publication',publication)

def stamp_flow(s):
    s=s.replace('    if let Some(sign) = signer {',"""    let mut next=crate::ast::ast_step(4,true,signer.is_some()).unwrap();
    if next==5 {
        let sign=signer.unwrap();""")
    s=s.replace('        sign(&bundle_path, &entitlements_path)?;',"""        let result=sign(&bundle_path,&entitlements_path);
        next=crate::ast::ast_step(next,result.is_ok(),true).unwrap();
        if next==10 {
            drop(output);
            return Err(result.unwrap_err());
        }""")
    s=s.replace('    let executable_path = bundle_path.join(&verified.template.executable_name);\n    let executable_bytes', '    assert_eq!(next,6);\n    let executable_path = bundle_path.join(&verified.template.executable_name);\n    let executable_bytes')
    s=s.replace('    output.publish(req.out_dir)?;',"""    if crate::ast::ast_step(next,true,signer.is_some()).unwrap()!=7 {
        return Err(StampError::new("stamp.publication","invalid request"));
    }
    output.publish(req.out_dir)?;""")

    s=s.replace('let vector_data = if has_svg {','let mode=crate::ast::ast_vector_mode(has_svg,verified.template.engine.as_bytes()).unwrap();\n    let vector_data = if mode==2 {')
    s=s.replace('} else if verified.template.engine == "interim" {','} else if mode==1 {')
    s=s.replace('if !src.to_ascii_lowercase().ends_with(".png") {','if !crate::ast::ast_png(src.as_bytes()).unwrap() {')
    s=s.replace('if signer.is_some() && executable_bytes > verified.template.host_bytes {','let charge=crate::ast::ast_charge(signer.is_some(),executable_bytes,verified.template.host_bytes).unwrap();\n    if charge!=0 {')
    s=s.replace('executable_bytes - verified.template.host_bytes,','charge,')
    return s
adapt('stamp',stamp_flow)

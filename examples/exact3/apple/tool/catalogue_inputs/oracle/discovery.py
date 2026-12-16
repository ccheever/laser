"""Connect only the producer loan and resolver in the private Rust copy."""
from pathlib import Path

def replace(text, old, new):
    assert text.count(old)==1,(old,text.count(old))
    return text.replace(old,new)

def catalogue(text):
    start=text.index('        let packages = recipes',text.index('    fn load_recipes('))
    end=text.index('        let mut hash = Sha256::new();',start)
    text=text[:start]+'''        let batch=inputs::Batch::encode(&recipes,true)?;
        drop(recipes);
        let inputs=inputs::Inputs::load(names(simulator).1,&batch,read)?;
'''+text[end:]
    for name in ('snapshot','wrapper','loader'):
        access=f'inputs.{name}.'
        assert text.count(access)==(2 if name=='snapshot' else 1)
        text=text.replace(access,f'inputs.published_{name}().')
    # Both paths keep the producer's own PathBuf construction. Only the
    # catalogue batch can lend the three already resolved argument spans.
    text=replace(text,"""    let package = package(args)?.replace('-', "_");
    let target = recipe_target(args)?;
    Ok(archive_directory(workspace, args)?""","""    archive_from_parts(workspace,package(args)?,recipe_target(args)?,flag(args,"--target-dir"))
}

fn archive_from_parts(workspace:&Path,package:&str,target:&str,directory:Option<&str>)->Result<PathBuf>{
    let package=package.replace('-', "_");
    Ok(workspace.join(directory.ok_or("archive recipe lacks its directory")?)""")
    return replace(text,'''        let entries = recipes
            .into_iter()
            .map(|args| {
                let archive = archive_path(&root(), &args)?;
                let key = inputs.key(package(&args)?, recipe_target(&args)?, &args);''','''        let entries = (0..batch.len())
            .map(|i| {
                let args=batch.command(i);
                let package=batch.field(i,0).unwrap();
                let target=batch.field(i,1).unwrap();
                let archive=archive_from_parts(&root(),package,target,batch.field(i,2))?;
                let key=inputs.key(package,target,&args);''')

def inputs(text):
    text=replace(text,'    common: Hash,','    job: [ci::AtInputs;1],\n    digests: [Hash;2],')
    text=replace(text,'    host_library_directory: Option<PathBuf>,','    host_directories: Vec<PathBuf>,')
    text=replace(text,'        let mut inputs = Self::default();','''        let mut inputs = Self::default();
        inputs.job=Discovery::open(None).rows;''')
    start=text.index('    pub(super) fn load(')
    end=text.index('        read: impl',text.index('    fn load_from(',start))
    text=text[:start]+'''    fn load_batch(
        workspace: &Path,
        sdk: &str,
        packages: &[&str],
        targets: &[&str],
        batch: &Batch,
'''+text[end:]
    text=replace(text,'''        let read_file = |path: &Path| {
            watch(path)?;
            read(path)
        };''','''        let read_file=|path:&Path|read_input(&snapshot,path,false,&read)
            .map(|answer|answer.expect("required read returned absent"));
        let read_source=|path:&Path|read_input(&snapshot,path,true,&read);''')
    text=replace(text,'            mut bypass,','            bypass,')
    text=replace(text,'        let representative = recipes.first().ok_or("Apple catalogue has no recipes")?;', '''        let mut discovery=Discovery::open(bypass);
        let mut commands=(0..batch.len()).map(|i|batch.command(i));
        let representative=commands.next().ok_or("Apple catalogue has no recipes")?;''')
    text=replace(text,'let configs = resolution(representative);','let configs = resolution(&representative);')
    text=replace(text,'        bypass = bypass.or_else(|| recipes.iter().find_map(|recipe| recipe_bypass(recipe)));','''        if !discovery.bypassed() {
            if let Some(reason)=(0..batch.len()).find_map(|i|recipe_bypass(&batch.command(i))) {
                discovery.refuse(reason);
            }
        }''')
    text=replace(text,'recipes.iter().any(|recipe| resolution(recipe) != configs)','commands.any(|recipe| resolution(&recipe) != configs)')
    text=replace(text,'let metadata = resolve(representative, &loader)?;', 'let metadata = resolve(&representative, &loader)?;')
    for reason in ['unkeyed recipe Cargo configuration','Cargo manifest absent from resolution snapshot',
                   'Cargo dependency or target outside the workspace','Cargo dependency or target absent from keyed sources']:
        text=replace(text,f'bypass = bypass.or(Some("{reason}"));', f'discovery.refuse("{reason}");')
    text=replace(text,'''        if bypass.is_some() {
            return Ok(Self {
                common,''','''        if discovery.bypassed() {
            let (job,bypass)=discovery.seal(false)?;
            return Ok(Self {
                job, digests:[common,[0;32]],''')
    text=replace(text,'host_library_directory: None,','host_directories: Vec::new(),')
    text=replace(text,'&listing.1, &read_file, &covered','&listing.1, &read_source, &covered')
    text=replace(text,'''        Ok(Self {
            common: hash.finalize().into(),''','''        let (job,bypass)=discovery.seal(true)?;
        Ok(Self {
            job, digests:[common,hash.finalize()],''')
    text=replace(text,'host_library_directory: Some(host_library_directory),','host_directories: vec![host_library_directory],')
    text=replace(text,'''            .host_library_directory
            .iter()''','''            .host_directories
            .get(self.job[0].host_library_directory as usize)
            .into_iter()''')
    start=text.index('fn hash_sources(')
    end=text.index('fn external_sources(',start)
    body=replace(text[start:end],'-> io::Result<Vec<u8>>','-> io::Result<Option<Vec<u8>>>')
    body=replace(body,'            Ok(bytes) => {','            Ok(Some(bytes)) => {')
    body=replace(body,'Err(error) if error.kind() == std::io::ErrorKind::NotFound =>','Ok(None) =>')
    return text[:start]+body+text[end:]+'\n'+Path('oracle/adapter/discovery.rs').read_text()

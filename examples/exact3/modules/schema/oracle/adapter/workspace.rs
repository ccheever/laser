// Resolver-facing calls retain the K bytes throughout discovery, imports,
// source selection and validation. Only public Rust value returns use Take.
impl Workspace {
    fn read(app: &Path, id: &str) -> Result<(k::Lease, Vec<PathBuf>), String> {
        Self::leased(app, id, &Target::ALL)
    }

    fn leased(app: &Path, id: &str, targets: &[Target]) -> Result<(k::Lease, Vec<PathBuf>), String> {
        let app = app.canonicalize().map_err(|e| e.to_string())?;
        let manifest = manifest_completion(&app)?;
        let mut nodes: Vec<k::Lease> = Vec::new();
        let mut consulted = Vec::new();
        let unit = loop {
            let result = k::call(|s,dst| {
                let mut work = vec![0;dst.len()];
                let mut cache = vec![0;dst.len()];
                k::ms_interface(s,&mut work,&mut cache,dst)
            }, &(app.to_str().ok_or("app path is not UTF-8")?,id,k::rows::Raw(&manifest),&nodes).ms_bytes());
            match result {
                Ok(value) => break k::lease(42,&value),
                Err(request) if request.starts_with("read:") => {
                    let args = k::fields(&request[5..]);
                    let dir = child(&child(&app,"modules")?,slug(&args[0])?)?;
                    let file = child(&dir,"module.contract")?;
                    assert_eq!(file,Path::new(&args[1]));
                    let text = fs::read_to_string(&file).map_err(|e|format!("{}: {e}",file.display()))?;
                    let node = parse::read(&text,&args[0]).map_err(|e|format!("{}: {e}",file.display()))?;
                    consulted.push(args[1].clone());
                    nodes.push(node);
                }
                Err(e) => return Err(e),
            }
        };
        let root = app.join("modules").join(slug(id)?);
        let unit = add_sources(&root,targets,&unit,&mut consulted)?;
        let errors = k::call(k::ms_module_schema_validate,&unit.0)?;
        if !errors.is_empty() {
            return Err(format!("{}: {}",root.join("module.contract").display(),crate::schema_errors(&errors)[0]));
        }
        let paths = k::call(k::ms_inputs,&consulted.ms_bytes())?;
        Ok((unit,k::fields(&paths).into_iter().map(PathBuf::from).collect()))
    }

    fn read_inputs(app: &Path, id: &str, targets: &[Target]) -> Result<(Interface, Vec<PathBuf>), String> {
        let (unit,paths) = Self::leased(app,id,targets)?;
        let (schema,origins,defaults): (ModuleSchema,Vec<(String,String)>,parse::Defaults) = unit.unpack();
        let defaults = defaults.into_iter().map(|(k,v)|(k,v.into_iter().map(|(p,value)|
            (p,k::materialize(48,&value))).collect())).collect();
        Ok((Interface{schema,origins:origins.into_iter().collect(),defaults},paths))
    }
}

fn at_catalogue_label_bytes(role: u32, simulator: bool, root: &Path, key: &str) -> Vec<u8> {
    let base = root.as_os_str().as_encoded_bytes();
    let mut buf = vec![0; base.len() + key.len() + 96];
    let n = crate::at_bridge::at_catalogue_label(role, simulator, base, key.as_bytes(), &mut buf).unwrap();
    assert!(n > 0 && n as usize <= buf.len());
    buf.truncate(n as usize);
    buf
}

fn at_catalogue_label_string(role: u32, simulator: bool) -> String {
    String::from_utf8(at_catalogue_label_bytes(role, simulator, Path::new(""), "")).unwrap()
}

fn directory(simulator: bool, key: &str) -> PathBuf {
    use std::os::unix::ffi::OsStringExt;
    std::ffi::OsString::from_vec(at_catalogue_label_bytes(5, simulator, &root(), key)).into()
}

impl Catalogue {
    fn load_recipes(
        simulator: bool,
        recipes: Vec<Vec<String>>,
        read: impl Fn(&Path) -> std::io::Result<Vec<u8>>,
    ) -> Result<Self> {
        use crate::at_bridge as k;
        let mut raw = Vec::new();
        let mut cuts = Vec::new();
        let mut counts = Vec::new();
        for recipe in &recipes {
            let (data, offsets) = at_compile_words(recipe);
            raw.extend(data);
            cuts.extend(offsets);
            counts.push(u32::try_from(recipe.len()).unwrap());
        }
        let n = recipes.len();
        let mut commands = vec![k::AtRecipeRange::default(); n];
        let mut args = vec![k::AtSpan::default(); cuts.len() - n];
        let mut fields = vec![k::AtSpan::default(); n * 5];
        let mut bytes = vec![0; raw.len()];
        let mut sizes = [0; 2];
        let mut index = [0];
        let mut phase = 0;
        let mut selection = 0;
        let mut load = Some(read);
        let mut inputs = None;
        let mut archive = None;
        let mut entries = Vec::with_capacity(n);
        let mut recipes = recipes;
        let mut digest = [0; 64];
        loop {
            let next = k::at_catalogue_load_step(phase, selection, n as u32, &mut index).unwrap();
            phase = next;
            let i = index[0] as usize;
            let word = |span: &k::AtSpan| {
                let start = span.start as usize;
                std::str::from_utf8(&bytes[start..start + span.length as usize]).unwrap()
            };
            match next {
                1 => {
                    selection = k::at_catalogue_batch(&raw, &cuts, &counts, true, &mut commands,
                        &mut args, &mut fields, &mut bytes, &mut sizes).unwrap();
                }
                2 => {
                    let split = 3 * n + sizes[0] as usize;
                    let packages = fields[3 * n..split].iter().map(word).collect();
                    let targets = fields[split..split + sizes[1] as usize].iter().map(word).collect();
                    inputs = Some(inputs::Inputs::load(&at_catalogue_label_string(2, simulator), &packages,
                        &targets, &recipes, load.take().unwrap())?);
                }
                3 => {
                    let (data, offsets) = at_compile_words(&recipes[i]);
                    archive = Some(at_compile_path(&root(), &data, &offsets, false)?);
                }
                4 => {
                    let args = std::mem::take(&mut recipes[i]);
                    let key = inputs.as_ref().unwrap().key(word(&fields[i * 3]), word(&fields[i * 3 + 1]), &args);
                    entries.push(Entry { args, archive: archive.take().unwrap(), key });
                }
                5 => {
                    let mut data = Vec::new();
                    let mut offsets = vec![0];
                    for e in &entries {
                        data.extend_from_slice(e.key.as_bytes());
                        offsets.push(u32::try_from(data.len()).unwrap());
                    }
                    assert_eq!(k::at_catalogue_entries_digest(&data, &offsets, &mut digest).unwrap(), 64);
                }
                6 => {
                    let key = std::str::from_utf8(&digest).unwrap().to_owned();
                    return Ok(Self {
                        entries,
                        directory: directory(simulator, &key),
                        key,
                        scratch: at_catalogue_label_string(4, simulator).into(),
                        inputs: inputs.unwrap(),
                    });
                }
                7 | 8 => return Err(at_catalogue_label_string(next - 1, simulator).into()),
                _ => panic!("invalid catalogue load response"),
            }
        }
    }
}

pub(super) fn export(
    builder: &Path, dir: &Path, selected: &SelectedPlan, links: &str, archive: &Path,
) -> Result<(), String> {
    transfer(builder, dir, selected, links, archive, dir, false).map(drop)
}

pub(super) fn import(
    builder: &Path, dir: &Path, selected: &SelectedPlan, links: &str, stage: &Path,
) -> Result<PathBuf, String> {
    transfer(builder, dir, selected, links, &dir.join("host.a"), stage, true)
}

fn transfer(
    builder: &Path, dir: &Path, selected: &SelectedPlan, links: &str,
    archive: &Path, destination: &Path, importing: bool,
) -> Result<PathBuf, String> {
    use crate::adapter::{k, render};
    let copy = destination.join("host.a");
    let path = dir.join("host.json");
    let mut manifest = Vec::new();
    let mut data = Vec::new();
    let mut slots = [0; 7];
    let mut actual = None;
    let mut request = 0;
    let mut reply: Result<(), String> = Ok(());
    loop {
        request = k::mac_pack_step(importing, request, reply.is_ok()).unwrap();
        reply = match request {
            1 => fs::create_dir(dir).map_err(|e| e.to_string()),
            2 => fs::read(&path).map(|bytes| manifest = bytes)
                .map_err(|e| format!("read host.json: {e}")),
            3 => {
                data.resize(manifest.len(), 0);
                match k::mac_pack_decode(&manifest, &mut slots, &mut data).unwrap() {
                    1 => Ok(()),
                    0 => Err(String::new()),
                    _ => panic!("invalid host record storage"),
                }
            }
            4 => fs::copy(archive, &copy).map(drop)
                .map_err(|e| format!("copy Mac host archive: {e}")),
            5 => record(builder, selected, links, &copy).map(|r| actual = Some(r)),
            6 => {
                let r = actual.as_ref().unwrap();
                manifest = render(|dst| k::mac_pack_record(
                    r.builder.as_bytes(), r.recipe.as_bytes(), r.archive.as_bytes(), dst,
                )).into_bytes();
                Ok(())
            }
            7 => {
                let r = actual.as_ref().unwrap();
                k::mac_pack_matches(&slots, &data, r.builder.as_bytes(), r.recipe.as_bytes(),
                    r.archive.as_bytes()).unwrap().then_some(()).ok_or_else(String::new)
            }
            8 => fs::write(&path, &manifest).map_err(|e| e.to_string()),
            9 => return Ok(copy),
            10 => return match serde_json::from_slice::<Record>(&manifest) {
                Err(e) => Err(format!("invalid host.json: {e}")),
                Ok(_) => panic!("K refused a valid host record"),
            },
            11 => return Err("Mac host archive, CLI or app links changed. Rebuild with --export-host-pack".into()),
            12 => return Err(reply.unwrap_err()),
            13 => fs::copy(archive, &copy).map(drop)
                .map_err(|e| format!("read Mac host archive: {e}")),
            _ => panic!("invalid host pack completion"),
        }
    }
}

use crate::{
    fv::{asset_loan, Loan},
    fv_bindings as k,
};
use contract::{forma_params::AppParams, SourceGraph};
use serde_json::Value;
use std::path::{Component, Path};

fn path(loan: &mut Loan, path: &Path) {
    let mut cells = Vec::new();
    for c in path.components() {
        cells.push(match c {
            Component::Prefix(_) => 0,
            Component::RootDir => 1,
            Component::CurDir => 2,
            Component::ParentDir => 3,
            Component::Normal(_) => 4,
        });
        cells.extend(
            c.as_os_str()
                .as_encoded_bytes()
                .iter()
                .map(|v| u32::from(*v) + 1),
        );
        cells.push(0);
    }
    loan.num(cells.len().try_into().unwrap());
    for item in cells {
        loan.num(item);
    }
}
pub fn encode(app: &AppParams, graph: &SourceGraph, listed: usize) -> Vec<u8> {
    let mut loan = Loan::default();
    loan.num(listed.try_into().unwrap());
    loan.num(app.packages.len().try_into().unwrap());
    loan.num(graph.owners.len().try_into().unwrap());
    loan.num(
        (graph.sources.len() + graph.consulted.len())
            .try_into()
            .unwrap(),
    );
    for package in &app.packages {
        loan.opt(None);
        if let Some(root) = &package.root {
            path(&mut loan, Path::new(root))
        } else {
            loan.opt(None)
        }
    }
    for owner in &graph.owners {
        loan.text(&owner.name);
        path(&mut loan, &owner.root);
    }
    for file in graph
        .sources
        .iter()
        .map(|s| &s.path)
        .chain(&graph.consulted)
    {
        loan.opt(None);
        path(&mut loan, file);
    }
    loan.packet()
}
pub fn plan(input: &[u8]) -> Value {
    let mut dst = vec![0; 256];
    loop {
        let n = k::cli_fv_asset_plan(input, &mut dst).unwrap();
        if n == -1 && dst.len() < u32::MAX as usize {
            dst.resize(dst.len().saturating_mul(2).min(u32::MAX as usize), 0);
            continue;
        }
        assert!(n >= 0, "asset requests {n}");
        return serde_json::from_slice(&dst[..n as usize]).unwrap();
    }
}
pub fn assets(app: &AppParams, out: &mut Value, graph: &SourceGraph) {
    let listed = out
        .get("packages")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    let requests = plan(&encode(app, graph, listed));
    let mut watch = Vec::new();
    for request in requests.as_array().unwrap() {
        let id = request[0].as_u64().unwrap() as usize;
        let root = if request[1].is_null() {
            Path::new(app.packages[id].root.as_ref().unwrap())
        } else {
            graph.owners[id - app.packages.len()].root.as_path()
        };
        let mut read = Vec::new();
        for item in request[2].as_array().unwrap() {
            let index = item.as_u64().unwrap() as usize;
            let (file, body) = if let Some(source) = graph.sources.get(index) {
                let file = &source.path;
                (file, contract_lower::icons::read_confined(file, root).ok())
            } else {
                (&graph.consulted[index - graph.sources.len()], None)
            };
            read.push((file.display().to_string(), body));
        }
        let digest = asset_loan(&read).write(26, 0);
        if request[1].is_null() {
            out["packages"][id]["assets"] = digest;
        } else {
            let mut row = request[1].clone();
            row["assets"] = digest;
            watch.push(row);
        }
    }
    out["watch"]["assets"] = Value::Array(watch);
}

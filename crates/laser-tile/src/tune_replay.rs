//! Replay is tied to a completed journal selection, including losing rows.
use crate::{
    Result,
    tune::{self, CandidateResult, SearchOptions},
    tune_io as io,
};
use laser_core::Json;
use std::{collections::BTreeSet, fs};

pub(crate) fn verify_journal(document: &Json) -> Result<()> {
    let bytes = fs::read(io::string(document, "journal")?).map_err(io::io_error)?;
    if io::hash(&bytes) != io::string(document, "journal_sha256")? {
        return Err(tune::error("journal hash differs; retune before replay"));
    }
    let rows = std::str::from_utf8(&bytes)
        .map_err(io::io_error)?
        .lines()
        .map(Json::parse)
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(io::io_error)?;
    let event = |r: &&Json, name: &str| r.get("event").and_then(Json::as_str) == Some(name);
    let unique = |name: &str| -> Result<&Json> {
        let found = rows.iter().filter(|r| event(r, name)).collect::<Vec<_>>();
        if found.len() != 1 {
            return Err(tune::error(format!("journal requires one {name}")));
        }
        Ok(found[0])
    };
    let search = unique("search")?;
    let selection = unique("selection")?;
    if rows.first() != Some(search) || rows.last() != Some(selection) {
        return Err(tune::error("incomplete journal boundaries"));
    }
    let winner = io::integer(selection, "winner")?;
    if winner != io::integer(document, "winner")? {
        return Err(tune::error("schedule is not the journal selection winner"));
    }
    for name in ["provenance", "epochs", "runs_per_epoch", "instability"] {
        equal(document, search, name)?;
    }
    let options = SearchOptions {
        epochs: io::integer(search, "epochs")?,
        runs: io::integer(search, "runs_per_epoch")?,
        instability: io::field(search, "instability")?
            .as_f64()
            .ok_or_else(|| tune::error("invalid instability"))?,
    };
    options.validate()?;
    if io::field(search, "sample_interval_seconds")? != &io::numbers(&[1e-9, 60.0]) {
        return Err(tune::error("journal sample interval policy differs"));
    }
    for name in ["epoch_start", "epoch_end"] {
        let epochs = rows
            .iter()
            .filter(|r| event(r, name))
            .map(|r| io::integer(r, "epoch"))
            .collect::<Result<Vec<_>>>()?;
        if epochs != (0..options.epochs).collect::<Vec<_>>() {
            return Err(tune::error("journal epoch count is incomplete"));
        }
    }
    let count = io::integer(search, "candidates")?;
    if winner >= count || count > 4096 {
        return Err(tune::error("invalid journal candidate count"));
    }
    let mut results = Vec::new();
    for id in 0..count {
        let candidate_rows = rows
            .iter()
            .filter(|r| r.get("id").and_then(Json::as_i64) == Some(id as i64))
            .collect::<Vec<_>>();
        let one = |name: &str| -> Result<&Json> {
            let found = candidate_rows
                .iter()
                .copied()
                .filter(|r| event(r, name))
                .collect::<Vec<_>>();
            if found.len() != 1 {
                return Err(tune::error(format!("candidate {id} requires one {name}")));
            }
            Ok(found[0])
        };
        one("candidate")?;
        let rank = one("rank")?;
        let rejected = candidate_rows.iter().any(|r| event(r, "rejected"));
        if rejected || io::field(rank, "rejection")? != &Json::Null {
            if id == winner {
                return Err(tune::error("journal winner was rejected"));
            }
            continue;
        }
        let checked = one("checked")?;
        one("validated")?;
        let mut epochs = BTreeSet::new();
        let samples = candidate_rows
            .iter()
            .filter(|r| event(r, "samples"))
            .map(|r| {
                let epoch = io::integer(r, "epoch")?;
                if epoch >= options.epochs
                    || !epochs.insert(epoch)
                    || io::field(r, "agreement_error")? != &Json::Null
                    || io::field(r, "comparison")? == &Json::Null
                {
                    return Err(tune::error("invalid journal epoch or comparison"));
                }
                io::field(r, "samples_seconds")?
                    .as_array()
                    .ok_or_else(|| tune::error("invalid sample array"))?
                    .iter()
                    .map(|s| s.as_f64().ok_or_else(|| tune::error("invalid sample")))
                    .collect::<Result<Vec<_>>>()
            })
            .collect::<Result<Vec<_>>>()?;
        if samples.len() != options.epochs
            || samples
                .iter()
                .any(|s| !tune::valid_samples(s, options.runs))
        {
            return Err(tune::error(
                "candidate has incomplete or invalid epoch samples",
            ));
        }
        let mut result = CandidateResult {
            id,
            values: Default::default(),
            schedule: None,
            rejection: None,
            samples,
            median_seconds: None,
            epoch_spread: None,
            unstable: false,
        };
        result.rank(&options);
        let recomputed = io::result_json(&result);
        for name in [
            "median_seconds",
            "epoch_medians",
            "epoch_spread",
            "unstable",
            "rejection",
        ] {
            equal(rank, &recomputed, name)?;
        }
        if id == winner {
            if result.unstable {
                return Err(tune::error("journal winner is unstable"));
            }
            for name in ["schedule", "evidence"] {
                equal(document, checked, name)?;
            }
            for name in ["median_seconds", "epoch_spread"] {
                equal(document, rank, name)?;
            }
            if io::field(io::field(checked, "evidence")?, "schedule")?
                != io::field(checked, "schedule")?
            {
                return Err(tune::error(
                    "canonical schedule missing from checked evidence",
                ));
            }
        }
        results.push(result);
    }
    if tune::winner(&results) != Some(winner) {
        return Err(tune::error(
            "selection does not win the completed journal ranking",
        ));
    }
    Ok(())
}
fn equal(a: &Json, b: &Json, name: &str) -> Result<()> {
    if io::field(a, name)? != io::field(b, name)? {
        return Err(tune::error(format!("journal differs in {name}")));
    }
    Ok(())
}

use super::BakeRunError;
use exact_data_seam::DataError;
use exact_plan::{Plan, TypesId, Value};
use exact_plan_analysis::viewport;

fn answer(input: &[u8], resource: Option<usize>) -> Result<Option<Value>, DataError> {
    let mut dst = vec![0; 256];
    loop {
        let n = if resource.is_none() {
            cli_k::cli_page_answer(input, &mut dst)
        } else {
            cli_k::cli_host_fact_answer(input, &mut dst)
        }
        .expect("K fact trap");
        if n == -1 {
            dst.resize(dst.len().checked_mul(2).unwrap(), 0);
            continue;
        }
        if n == 0 {
            return Ok(None);
        }
        let data = &dst[1..usize::try_from(n).expect("fact loan")];
        return match dst[0] {
            1 => Ok(Some(Value::from_bytes(data).expect("K fact value"))),
            2 => Err(DataError::BadArguments(
                String::from_utf8(data.to_vec()).unwrap(),
            )),
            3 => Err(DataError::Unavailable(
                String::from_utf8(data.to_vec()).unwrap(),
            )),
            _ => panic!("invalid K fact tag"),
        };
    }
}

pub(crate) fn page_answer(plan: &Plan, shape: TypesId) -> Result<Value, String> {
    let mut input = crate::bake_loan::pack(plan);
    input[92..96].copy_from_slice(&shape.0.to_le_bytes());
    match answer(&input, None) {
        Ok(Some(v)) => Ok(v),
        Err(DataError::Unavailable(m)) => Err(m),
        _ => panic!("invalid K page answer"),
    }
}

pub(super) fn host_fact_answer(
    plan: &Plan,
    index: usize,
    source: &str,
    args: &[Value],
    vp: viewport::Viewport,
    epoch: f64,
    offset: f64,
    font: f32,
    locale: &str,
    grants: &str,
) -> Result<Option<Value>, BakeRunError> {
    assert_eq!(source, plan.str(plan.resources[index].source));
    let input = crate::bake_host::pack(
        plan,
        index.try_into().unwrap(),
        args.len().try_into().unwrap(),
        vp,
        epoch,
        offset,
        font,
        locale,
        grants,
    );
    answer(&input, Some(index)).map_err(|error| BakeRunError::Data {
        resource: plan.str(plan.resources[index].name).to_owned(),
        error,
    })
}

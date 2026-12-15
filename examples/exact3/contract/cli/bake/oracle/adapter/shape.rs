use crate::BakeError;
use exact_plan::Plan;

pub(super) fn shape(plan: &Plan) -> Result<(), BakeError> {
    let input = crate::bake_loan::pack(plan);
    let mut dst = vec![0; 256];
    loop {
        let n = cli_k::cli_MODULE_shape(&input, &mut dst).expect("K shape trap");
        if n == 0 {
            return Ok(());
        }
        if n == -1 {
            dst.resize(dst.len().checked_mul(2).unwrap(), 0);
            continue;
        }
        let bytes = &dst[..usize::try_from(n).expect("invalid plan loan")];
        let (id, message) = std::str::from_utf8(bytes)
            .unwrap()
            .split_once('\0')
            .unwrap();
        let id = match id {
            "bake-midi-field" => "bake-midi-field",
            "bake-activities-field" => "bake-activities-field",
            _ => panic!("unknown shape error"),
        };
        return Err(BakeError::Lint {
            site: None,
            id,
            message: message.to_owned(),
        });
    }
}

//! Direct print of the final attention instructions. No schedule decisions.
use crate::attention_lower::{AttentionInstruction as A, MergeResult};
use crate::msl::expression;
use std::fmt::Write;

pub(crate) const SUPPORT: &str = "\nstruct tile_attention_state { float q0, q1, m, l, v0, v1; };\n";

pub(crate) fn instruction(out: &mut String, a: &A, depth: usize) {
    let pad = "  ".repeat(depth);
    match a {
        A::Init {
            state,
            query,
            offset,
        } => {
            let offset = expression(offset);
            writeln!(out, "tile_attention_state {state};").unwrap();
            writeln!(out, "{pad}{state}.q0 = {query}[{offset} + tile_lane];").unwrap();
            writeln!(out, "{pad}{state}.q1 = {query}[{offset} + tile_lane + 32];").unwrap();
            writeln!(out, "{pad}{state}.m = -INFINITY; {state}.l = 0.0f; {state}.v0 = 0.0f; {state}.v1 = 0.0f;").unwrap();
        }
        A::Step {
            state,
            keys,
            values,
            offset,
            steps,
            stride,
        } => {
            let offset = expression(offset);
            writeln!(out, "for (uint tile_att_token = 0; tile_att_token < {steps}; ++tile_att_token) {{\n{pad}  long tile_att_off = {offset} + tile_lane + tile_att_token * {stride};").unwrap();
            writeln!(out, "{pad}  float tile_att_score = simd_sum(fma({state}.q0, float(as_type<half>({keys}[tile_att_off])), {state}.q1 * float(as_type<half>({keys}[tile_att_off+32])))) * 0.125f;").unwrap();
            writeln!(
                out,
                "{pad}  float tile_att_m = max({state}.m, tile_att_score);"
            )
            .unwrap();
            writeln!(out, "{pad}  float tile_att_a = exp({state}.m - tile_att_m), tile_att_b = exp(tile_att_score - tile_att_m);").unwrap();
            writeln!(
                out,
                "{pad}  {state}.l = {state}.l * tile_att_a + tile_att_b;"
            )
            .unwrap();
            writeln!(out, "{pad}  {state}.v0 = fma(tile_att_b, float(as_type<half>({values}[tile_att_off])), {state}.v0 * tile_att_a);").unwrap();
            writeln!(out, "{pad}  {state}.v1 = fma(tile_att_b, float(as_type<half>({values}[tile_att_off+32])), {state}.v1 * tile_att_a);").unwrap();
            writeln!(out, "{pad}  {state}.m = tile_att_m;\n{pad}}}").unwrap();
        }
        A::Publish {
            state,
            records,
            offset,
        } => {
            let offset = expression(offset);
            writeln!(out, "{{\n{pad}  long tile_att_base = {offset};").unwrap();
            writeln!(
                out,
                "{pad}  {records}[tile_att_base+tile_lane] = {state}.v0;"
            )
            .unwrap();
            writeln!(
                out,
                "{pad}  {records}[tile_att_base+tile_lane+32] = {state}.v1;"
            )
            .unwrap();
            writeln!(out, "{pad}  if (tile_lane == 0) {{ {records}[tile_att_base+64] = {state}.m; {records}[tile_att_base+65] = {state}.l; }}\n{pad}}}").unwrap();
        }
        A::Merge {
            records,
            offset,
            count,
            output,
            output_offset,
            groups,
            result,
        } => {
            let (offset, output_offset) = (expression(offset), expression(output_offset));
            writeln!(
                out,
                "{{\n{pad}  long tile_att_src = {offset}, tile_att_dst = {output_offset};"
            )
            .unwrap();
            writeln!(out, "{pad}  for (uint tile_att_dim = tile_tid; tile_att_dim < 64; tile_att_dim += {}) {{", groups*32).unwrap();
            writeln!(out, "{pad}    float tile_att_m = -INFINITY;").unwrap();
            writeln!(out, "{pad}    for (uint tile_att_s = 0; tile_att_s < {count}; ++tile_att_s) tile_att_m = max(tile_att_m, {records}[tile_att_src+tile_att_s*66+64]);").unwrap();
            writeln!(
                out,
                "{pad}    float tile_att_den = 0.0f, tile_att_val = 0.0f;"
            )
            .unwrap();
            writeln!(
                out,
                "{pad}    for (uint tile_att_s = 0; tile_att_s < {count}; ++tile_att_s) {{"
            )
            .unwrap();
            writeln!(
                out,
                "{pad}      long tile_att_b = tile_att_src+tile_att_s*66;"
            )
            .unwrap();
            // Empty SIMD groups and empty splits publish (-inf,0,0). The guard
            // is pure numeric work: it changes neither footprint nor participants.
            writeln!(out, "{pad}      float tile_att_a = {records}[tile_att_b+65] == 0.0f ? 0.0f : exp({records}[tile_att_b+64]-tile_att_m);").unwrap();
            writeln!(
                out,
                "{pad}      tile_att_den = fma(tile_att_a, {records}[tile_att_b+65], tile_att_den);"
            )
            .unwrap();
            writeln!(out, "{pad}      tile_att_val = fma(tile_att_a, {records}[tile_att_b+tile_att_dim], tile_att_val);\n{pad}    }}").unwrap();
            match result {
                MergeResult::Record => {
                    writeln!(
                        out,
                        "{pad}    {output}[tile_att_dst+tile_att_dim] = tile_att_val;"
                    )
                    .unwrap();
                    writeln!(out, "{pad}    if (tile_att_dim == 0) {{ {output}[tile_att_dst+64] = tile_att_m; {output}[tile_att_dst+65] = tile_att_den; }}").unwrap();
                }
                MergeResult::Normalized => writeln!(
                    out,
                    "{pad}    {output}[tile_att_dst+tile_att_dim] = tile_att_val / tile_att_den;"
                )
                .unwrap(),
            }
            writeln!(out, "{pad}  }}\n{pad}}}").unwrap();
        }
    }
}

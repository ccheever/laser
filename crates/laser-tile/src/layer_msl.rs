//! Direct printer for the fixed collectives; no scheduling after TC3.
use crate::layer_ir::LayerInstruction as A;
use crate::msl::expression as e;
use std::fmt::Write;
pub(crate) fn instruction(out: &mut String, a: &A) {
    match a {
        A::NormSquares {
            input,
            partial,
            width,
            groups,
            ..
        } => {
            let nt = groups * 32;
            writeln!(out,"{{ float tile_layer_ss=0.0f; for(uint tile_layer_i=tile_tid;tile_layer_i<{width};tile_layer_i+={nt}) tile_layer_ss=fma({input}[tile_layer_i],{input}[tile_layer_i],tile_layer_ss); tile_layer_ss=simd_sum(tile_layer_ss); if(tile_lane==0) {partial}[tile_simd]=tile_layer_ss; }}").unwrap();
        }
        A::NormScale {
            input,
            gain,
            partial,
            output,
            width,
            groups,
            ..
        } => {
            let nt = groups * 32;
            writeln!(out,"{{ float tile_layer_total=simd_sum(tile_lane<{groups}?{partial}[tile_lane]:0.0f); float tile_layer_inv=rsqrt(tile_layer_total/{width}.0f+1e-5f); for(uint tile_layer_i=tile_tid;tile_layer_i<{width};tile_layer_i+={nt}) {output}[tile_layer_i]=({input}[tile_layer_i]*tile_layer_inv)*{gain}[tile_layer_i]; }}").unwrap();
        }
        A::Dot {
            weights,
            input,
            weight_offset,
            input_offset,
            k,
            staged,
            result,
        } => {
            let space = if *staged { "threadgroup" } else { "device" };
            let wo = e(weight_offset);
            let xo = e(input_offset);
            let blocks = k / 32;
            // Names with tile_ are reserved by TC3, including in footprint indices.
            writeln!(out,"float {result}; {{ float4 tile_layer_acc=0.0f; uint tile_layer_j=(tile_lane%4)*4; device const uchar*tile_layer_w={weights}+({wo}); {space} const float*tile_layer_x={input}+({xo});").unwrap();
            writeln!(out,"for(uint tile_layer_b=tile_lane/4;tile_layer_b<{blocks};tile_layer_b+=8) {{ uint tile_layer_off=tile_layer_b*18; ushort tile_layer_db=ushort(tile_layer_w[tile_layer_off])|(ushort(tile_layer_w[tile_layer_off+1])<<8); float tile_layer_d=float(as_type<half>(tile_layer_db)); uchar4 tile_layer_q=uchar4(*reinterpret_cast<device const packed_uchar4*>(tile_layer_w+tile_layer_off+2+tile_layer_j)); float4 tile_layer_lo=float4(int4(tile_layer_q&uchar4(15))-int4(8))*tile_layer_d, tile_layer_hi=float4(int4(tile_layer_q>>4)-int4(8))*tile_layer_d; uint tile_layer_c=tile_layer_b*32+tile_layer_j; float4 tile_layer_x0=float4(tile_layer_x[tile_layer_c],tile_layer_x[tile_layer_c+1],tile_layer_x[tile_layer_c+2],tile_layer_x[tile_layer_c+3]), tile_layer_x1=float4(tile_layer_x[tile_layer_c+16],tile_layer_x[tile_layer_c+17],tile_layer_x[tile_layer_c+18],tile_layer_x[tile_layer_c+19]); tile_layer_acc=fma(tile_layer_hi,tile_layer_x1,fma(tile_layer_lo,tile_layer_x0,tile_layer_acc)); }}").unwrap();
            writeln!(out,"{result}=simd_sum((tile_layer_acc.x+tile_layer_acc.y)+(tile_layer_acc.z+tile_layer_acc.w)); }}").unwrap();
        }
    }
}

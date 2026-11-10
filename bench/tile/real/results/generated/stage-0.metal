#include <metal_stdlib>
#include <metal_simdgroup_matrix>
#include <metal_tensor>
#include <MetalPerformancePrimitives/MetalPerformancePrimitives.h>
using namespace metal;
#pragma clang fp contract(off)
#pragma clang fp reassociate(off)
// Pure scalar support library. No memory accesses, barriers, or matrix calls.
inline float tile_canonical(float x) {
    return isnan(x) ? as_type<float>(0x7fc00000u) : x;
}
inline float tile_max_f32(float a, float b) {
    if (isnan(a) || isnan(b)) return as_type<float>(0x7fc00000u);
    if (a == 0.0f && b == 0.0f) return as_type<float>(as_type<uint>(a) & as_type<uint>(b));
    return a > b ? a : b;
}
inline float tile_add_f32(float a, float b) { return tile_canonical(a + b); }
inline float tile_sub_f32(float a, float b) { return tile_canonical(a - b); }
inline float tile_mul_f32(float a, float b) { return tile_canonical(a * b); }
inline float tile_div_f32(float a, float b) { return tile_canonical(a / b); }
inline float tile_f16_to_f32(ushort bits) {
    uint sign = (uint(bits) & 0x8000u) << 16;
    uint exponent = (bits >> 10) & 31;
    uint fraction = bits & 1023;
    uint word;
    if (exponent == 0 && fraction == 0) word = sign;
    else if (exponent == 0) {
        uint shift = clz(fraction) - 21;
        word = sign | ((113 - shift) << 23) | (((fraction << shift) & 1023) << 13);
    } else if (exponent == 31) word = sign | 0x7f800000u | (fraction << 13);
    else word = sign | ((exponent + 112) << 23) | (fraction << 13);
    return as_type<float>(word);
}
inline uint tile_round_shift(uint value, uint shift) {
    if (shift > 31) return 0;
    uint quotient = value >> shift;
    uint remainder = value & ((1u << shift) - 1);
    uint half_way = 1u << (shift - 1);
    return quotient + uint(remainder > half_way || (remainder == half_way && (quotient & 1) != 0));
}
inline ushort tile_f32_to_f16(float value) {
    uint bits = as_type<uint>(value);
    ushort sign = ushort((bits >> 16) & 0x8000u);
    int exponent = int((bits >> 23) & 255);
    uint fraction = bits & 0x7fffffu;
    if (exponent == 255) return sign | 0x7c00 | (fraction == 0 ? 0 : max(ushort(fraction >> 13), ushort(1)));
    if (exponent > 142) return sign | 0x7c00;
    if (exponent < 102) return sign;
    if (exponent < 113) return sign | ushort(tile_round_shift(fraction | 0x800000u, uint(126 - exponent)));
    return sign | ushort((uint(exponent - 112) << 10) + tile_round_shift(fraction, 13));
}
inline float tile_bf16_to_f32(ushort bits) { return as_type<float>(uint(bits) << 16); }
inline ushort tile_f32_to_bf16(float value) {
    uint bits = as_type<uint>(value);
    if ((bits & 0x7f800000u) == 0x7f800000u && (bits & 0x7fffffu) != 0)
        return ushort(bits >> 16) | ushort((bits & 0x7f0000u) == 0);
    return ushort((bits + 0x7fffu + ((bits >> 16) & 1)) >> 16);
}
inline int tile_float_to_i32(float value) {
    if (isnan(value)) return 0;
    if (value >= 2147483648.0f) return 2147483647;
    if (value <= -2147483648.0f) return (-2147483647 - 1);
    return int(value);
}
inline uchar tile_float_to_u8(float value) {
    if (isnan(value) || value <= 0.0f) return 0;
    if (value >= 255.0f) return 255;
    return uchar(value);
}
inline int tile_add_i32(int a, int b) { return as_type<int>(as_type<uint>(a) + as_type<uint>(b)); }
inline int tile_sub_i32(int a, int b) { return as_type<int>(as_type<uint>(a) - as_type<uint>(b)); }
inline int tile_mul_i32(int a, int b) { return as_type<int>(as_type<uint>(a) * as_type<uint>(b)); }
inline int tile_max_i32(int a, int b) { return max(a, b); }
inline uchar tile_add_u8(uchar a, uchar b) { return uchar(uint(a) + uint(b)); }
inline uchar tile_sub_u8(uchar a, uchar b) { return uchar(uint(a) - uint(b)); }
inline uchar tile_mul_u8(uchar a, uchar b) { return uchar(uint(a) * uint(b)); }
inline uchar tile_max_u8(uchar a, uchar b) { return max(a, b); }

struct tile_attention_state { float q0, q1, m, l, v0, v1; };

// execution contract: SIMD width 32; dispatch exactly the threads and grid below.
// threads_per_threadgroup = 512
// grid = [96, 1]
kernel void layer_qkv(
  device const uchar* w [[buffer(0)]],
  device const float* x [[buffer(1)]],
  device const float* gain [[buffer(2)]],
  device float* q [[buffer(3)]],
  device ushort* kc [[buffer(4)]],
  device ushort* vc [[buffer(5)]],
  device const float* trig [[buffer(6)]],
  uint3 tile_gid [[threadgroup_position_in_grid]],
  uint tile_tid [[thread_index_in_threadgroup]],
  uint tile_simd [[simdgroup_index_in_threadgroup]],
  uint tile_lane [[thread_index_in_simdgroup]]) {
  threadgroup float partial[16];
  threadgroup float xn[2048];
  { float tile_layer_ss=0.0f; for(uint tile_layer_i=tile_tid;tile_layer_i<2048;tile_layer_i+=512) tile_layer_ss=fma(x[tile_layer_i],x[tile_layer_i],tile_layer_ss); tile_layer_ss=simd_sum(tile_layer_ss); if(tile_lane==0) partial[tile_simd]=tile_layer_ss; }
  threadgroup_barrier(mem_flags::mem_threadgroup);
  { float tile_layer_total=simd_sum(tile_lane<16?partial[tile_lane]:0.0f); float tile_layer_inv=rsqrt(tile_layer_total/2048.0f+1e-5f); for(uint tile_layer_i=tile_tid;tile_layer_i<2048;tile_layer_i+=512) xn[tile_layer_i]=(x[tile_layer_i]*tile_layer_inv)*gain[tile_layer_i]; }
  threadgroup_barrier(mem_flags::mem_threadgroup);
  long pair = ((long(tile_gid.x) * 16L) + long(tile_simd));
  long j = (pair % 32L);
  long row = (((pair / 32L) * 64L) + j);
  float a; { float4 tile_layer_acc=0.0f; uint tile_layer_j=(tile_lane%4)*4; device const uchar*tile_layer_w=w+((row * 1152L)); threadgroup const float*tile_layer_x=xn+(0L);
for(uint tile_layer_b=tile_lane/4;tile_layer_b<64;tile_layer_b+=8) { uint tile_layer_off=tile_layer_b*18; ushort tile_layer_db=ushort(tile_layer_w[tile_layer_off])|(ushort(tile_layer_w[tile_layer_off+1])<<8); float tile_layer_d=float(as_type<half>(tile_layer_db)); uchar4 tile_layer_q=uchar4(*reinterpret_cast<device const packed_uchar4*>(tile_layer_w+tile_layer_off+2+tile_layer_j)); float4 tile_layer_lo=float4(int4(tile_layer_q&uchar4(15))-int4(8))*tile_layer_d, tile_layer_hi=float4(int4(tile_layer_q>>4)-int4(8))*tile_layer_d; uint tile_layer_c=tile_layer_b*32+tile_layer_j; float4 tile_layer_x0=float4(tile_layer_x[tile_layer_c],tile_layer_x[tile_layer_c+1],tile_layer_x[tile_layer_c+2],tile_layer_x[tile_layer_c+3]), tile_layer_x1=float4(tile_layer_x[tile_layer_c+16],tile_layer_x[tile_layer_c+17],tile_layer_x[tile_layer_c+18],tile_layer_x[tile_layer_c+19]); tile_layer_acc=fma(tile_layer_hi,tile_layer_x1,fma(tile_layer_lo,tile_layer_x0,tile_layer_acc)); }
a=simd_sum((tile_layer_acc.x+tile_layer_acc.y)+(tile_layer_acc.z+tile_layer_acc.w)); }
  float b; { float4 tile_layer_acc=0.0f; uint tile_layer_j=(tile_lane%4)*4; device const uchar*tile_layer_w=w+(((row + 32L) * 1152L)); threadgroup const float*tile_layer_x=xn+(0L);
for(uint tile_layer_b=tile_lane/4;tile_layer_b<64;tile_layer_b+=8) { uint tile_layer_off=tile_layer_b*18; ushort tile_layer_db=ushort(tile_layer_w[tile_layer_off])|(ushort(tile_layer_w[tile_layer_off+1])<<8); float tile_layer_d=float(as_type<half>(tile_layer_db)); uchar4 tile_layer_q=uchar4(*reinterpret_cast<device const packed_uchar4*>(tile_layer_w+tile_layer_off+2+tile_layer_j)); float4 tile_layer_lo=float4(int4(tile_layer_q&uchar4(15))-int4(8))*tile_layer_d, tile_layer_hi=float4(int4(tile_layer_q>>4)-int4(8))*tile_layer_d; uint tile_layer_c=tile_layer_b*32+tile_layer_j; float4 tile_layer_x0=float4(tile_layer_x[tile_layer_c],tile_layer_x[tile_layer_c+1],tile_layer_x[tile_layer_c+2],tile_layer_x[tile_layer_c+3]), tile_layer_x1=float4(tile_layer_x[tile_layer_c+16],tile_layer_x[tile_layer_c+17],tile_layer_x[tile_layer_c+18],tile_layer_x[tile_layer_c+19]); tile_layer_acc=fma(tile_layer_hi,tile_layer_x1,fma(tile_layer_lo,tile_layer_x0,tile_layer_acc)); }
b=simd_sum((tile_layer_acc.x+tile_layer_acc.y)+(tile_layer_acc.z+tile_layer_acc.w)); }
  if ((long(tile_lane) < 1L)) {
    if ((pair < 1024L)) {
      q[row] = tile_sub_f32(tile_mul_f32(a, trig[j]), tile_mul_f32(b, trig[(j + 32L)]));
      q[(row + 32L)] = tile_add_f32(tile_mul_f32(a, trig[(j + 32L)]), tile_mul_f32(b, trig[j]));
    } else {
      long dst = (((((((row - 2048L) / 64L) % 8L) * 1024L) + 1023L) * 64L) + j);
      if ((pair < 1280L)) {
        kc[dst] = tile_f32_to_f16(tile_sub_f32(tile_mul_f32(a, trig[j]), tile_mul_f32(b, trig[(j + 32L)])));
        kc[(dst + 32L)] = tile_f32_to_f16(tile_add_f32(tile_mul_f32(a, trig[(j + 32L)]), tile_mul_f32(b, trig[j])));
      } else {
        vc[dst] = tile_f32_to_f16(a);
        vc[(dst + 32L)] = tile_f32_to_f16(b);
      }
    }
  }
}

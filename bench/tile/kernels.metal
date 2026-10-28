// @ref LLP 0010#574-if-the-tile-compiler-is-built — measure vendor primitives directly.
#include <metal_stdlib>
#include <metal_simdgroup_matrix>
#include <metal_tensor>
#include <MetalPerformancePrimitives/MetalPerformancePrimitives.h>
using namespace metal;
using namespace mpp::tensor_ops;

kernel void stream_copy(device const uint4 *a [[buffer(0)]],
                        device uint4 *b [[buffer(1)]],
                        uint i [[thread_position_in_grid]]) { b[i] = a[i]; }

// Four SIMD groups, each owns 16x16; threadgroup owns 32x32. No shared memory.
kernel void sg_gemm(device const half *a [[buffer(0)]],
                    device const half *b [[buffer(1)]],
                    device float *c [[buffer(2)]],
                    constant uint3 &dims [[buffer(3)]],
                    uint2 tile [[threadgroup_position_in_grid]],
                    uint sg [[simdgroup_index_in_threadgroup]]) {
    uint N = dims.y, K = dims.z;
    uint row = tile.y * 32 + (sg / 2) * 16;
    uint col = tile.x * 32 + (sg % 2) * 16;
    simdgroup_float8x8 cc[2][2];
    for (uint i=0;i<2;i++) for(uint j=0;j<2;j++)
        cc[i][j] = make_filled_simdgroup_matrix<float,8>(0);
    for (uint k=0;k<K;k+=8) {
        simdgroup_half8x8 aa[2], bb[2];
        for(uint i=0;i<2;i++) simdgroup_load(aa[i],a+(row+i*8)*K+k,K);
        for(uint j=0;j<2;j++) simdgroup_load(bb[j],b+k*N+col+j*8,N);
        for(uint i=0;i<2;i++) for(uint j=0;j<2;j++)
            simdgroup_multiply_accumulate(cc[i][j],aa[i],bb[j],cc[i][j]);
    }
    for(uint i=0;i<2;i++) for(uint j=0;j<2;j++)
        simdgroup_store(cc[i][j],c+(row+i*8)*N+col+j*8,N);
}

// tensor_inline avoids host-side MTLTensor allocation. Dimension zero is contiguous.
kernel void mpp_gemm(device half *a [[buffer(0)]], device half *b [[buffer(1)]],
                     device float *c [[buffer(2)]], constant uint3 &dims [[buffer(3)]],
                     uint2 tile [[threadgroup_position_in_grid]]) {
    int M=dims.x, N=dims.y, K=dims.z;
    tensor<device half, dextents<int,2>, tensor_inline> A(a, dextents<int,2>(K,M));
    tensor<device half, dextents<int,2>, tensor_inline> B(b, dextents<int,2>(N,K));
    tensor<device float, dextents<int,2>, tensor_inline> C(c, dextents<int,2>(N,M));
    constexpr auto desc = matmul2d_descriptor(64,64,dynamic_extent,false,false,false);
    matmul2d<desc, execution_simdgroups<4>> op;
    auto aa=A.slice(0,tile.y*64), bb=B.slice(tile.x*64,0);
    auto cc=op.get_destination_cooperative_tensor<decltype(aa),decltype(bb),float>();
    op.run(aa,bb,cc);
    cc.store(C.slice(tile.x*64,tile.y*64));
}

// 64x64 output, K-stage 32, four 32x32 SIMD-group output tiles; 8 KiB shared.
kernel void sg_staged_gemm(device const half *a [[buffer(0)]],
                           device const half *b [[buffer(1)]],
                           device float *c [[buffer(2)]],
                           constant uint3 &dims [[buffer(3)]],
                           uint2 tile [[threadgroup_position_in_grid]],
                           uint sg [[simdgroup_index_in_threadgroup]],
                           uint tid [[thread_index_in_threadgroup]]) {
    uint N=dims.y, K=dims.z, row=tile.y*64, col=tile.x*64;
    threadgroup half sa[64*32], sb[32*64];
    simdgroup_float8x8 cc[4][4];
    #pragma unroll
    for(uint i=0;i<4;i++) {
        #pragma unroll
        for(uint j=0;j<4;j++)cc[i][j]=make_filled_simdgroup_matrix<float,8>(0);
    }
    for(uint k=0;k<K;k+=32) {
        for(uint idx=tid;idx<64*32;idx+=128) {
            sa[idx]=a[(row+idx/32)*K+k+idx%32];
            sb[idx]=b[(k+idx/64)*N+col+idx%64];
        }
        threadgroup_barrier(mem_flags::mem_threadgroup);
        #pragma unroll
        for(uint kk=0;kk<32;kk+=8) {
            simdgroup_half8x8 aa[4],bb[4];
            #pragma unroll
            for(uint i=0;i<4;i++)simdgroup_load(aa[i],sa+(sg/2*32+i*8)*32+kk,32);
            #pragma unroll
            for(uint j=0;j<4;j++)simdgroup_load(bb[j],sb+kk*64+sg%2*32+j*8,64);
            #pragma unroll
            for(uint i=0;i<4;i++) {
                #pragma unroll
                for(uint j=0;j<4;j++)simdgroup_multiply_accumulate(cc[i][j],aa[i],bb[j],cc[i][j]);
            }
        }
        threadgroup_barrier(mem_flags::mem_threadgroup);
    }
    #pragma unroll
    for(uint i=0;i<4;i++) {
        #pragma unroll
        for(uint j=0;j<4;j++)simdgroup_store(cc[i][j],c+(row+sg/2*32+i*8)*N+col+sg%2*32+j*8,N);
    }
}

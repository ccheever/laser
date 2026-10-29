// @ref LLP 0010#572-what-laser-offers-on-inference — hand-written fusion ceiling.
// @ref LLP 0010#574-if-the-tile-compiler-is-built — named split-KV primitive.
#include <metal_stdlib>
using namespace metal;
constant uint ROWS [[function_constant(0)]];
constant uint UNROLL [[function_constant(1)]];
constant bool SPLIT_ACCUM [[function_constant(2)]];
constant uint H=2048,F=8192,D=64,L=1024,POS=1023;

kernel void empty_kernel(){}
kernel void serial_chain(device uint*out [[buffer(0)]],constant uint&n [[buffer(1)]],uint t [[thread_position_in_grid]]){
    if(t==0){uint x=1;for(uint i=0;i<n;i++)x=x*1664525u+1013904223u;out[0]=x;}
}
inline float4 load4(device const float*x){return *reinterpret_cast<device const float4*>(x);}
inline float4 load4(threadgroup const float*x){return *reinterpret_cast<threadgroup const float4*>(x);}
struct Dequant4{float4 lo,hi;};
inline Dequant4 dequant4(device const uchar*w,uint j){
    float d=float(*reinterpret_cast<device const half*>(w));
    // packed_uchar4 has byte alignment: 18-byte blocks cannot promise uint4 alignment.
    uchar4 qs=uchar4(*reinterpret_cast<device const packed_uchar4*>(w+2+j));
    return {float4(int4(qs&uchar4(15))-8)*d,float4(int4(qs>>4)-8)*d};
}
inline float4 q4acc(device const uchar*w,float4 x0,float4 x1,uint j,float4 a){
    auto v=dequant4(w,j);return fma(v.hi,x1,fma(v.lo,x0,a));
}
kernel void dequant_probe(device const uchar*w [[buffer(0)]],device float*out [[buffer(1)]],uint i [[thread_position_in_grid]]){
    uint block=i/4,j=(i%4)*4;auto v=dequant4(w+block*18,j);
    *reinterpret_cast<device float4*>(out+block*32+j)=v.lo;
    *reinterpret_cast<device float4*>(out+block*32+j+16)=v.hi;
}
template<typename X>inline float dotq4(device const uchar*w,X x,uint k,uint lane){
    float4 a=0,hi=0;uint j=(lane%4)*4;
    for(uint b=lane/4;b<k/32;b+=8){
        if(SPLIT_ACCUM){auto v=dequant4(w+b*18,j);a=fma(v.lo,load4(x+b*32+j),a);hi=fma(v.hi,load4(x+b*32+j+16),hi);}
        else a=q4acc(w+b*18,load4(x+b*32+j),load4(x+b*32+j+16),j,a);
    }
    if(SPLIT_ACCUM)a+=hi;
    return simd_sum((a.x+a.y)+(a.z+a.w));
}
kernel void q4_mv(device const uchar*w [[buffer(0)]],device const float*x [[buffer(1)]],device float*y [[buffer(2)]],
                  constant uint4&dim [[buffer(3)]],uint group [[threadgroup_position_in_grid]],uint sg [[simdgroup_index_in_threadgroup]],
                  uint lane [[thread_index_in_simdgroup]],uint nt [[threads_per_threadgroup]]){
    uint base=(group*(nt/32)+sg)*ROWS,k=dim.x,n=dim.y,j=(lane%4)*4;float4 a[4],hi[4];
    for(uint r=0;r<ROWS;r++){a[r]=0;hi[r]=0;}
    for(uint b0=lane/4;b0<k/32;b0+=8*UNROLL){
        #pragma unroll
        for(uint u=0;u<UNROLL;u++){
            uint b=b0+u*8;if(b<k/32){float4 x0=load4(x+b*32+j),x1=load4(x+b*32+j+16);
                #pragma unroll
                for(uint r=0;r<ROWS;r++)if(base+r<n){
                    auto wb=w+((base+r)*(k/32)+b)*18;
                    if(SPLIT_ACCUM){auto v=dequant4(wb,j);a[r]=fma(v.lo,x0,a[r]);hi[r]=fma(v.hi,x1,hi[r]);}
                    else a[r]=q4acc(wb,x0,x1,j,a[r]);
                }
            }
        }
    }
    for(uint r=0;r<ROWS;r++){if(SPLIT_ACCUM)a[r]+=hi[r];float sum=simd_sum((a[r].x+a[r].y)+(a[r].z+a[r].w));if(lane==0&&base+r<n)y[base+r]=sum;}
}
inline void normalize(device const float*x,device const float*gain,threadgroup float*xn,threadgroup float*partial,
                      uint t,uint nt,uint lane,uint sg){
    float ss=0;for(uint i=t;i<H;i+=nt)ss=fma(x[i],x[i],ss);ss=simd_sum(ss);if(lane==0)partial[sg]=ss;
    threadgroup_barrier(mem_flags::mem_threadgroup);
    float total=simd_sum(lane<nt/32?partial[lane]:0.f);float inv=rsqrt(total/H+1e-5f);
    for(uint i=t;i<H;i+=nt)xn[i]=(x[i]*inv)*gain[i];threadgroup_barrier(mem_flags::mem_threadgroup);
}
kernel void rmsnorm(device const float*x [[buffer(0)]],device const float*gain [[buffer(1)]],device float*y [[buffer(2)]],
                    uint t [[thread_index_in_threadgroup]],uint nt [[threads_per_threadgroup]],uint lane [[thread_index_in_simdgroup]],uint sg [[simdgroup_index_in_threadgroup]]){
    threadgroup float4 normalized[H/4];threadgroup float partial[32];
    threadgroup float*xn=reinterpret_cast<threadgroup float*>(normalized);normalize(x,gain,xn,partial,t,nt,lane,sg);for(uint i=t;i<H;i+=nt)y[i]=xn[i];
}
kernel void rope_only(device float*q [[buffer(0)]],device float*k [[buffer(1)]],device const float*trig [[buffer(2)]],uint i [[thread_position_in_grid]]){
    if(i>=1280)return;uint pair=i<1024?i:i-1024;uint head=pair/32,j=pair%32;float cs=trig[j],sn=trig[32+j];
    device float*p=i<1024?q:k;uint a=head*64+j,b=a+32;float va=p[a],vb=p[b];p[a]=va*cs-vb*sn;p[b]=va*sn+vb*cs;
}
kernel void append_kv(device const float*k [[buffer(0)]],device const float*v [[buffer(1)]],device half*kc [[buffer(2)]],device half*vc [[buffer(3)]],uint i [[thread_position_in_grid]]){
    if(i<512){uint dst=((i/64)*L+POS)*D+i%64;kc[dst]=half(k[i]);vc[dst]=half(v[i]);}
}
kernel void rope_append(device float*q [[buffer(0)]],device const float*k [[buffer(1)]],device const float*v [[buffer(2)]],
                        device half*kc [[buffer(3)]],device half*vc [[buffer(4)]],device const float*trig [[buffer(5)]],uint i [[thread_position_in_grid]]){
    if(i<1024){uint j=i%32,a=(i/32)*64+j,b=a+32;float va=q[a],vb=q[b];q[a]=va*trig[j]-vb*trig[32+j];q[b]=va*trig[32+j]+vb*trig[j];}
    if(i<256){uint j=i%32,a=(i/32)*64+j,b=a+32,dst=((i/32)*L+POS)*D+j;
        kc[dst]=half(k[a]*trig[j]-k[b]*trig[32+j]);kc[dst+32]=half(k[a]*trig[32+j]+k[b]*trig[j]);vc[dst]=half(v[a]);vc[dst+32]=half(v[b]);}
}
// Two output rows per SIMD group make the RoPE pair local to the epilogue.
kernel void qkv_fused(device const uchar*w [[buffer(0)]],device const float*x [[buffer(1)]],device const float*gain [[buffer(2)]],
                      device float*q [[buffer(3)]],device half*kc [[buffer(4)]],device half*vc [[buffer(5)]],device const float*trig [[buffer(6)]],
                      uint group [[threadgroup_position_in_grid]],uint t [[thread_index_in_threadgroup]],uint nt [[threads_per_threadgroup]],
                      uint lane [[thread_index_in_simdgroup]],uint sg [[simdgroup_index_in_threadgroup]]){
    threadgroup float4 normalized[H/4];threadgroup float partial[32];
    threadgroup float*xn=reinterpret_cast<threadgroup float*>(normalized);normalize(x,gain,xn,partial,t,nt,lane,sg);
    uint pair=group*(nt/32)+sg,j=pair%32;uint row=(pair/32)*64+j;
    float a=dotq4(w+row*(H/32)*18,xn,H,lane),b=dotq4(w+(row+32)*(H/32)*18,xn,H,lane);
    if(lane==0){
        if(pair<1024){q[row]=a*trig[j]-b*trig[32+j];q[row+32]=a*trig[32+j]+b*trig[j];}
        else{uint dst=(((row-H)/64%8)*L+POS)*64+j;
            if(pair<1280){kc[dst]=half(a*trig[j]-b*trig[32+j]);kc[dst+32]=half(a*trig[32+j]+b*trig[j]);}
            else{vc[dst]=half(a);vc[dst+32]=half(b);}
        }
    }
}
// Each SIMD group handles one strided subset of this split's keys. Its online
// state stays in registers; the threadgroup combines states into a unique tile.
kernel void attn_split(device const float*q [[buffer(0)]],device const half*kc [[buffer(1)]],device const half*vc [[buffer(2)]],
                       device float*parts [[buffer(3)]],constant uint&splits [[buffer(4)]],uint2 group [[threadgroup_position_in_grid]],
                       uint t [[thread_index_in_threadgroup]],uint2 ntv [[threads_per_threadgroup]],uint lane [[thread_index_in_simdgroup]],uint sg [[simdgroup_index_in_threadgroup]]){
    threadgroup float ms[8],ls[8],vs[8*64];uint nt=ntv.x;uint head=group.x,split=group.y,ng=nt/32,chunk=L/splits;
    float q0=q[head*64+lane],q1=q[head*64+lane+32],m=-INFINITY,l=0,v0=0,v1=0;
    for(uint token=split*chunk+sg;token<(split+1)*chunk;token+=ng){
        uint off=((head/4)*L+token)*64+lane;
        float score=simd_sum(fma(q0,float(kc[off]),q1*float(kc[off+32])))*.125f;
        float nm=max(m,score),alpha=exp(m-nm),beta=exp(score-nm);l=l*alpha+beta;
        v0=fma(beta,float(vc[off]),v0*alpha);v1=fma(beta,float(vc[off+32]),v1*alpha);m=nm;
    }
    if(lane==0){ms[sg]=m;ls[sg]=l;}vs[sg*64+lane]=v0;vs[sg*64+lane+32]=v1;
    threadgroup_barrier(mem_flags::mem_threadgroup);
    for(uint dim=t;dim<64;dim+=nt){float mx=-INFINITY;for(uint g=0;g<ng;g++)mx=max(mx,ms[g]);float den=0,val=0;
        for(uint g=0;g<ng;g++){float a=exp(ms[g]-mx);den=fma(a,ls[g],den);val=fma(a,vs[g*64+dim],val);}
        uint base=(head*splits+split)*66;parts[base+dim]=val;if(dim==0){parts[base+64]=mx;parts[base+65]=den;}
    }
}
kernel void attn_combine(device const float*parts [[buffer(0)]],device float*out [[buffer(1)]],constant uint&splits [[buffer(2)]],uint i [[thread_position_in_grid]]){
    if(i>=H)return;uint head=i/64,j=i%64;float m=-INFINITY;for(uint s=0;s<splits;s++)m=max(m,parts[(head*splits+s)*66+64]);
    float den=0,val=0;for(uint s=0;s<splits;s++){uint b=(head*splits+s)*66;float a=exp(parts[b+64]-m);den=fma(a,parts[b+65],den);val=fma(a,parts[b+j],val);}out[i]=val/den;
}
kernel void residual(device const float*x [[buffer(0)]],device const float*y [[buffer(1)]],device float*out [[buffer(2)]],uint i [[thread_position_in_grid]]){if(i<H)out[i]=x[i]+y[i];}
kernel void silu_mul(device const float*g [[buffer(0)]],device const float*u [[buffer(1)]],device float*out [[buffer(2)]],uint i [[thread_position_in_grid]]){if(i<F)out[i]=(g[i]/(1+exp(-g[i])))*u[i];}
kernel void mv_residual(device const uchar*w [[buffer(0)]],device const float*x [[buffer(1)]],device const float*resid [[buffer(2)]],device float*out [[buffer(3)]],
                        constant uint&k [[buffer(4)]],uint group [[threadgroup_position_in_grid]],uint nt [[threads_per_threadgroup]],uint sg [[simdgroup_index_in_threadgroup]],uint lane [[thread_index_in_simdgroup]]){
    uint row=group*(nt/32)+sg;float val=dotq4(w+row*(k/32)*18,x,k,lane);if(lane==0)out[row]=val+resid[row];
}
kernel void gate_up(device const uchar*w [[buffer(0)]],device const float*x [[buffer(1)]],device float*out [[buffer(2)]],
                    uint group [[threadgroup_position_in_grid]],uint nt [[threads_per_threadgroup]],uint sg [[simdgroup_index_in_threadgroup]],uint lane [[thread_index_in_simdgroup]]){
    uint row=group*(nt/32)+sg;float g=dotq4(w+row*(H/32)*18,x,H,lane),u=dotq4(w+(row+F)*(H/32)*18,x,H,lane);
    if(lane==0)out[row]=(g/(1+exp(-g)))*u;
}
kernel void gate_up_norm(device const uchar*w [[buffer(0)]],device const float*x [[buffer(1)]],device const float*gain [[buffer(2)]],device float*out [[buffer(3)]],
                         uint group [[threadgroup_position_in_grid]],uint t [[thread_index_in_threadgroup]],uint nt [[threads_per_threadgroup]],uint sg [[simdgroup_index_in_threadgroup]],uint lane [[thread_index_in_simdgroup]]){
    threadgroup float4 normalized[H/4];threadgroup float partial[32];
    threadgroup float*xn=reinterpret_cast<threadgroup float*>(normalized);normalize(x,gain,xn,partial,t,nt,lane,sg);uint row=group*(nt/32)+sg;
    float g=dotq4(w+row*(H/32)*18,xn,H,lane),u=dotq4(w+(row+F)*(H/32)*18,xn,H,lane);if(lane==0)out[row]=(g/(1+exp(-g)))*u;
}

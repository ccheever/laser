// The wasm32 ABI passes the destination for both limbs as a hidden pointer.
void __multi3(uint64_t *out, uint64_t a, uint64_t ah, uint64_t b, uint64_t bh) {
    if (laser_motion_product_low(a, b, out)) __builtin_trap();
    if (laser_motion_product_high(a, ah, b, bh, out + 1)) __builtin_trap();
}
// The four growable loans are separate. Grow only on K's explicit request.
// The instance owns the linear memory and releases all blocks on teardown.
typedef uint64_t U;
typedef uint32_t I;
typedef double F;
static U meta[10], hits[64], events[9216], empty[4];
static void *loan[4]={empty, empty+1, empty+2, empty+3};
static I capacity[4];
static U bits(F v){union {F f; U u;} x={.f=v}; return x.u;}
static F number(U v){union {F f; U u;} x={.u=v}; return x.f;}
static U send(const U *args){
    U r;
    for(;;){
        if(laser_wm_abi((LaserMutSliceU64){loan[0],capacity[0]},
              (LaserMutSliceU64){meta,10},(LaserSliceU64){args,17},
              (LaserMutSliceU8){loan[1],capacity[1]},
              (LaserMutSliceU64){hits,64},(LaserMutSliceU64){events,9216},
              (LaserMutSliceU64){loan[2],capacity[2]},
              (LaserMutSliceU64){loan[3],capacity[3]},&r)) __builtin_trap();
        if(r!=~(U)0) return r;
        I slot=meta[7], width=slot==1 ? 1 : 8;
        U bytes=meta[9]*width;
        if(bytes>0xffffffffu) __builtin_trap();
        I old=__builtin_wasm_memory_grow(0,(bytes+65535)/65536);
        if(old==0xffffffffu) __builtin_trap();
        uint8_t *base=(uint8_t *)(old<<16);
        for(I i=0;i<meta[8]*width;i++) base[i]=((uint8_t *)loan[slot])[i];
        loan[slot]=base;
        capacity[slot]=meta[9];
    }
}
#define SEND(...) send((const U[17]){__VA_ARGS__})
#define EXPORT(t,n) __attribute__((export_name(#n))) t n
EXPORT(void*,m_in)(I n){SEND(40,n);return loan[1];}
EXPORT(void*,m_out)(void){return (U*)loan[2]+1;}
EXPORT(F,m_scratch)(I i){return number(SEND(42,i));}
EXPORT(I,m_transitions)(F n,I len){return SEND(1,bits(n),len);}
EXPORT(I,m_observe_cause)(F n,F x,F y,F px,F py,F scale,F rotate,F opacity,I supplied,F vx,F vy,I cause,F now){
    return SEND(2,bits(n),bits(now),0,bits(x),bits(y),bits(px),bits(py),bits(scale),bits(rotate),bits(opacity),supplied,bits(vx),bits(vy),0,0,cause);
}
EXPORT(I,m_observe)(F n,F x,F y,F px,F py,F scale,F rotate,F opacity,I supplied,F vx,F vy,F now){
    return m_observe_cause(n,x,y,px,py,scale,rotate,opacity,supplied,vx,vy,0,now);
}
EXPORT(void,m_set_visible)(F n,I v){SEND(6,bits(n),0,v);}
EXPORT(void,m_set_still)(I v){SEND(8,0,0,v);}
EXPORT(I,m_height)(F n,F h,F t){return SEND(3,bits(n),bits(t),0,bits(h));}
EXPORT(I,m_unheight)(F n){return SEND(4,bits(n));}
EXPORT(void,m_remove)(F n){SEND(5,bits(n));}
EXPORT(F,m_begin)(F n,I p,F x,F y,F t){return number(SEND(10,bits(n),bits(t),p,bits(x),bits(y)));}
EXPORT(F,m_pair_begin)(F n,F x,F y,F z,F t){return number(SEND(11,bits(n),bits(t),0,bits(x),bits(y),bits(z)));}
EXPORT(I,m_pair_update)(F n,F x,F y,F z,F t){return SEND(12,bits(n),bits(t),0,bits(x),bits(y),bits(z));}
EXPORT(I,m_update)(F n,F x,F y,F t){return SEND(13,bits(n),bits(t),0,bits(x),bits(y));}
EXPORT(I,m_end)(F n,F x,F y,I mode,F t){return SEND(16,bits(n),bits(t),mode,bits(x),bits(y));}
EXPORT(void,m_measured)(F n,F t){SEND(15,bits(n),bits(t));}
EXPORT(I,m_track)(F n,F x,F y,F t){return SEND(14,bits(n),bits(t),0,bits(x),bits(y));}
EXPORT(F,m_held)(F n){return number(SEND(17,bits(n)));}
EXPORT(I,m_lower)(F t){return SEND(18,0,bits(t));}
EXPORT(F,m_settle)(void){return number(SEND(19));}
EXPORT(F,m_gesture)(I i){return number(SEND(44,i));}
EXPORT(void,m_pan_sample)(I v,I first,F x,F y,F ms){SEND(20,v,bits(ms),first,bits(x),bits(y));}
EXPORT(void,m_pan_release)(I v,F ms){SEND(21,v,bits(ms));}
EXPORT(void*,m_in_f64)(I len){return SEND(41,len) ? hits : 0;}
EXPORT(I,m_gp_events)(void){return SEND(43);}
EXPORT(void*,m_gp_events_out)(void){return events;}
EXPORT(I,m_gp_register_dsl)(F n,I len){return SEND(31,bits(n),len);}
EXPORT(I,m_gp_register_swipe)(F n,I dir,F k,F r,I has,F to){return SEND(30,bits(n),0,2,dir,bits(r),bits(k),has,bits(to));}
EXPORT(I,m_gp_register_detents)(F n,I p,I count,F r){return SEND(30,bits(n),0,1,p,bits(r),count);}
EXPORT(I,m_gp_register_photo_transform)(F n,F x,F y,F low,F high){return SEND(30,bits(n),0,3,bits(x),bits(y),bits(low),bits(high));}
EXPORT(I,m_gp_register_photo_drag)(F n){return SEND(30,bits(n),0,4);}
EXPORT(I,m_gp_cancel_pointer)(I id){return SEND(38,id);}
EXPORT(I,m_gp_remove)(I id){return SEND(36,id);}
EXPORT(I,m_gp_touch_action)(F n){return SEND(32,bits(n));}
EXPORT(I,m_gp_pointer)(I id,I phase,F x,F y,F t,F l,F r,I len){return SEND(33,id,bits(t),phase,bits(x),bits(y),bits(l),bits(r),len);}
EXPORT(I,m_gp_advance)(F t){return SEND(34,0,bits(t));}
EXPORT(F,m_gp_next_deadline)(void){return number(SEND(35));}
EXPORT(I,m_gp_cancel_node)(F n){return SEND(37,bits(n));}

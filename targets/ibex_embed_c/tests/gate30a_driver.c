/*
 * Gate 3.0a (`LLP 0016 §2`): Pure C11 `main` verification harness linking `libibex_embed_c.a`
 * (or `.so` for dev link speed) — zero Rust `main`, zero compiler changes — proving:
 *   1. Pure C `main` links `libibex_embed_c.a` cleanly on Linux without CRT/allocator conflicts.
 *   2. Exact `a2-edge-router` `evalPolicy(tenantId, eventCode, amount)` parity + Date.now() clock
 *      callback + Math.random() seeded RNG + JSON.stringify() (which uses `ibex-vm`'s sole
 *      `thread_local!` scratch buffer!) + fault OOF/THROW/OOM reset + caught panic recreate.
 *   3. No-retained-pointer copy-in/copy-out ownership check (immediately poisons/frees input
 *      string buffers after `ibex_embed_vm_call` returns — verified under Clang ASan+UBSan!).
 *   4. Thread-affinity violation detection (`IBEX_CALL_ERR_THREAD`).
 *   5. Multi-VM-per-thread isolation check (1 VM alone vs. 8 VMs interleaved on 1 thread produce
 *      100% bit-identical per-VM boundary hash AND exact `(fuel_spent, gc_count)` ledger!).
 *   6. Concurrent 8-OS-thread shared immutable `IbexEmbedTemplate` stress (`vm_new`, `vm_call`,
 *      fault `vm_reset`, `force_gc`, caught-panic recreate) — TSan-ready!
 *   7. Cross-process ASLR-on determinism: `--trace-only` prints `TRACE <boundary_hash> <fuel> <gc>`
 *      so an external runner spawns 50 independent OS processes and asserts 50/50 bit-identity!
 *
 * @ref LLP 0016#gate-30a--c-driver-embed-determinism-multi-vm-isolation--same-host-baseline-spike-passed-2026-12-11 — Gate 3.0a C driver
 */

#define _POSIX_C_SOURCE 200809L
#include <assert.h>
#include <inttypes.h>
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#include "ibex_embed_c.h"

/* Exact `a2-edge-router/hybrid/app.ts` plus deterministic clock/RNG/JSON/fault helpers for Gate 3.0a */
static const char GATE30A_TS[] =
    "function evalPolicy(tenantId: number, eventCode: number, amount: number): number {\n"
    "  let allow = false;\n"
    "  let fee = 0;\n"
    "  if (tenantId === 0) {\n"
    "    allow = amount >= 0 && amount <= 100000;\n"
    "    if (allow) { fee = Math.floor((amount * 2) / 100) + 10; }\n"
    "  } else if (tenantId === 1) {\n"
    "    allow = eventCode !== 0 && amount <= 50000;\n"
    "    if (allow) { fee = Math.floor((amount * 3) / 100); }\n"
    "  } else if (tenantId === 2) {\n"
    "    allow = amount > 0;\n"
    "    if (allow) { fee = 25; }\n"
    "  } else if (tenantId === 3) {\n"
    "    allow = amount <= 10000;\n"
    "    if (allow) { fee = 5; }\n"
    "  }\n"
    "  if (!allow) { return 0; }\n"
    "  return (fee << 1) | 1;\n"
    "}\n"
    "function detProbe(tag: string, salt: number): number {\n"
    "  const now = Date.now();\n"
    "  const r = Math.floor(Math.random() * 1000000);\n"
    "  const s = JSON.stringify({ tag: tag, now: now, r: r, salt: salt });\n"
    "  let h = 2166136261;\n"
    "  for (let i = 0; i < s.length; i++) {\n"
    "    h = Math.imul(h ^ s.charCodeAt(i), 16777619);\n"
    "  }\n"
    "  return h | 0;\n"
    "}\n"
    "function spinForever(): number {\n"
    "  let x = 0;\n"
    "  while (true) { x = (x + 1) | 0; }\n"
    "  return x;\n"
    "}\n"
    "function allocOom(): number {\n"
    "  const a: any[] = [];\n"
    "  let s = '0123456789abcdef';\n"
    "  for (let i = 0; i < 20; i++) { s = s + s; a.push(s); }\n"
    "  return a.length;\n"
    "}\n"
    "function throwBoom(): number {\n"
    "  throw new Error('boom');\n"
    "}\n";

static uint64_t fnv1a_u64(uint64_t h, uint64_t v) {
    for (int i = 0; i < 8; i++) {
        h ^= (v >> (i * 8)) & 0xffu;
        h *= UINT64_C(0x00000100000001b3);
    }
    return h;
}

typedef struct {
    int64_t now_ms;
} SimClock;

static int64_t sim_clock_now(void *ctx) {
    SimClock *c = (SimClock *)ctx;
    int64_t t = c->now_ms;
    c->now_ms += 17;
    return t;
}

typedef struct {
    uint64_t boundary_hash;
    uint64_t total_fuel;
    uint64_t total_gc;
} VmTrace;

static IbexVal val_i32(int32_t v) {
    IbexVal r = { IBEX_VAL_I32, 0u, (int64_t)v, NULL };
    return r;
}

static void run_one_step(
    IbexEmbedVm *vm,
    uint32_t slot_policy,
    uint32_t slot_probe,
    uint32_t slot_spin,
    uint32_t slot_throw,
    const IbexEmbedTemplate *tmpl,
    uint64_t base_seed,
    uint32_t step,
    VmTrace *tr
) {
    int32_t tenant = (int32_t)(step & 3u);
    int32_t ev_code = (int32_t)((step >> 2) & 1u);
    int32_t amt = (int32_t)(((step * 3719u) % 120000u));
    IbexVal args[3] = { val_i32(tenant), val_i32(ev_code), val_i32(amt) };
    IbexVal ret = {0};
    IbexCallStats st = {0};
    int32_t rc = ibex_embed_vm_call(vm, slot_policy, args, 3u, 100000u, &ret, &st);
    if (rc != IBEX_CALL_OK) {
        fprintf(stderr, "evalPolicy failed at step=%u rc=%d\n", step, rc);
        exit(2);
    }
    assert(ret.tag == IBEX_VAL_I32);
    tr->boundary_hash = fnv1a_u64(tr->boundary_hash, (uint64_t)(uint32_t)rc);
    tr->boundary_hash = fnv1a_u64(tr->boundary_hash, (uint64_t)ret.i_or_bits);
    tr->total_fuel += st.fuel_spent;
    tr->total_gc = st.gc_count;

    /* Copy-in/copy-out no-retained-pointer check: heap-allocate input string, call detProbe
       (which hits Date.now, Math.random, and JSON.stringify thread_local scratch!), then
       immediately poison & free the input buffer! */
    char *dyn_tag = (char *)malloc(32u);
    assert(dyn_tag != NULL);
    int tlen = snprintf(dyn_tag, 32u, "step_%u_t%d", step, tenant);
    IbexVal pargs[2] = {
        { IBEX_VAL_BYTES_RO, (uint32_t)tlen, 0, (const uint8_t *)dyn_tag },
        val_i32((int32_t)step),
    };
    IbexVal pret = {0};
    IbexCallStats pst = {0};
    int32_t prc = ibex_embed_vm_call(vm, slot_probe, pargs, 2u, 100000u, &pret, &pst);
    /* Immediately poison and free caller memory to verify zero retained pointers under ASan! */
    memset(dyn_tag, 0xA5, 32u);
    free(dyn_tag);
    assert(prc == IBEX_CALL_OK);
    assert(pret.tag == IBEX_VAL_I32);
    tr->boundary_hash = fnv1a_u64(tr->boundary_hash, (uint64_t)pret.i_or_bits);
    tr->total_fuel += pst.fuel_spent;
    tr->total_gc = pst.gc_count;

    /* Periodically trigger fault -> atomic reset -> continued deterministic execution! */
    if (step == 13u) {
        IbexCallStats fst = {0};
        int32_t frc = ibex_embed_vm_call(vm, slot_spin, NULL, 0u, 2000u, NULL, &fst);
        assert(frc == IBEX_CALL_OOF);
        tr->boundary_hash = fnv1a_u64(tr->boundary_hash, (uint64_t)(uint32_t)frc);
        tr->total_fuel += fst.fuel_spent;
        assert(ibex_embed_vm_reset(vm, tmpl, 100000u, base_seed ^ UINT64_C(0x55AA)) == IBEX_CALL_OK);
    } else if (step == 27u) {
        IbexCallStats tst = {0};
        int32_t trc = ibex_embed_vm_call(vm, slot_throw, NULL, 0u, 100000u, NULL, &tst);
        assert(trc == IBEX_CALL_THROW);
        tr->boundary_hash = fnv1a_u64(tr->boundary_hash, (uint64_t)(uint32_t)trc);
        tr->total_fuel += tst.fuel_spent;
        assert(ibex_embed_vm_reset(vm, tmpl, 100000u, base_seed ^ UINT64_C(0xAA55)) == IBEX_CALL_OK);
    } else if (step == 35u) {
        uint64_t gc_after = 0u;
        assert(ibex_embed_vm_force_gc(vm, &gc_after) == IBEX_CALL_OK);
        tr->total_gc = gc_after;
    }
}

static VmTrace run_solo_vm_trace(const IbexEmbedTemplate *tmpl, uint64_t seed) {
    SimClock clk = { 1700000000000LL };
    IbexEmbedVm *vm = NULL;
    assert(ibex_embed_vm_new(tmpl, 4u * 1024u * 1024u, 100000u, seed, sim_clock_now, &clk, &vm) == IBEX_CALL_OK);
    uint32_t s_pol = 0, s_prb = 0, s_spn = 0, s_thr = 0;
    assert(ibex_embed_vm_resolve_global(vm, (const uint8_t *)"evalPolicy", 10u, &s_pol) == IBEX_CALL_OK);
    assert(ibex_embed_vm_resolve_global(vm, (const uint8_t *)"detProbe", 8u, &s_prb) == IBEX_CALL_OK);
    assert(ibex_embed_vm_resolve_global(vm, (const uint8_t *)"spinForever", 11u, &s_spn) == IBEX_CALL_OK);
    assert(ibex_embed_vm_resolve_global(vm, (const uint8_t *)"throwBoom", 9u, &s_thr) == IBEX_CALL_OK);

    VmTrace tr = { UINT64_C(0xcbf29ce484222325), 0u, 0u };
    for (uint32_t step = 0u; step < 50u; step++) {
        run_one_step(vm, s_pol, s_prb, s_spn, s_thr, tmpl, seed, step, &tr);
    }
    ibex_embed_vm_free(vm);
    return tr;
}

/* Test 1: Multi-VM-per-thread isolation (Opus Pass 2 #1) — 8 VMs interleaved on 1 thread! */
static void test_multi_vm_per_thread_isolation(const IbexEmbedTemplate *tmpl) {
    uint64_t seeds[8] = {
        0x101u, 0x202u, 0x303u, 0x404u, 0x505u, 0x606u, 0x707u, 0x808u
    };
    VmTrace solo[8];
    for (int i = 0; i < 8; i++) {
        solo[i] = run_solo_vm_trace(tmpl, seeds[i]);
    }

    SimClock clks[8];
    IbexEmbedVm *vms[8] = {0};
    uint32_t s_pol[8], s_prb[8], s_spn[8], s_thr[8];
    VmTrace inter[8];
    for (int i = 0; i < 8; i++) {
        clks[i].now_ms = 1700000000000LL;
        assert(ibex_embed_vm_new(tmpl, 4u * 1024u * 1024u, 100000u, seeds[i], sim_clock_now, &clks[i], &vms[i]) == IBEX_CALL_OK);
        assert(ibex_embed_vm_resolve_global(vms[i], (const uint8_t *)"evalPolicy", 10u, &s_pol[i]) == IBEX_CALL_OK);
        assert(ibex_embed_vm_resolve_global(vms[i], (const uint8_t *)"detProbe", 8u, &s_prb[i]) == IBEX_CALL_OK);
        assert(ibex_embed_vm_resolve_global(vms[i], (const uint8_t *)"spinForever", 11u, &s_spn[i]) == IBEX_CALL_OK);
        assert(ibex_embed_vm_resolve_global(vms[i], (const uint8_t *)"throwBoom", 9u, &s_thr[i]) == IBEX_CALL_OK);
        inter[i] = (VmTrace){ UINT64_C(0xcbf29ce484222325), 0u, 0u };
    }

    /* Step all 8 VMs interleaved on the SAME single thread (including JSON.stringify, faults, resets, forced GC)! */
    for (uint32_t step = 0u; step < 50u; step++) {
        for (int i = 0; i < 8; i++) {
            int w = (i + (int)step) & 7;
            run_one_step(vms[w], s_pol[w], s_prb[w], s_spn[w], s_thr[w], tmpl, seeds[w], step, &inter[w]);
        }
    }

    for (int i = 0; i < 8; i++) {
        ibex_embed_vm_free(vms[i]);
        if (inter[i].boundary_hash != solo[i].boundary_hash ||
            inter[i].total_fuel != solo[i].total_fuel ||
            inter[i].total_gc != solo[i].total_gc) {
            fprintf(stderr, "ISOLATION FAIL vm=%d solo=(%016" PRIx64 ",%" PRIu64 ",%" PRIu64 ") inter=(%016" PRIx64 ",%" PRIu64 ",%" PRIu64 ")\n",
                    i, solo[i].boundary_hash, solo[i].total_fuel, solo[i].total_gc,
                    inter[i].boundary_hash, inter[i].total_fuel, inter[i].total_gc);
            exit(10);
        }
    }
}

/* Test 2: Thread-affinity check + OOM reset + caught-panic free+recreate recovery! */
typedef struct {
    IbexEmbedVm *foreign_vm;
    uint32_t slot;
    int32_t rc;
} WrongThreadArg;

static void *wrong_thread_fn(void *vp) {
    WrongThreadArg *a = (WrongThreadArg *)vp;
    IbexVal args[3] = { val_i32(0), val_i32(1), val_i32(1000) };
    a->rc = ibex_embed_vm_call(a->foreign_vm, a->slot, args, 3u, 100000u, NULL, NULL);
    return NULL;
}

static void test_affinity_oom_and_panic_recreate(const IbexEmbedTemplate *tmpl) {
    IbexEmbedVm *vm = NULL;
    assert(ibex_embed_vm_new(tmpl, 1024u * 1024u, 100000u, 42u, NULL, NULL, &vm) == IBEX_CALL_OK);
    uint32_t s_pol = 0, s_oom = 0;
    assert(ibex_embed_vm_resolve_global(vm, (const uint8_t *)"evalPolicy", 10u, &s_pol) == IBEX_CALL_OK);
    assert(ibex_embed_vm_resolve_global(vm, (const uint8_t *)"allocOom", 8u, &s_oom) == IBEX_CALL_OK);

    /* 1. Wrong thread call MUST return IBEX_CALL_ERR_THREAD! */
    WrongThreadArg wta = { vm, s_pol, 0 };
    pthread_t th;
    assert(pthread_create(&th, NULL, wrong_thread_fn, &wta) == 0);
    assert(pthread_join(th, NULL) == 0);
    assert(wta.rc == IBEX_CALL_ERR_THREAD);

    /* 2. Exact `evalPolicy` parity check matching `smoke.mjs`! */
    IbexVal ret = {0};
    IbexVal a1[3] = { val_i32(0), val_i32(1), val_i32(1000) };
    assert(ibex_embed_vm_call(vm, s_pol, a1, 3u, 100000u, &ret, NULL) == IBEX_CALL_OK);
    /* tenant 0, amount 1000 -> allow=1, fee=30 -> (30<<1)|1 = 61 */
    assert(ret.tag == IBEX_VAL_I32 && ret.i_or_bits == 61);

    IbexVal a2[3] = { val_i32(1), val_i32(0), val_i32(500) };
    assert(ibex_embed_vm_call(vm, s_pol, a2, 3u, 100000u, &ret, NULL) == IBEX_CALL_OK);
    /* tenant 1, refund(0) -> allow=0, fee=0 -> 0 */
    assert(ret.tag == IBEX_VAL_I32 && ret.i_or_bits == 0);

    /* 3. OOM fault -> synchronous reset -> clean subsequent evalPolicy call! */
    int32_t oom_rc = ibex_embed_vm_call(vm, s_oom, NULL, 0u, 5000000u, NULL, NULL);
    assert(oom_rc == IBEX_CALL_OOM || oom_rc == IBEX_CALL_THROW);
    assert(ibex_embed_vm_reset(vm, tmpl, 100000u, 42u) == IBEX_CALL_OK);
    assert(ibex_embed_vm_call(vm, s_pol, a1, 3u, 100000u, &ret, NULL) == IBEX_CALL_OK);
    assert(ret.tag == IBEX_VAL_I32 && ret.i_or_bits == 61);

    /* 4. Caught Rust panic -> IBEX_CALL_PANIC -> free + recreate VM (never reset panicked VM!) */
    assert(ibex_embed_test_trigger_panic(vm) == IBEX_CALL_PANIC);
    ibex_embed_vm_free(vm);
    vm = NULL;
    assert(ibex_embed_vm_new(tmpl, 1024u * 1024u, 100000u, 42u, NULL, NULL, &vm) == IBEX_CALL_OK);
    assert(ibex_embed_vm_resolve_global(vm, (const uint8_t *)"evalPolicy", 10u, &s_pol) == IBEX_CALL_OK);
    assert(ibex_embed_vm_call(vm, s_pol, a1, 3u, 100000u, &ret, NULL) == IBEX_CALL_OK);
    assert(ret.tag == IBEX_VAL_I32 && ret.i_or_bits == 61);

    ibex_embed_vm_free(vm);
}

/* Test 3: 8 OS threads sharing one immutable `const IbexEmbedTemplate*` concurrently! */
typedef struct {
    const IbexEmbedTemplate *tmpl;
    int tid;
    uint64_t expected_hash;
    uint64_t actual_hash;
} SharedTmplArg;

static void *shared_tmpl_worker(void *vp) {
    SharedTmplArg *a = (SharedTmplArg *)vp;
    /* Each worker creates its own thread-affine VM on THIS thread from the shared immutable tmpl! */
    VmTrace tr = run_solo_vm_trace(a->tmpl, 0x12345678u + (uint64_t)a->tid);
    a->actual_hash = tr.boundary_hash;

    /* Also exercise panic -> free -> recreate from shared template under concurrent load! */
    IbexEmbedVm *vm = NULL;
    assert(ibex_embed_vm_new(a->tmpl, 2u * 1024u * 1024u, 100000u, 99u + (uint64_t)a->tid, NULL, NULL, &vm) == IBEX_CALL_OK);
    assert(ibex_embed_test_trigger_panic(vm) == IBEX_CALL_PANIC);
    ibex_embed_vm_free(vm);
    vm = NULL;
    assert(ibex_embed_vm_new(a->tmpl, 2u * 1024u * 1024u, 100000u, 99u + (uint64_t)a->tid, NULL, NULL, &vm) == IBEX_CALL_OK);
    uint32_t s_pol = 0;
    assert(ibex_embed_vm_resolve_global(vm, (const uint8_t *)"evalPolicy", 10u, &s_pol) == IBEX_CALL_OK);
    IbexVal args[3] = { val_i32(0), val_i32(1), val_i32(12500) };
    IbexVal ret = {0};
    for (int i = 0; i < 200; i++) {
        assert(ibex_embed_vm_call(vm, s_pol, args, 3u, 100000u, &ret, NULL) == IBEX_CALL_OK);
        assert(ret.i_or_bits == ((260 << 1) | 1));
    }
    ibex_embed_vm_free(vm);
    return NULL;
}

static void test_shared_template_8_os_threads(const IbexEmbedTemplate *tmpl) {
    pthread_t ths[8];
    SharedTmplArg args[8];
    for (int i = 0; i < 8; i++) {
        VmTrace expected = run_solo_vm_trace(tmpl, 0x12345678u + (uint64_t)i);
        args[i] = (SharedTmplArg){ tmpl, i, expected.boundary_hash, 0u };
    }
    for (int i = 0; i < 8; i++) {
        assert(pthread_create(&ths[i], NULL, shared_tmpl_worker, &args[i]) == 0);
    }
    for (int i = 0; i < 8; i++) {
        assert(pthread_join(ths[i], NULL) == 0);
        assert(args[i].actual_hash == args[i].expected_hash);
    }
}

int main(int argc, char **argv) {
    int trace_only = (argc > 1 && strcmp(argv[1], "--trace-only") == 0);

    uint8_t *ibc_ptr = NULL;
    size_t ibc_len = 0u;
    assert(ibex_embed_compile_ts((const uint8_t *)GATE30A_TS, strlen(GATE30A_TS), &ibc_ptr, &ibc_len) == IBEX_CALL_OK);
    assert(ibc_ptr != NULL && ibc_len > 68u);

    IbexEmbedTemplate *tmpl = NULL;
    assert(ibex_embed_template_new(ibc_ptr, ibc_len, NULL, &tmpl) == IBEX_CALL_OK);
    /* Immediately free compiled `.ibc` bytes to verify template owns its own copy! */
    ibex_embed_bytes_free(ibc_ptr, ibc_len);

    if (trace_only) {
        VmTrace tr = run_solo_vm_trace(tmpl, UINT64_C(0xCAFEBABE12345678));
        printf("TRACE %016" PRIx64 " %" PRIu64 " %" PRIu64 "\n",
               tr.boundary_hash, tr.total_fuel, tr.total_gc);
        ibex_embed_template_free(tmpl);
        return 0;
    }

    test_affinity_oom_and_panic_recreate(tmpl);
    test_multi_vm_per_thread_isolation(tmpl);
    test_shared_template_8_os_threads(tmpl);

    /* Quick micro-benchmark of pure `ibex_embed_vm_call` latency for `evalPolicy` */
    IbexEmbedVm *bvm = NULL;
    assert(ibex_embed_vm_new(tmpl, 4u * 1024u * 1024u, 100000u, 0u, NULL, NULL, &bvm) == IBEX_CALL_OK);
    uint32_t s_pol = 0;
    assert(ibex_embed_vm_resolve_global(bvm, (const uint8_t *)"evalPolicy", 10u, &s_pol) == IBEX_CALL_OK);
    IbexVal bargs[3] = { val_i32(0), val_i32(1), val_i32(12500) };
    IbexVal bret = {0};
    IbexCallStats bst = {0};
    for (int i = 0; i < 1000; i++) {
        assert(ibex_embed_vm_call(bvm, s_pol, bargs, 3u, 100000u, &bret, &bst) == IBEX_CALL_OK);
    }
    struct timespec t0, t1;
    clock_gettime(CLOCK_MONOTONIC, &t0);
    const int N = 200000;
    for (int i = 0; i < N; i++) {
        int32_t rc = ibex_embed_vm_call(bvm, s_pol, bargs, 3u, 100000u, &bret, &bst);
        if (rc != IBEX_CALL_OK || bret.i_or_bits != 521) return 99;
    }
    clock_gettime(CLOCK_MONOTONIC, &t1);
    double ns_per_call = ((double)(t1.tv_sec - t0.tv_sec) * 1e9 + (double)(t1.tv_nsec - t0.tv_nsec)) / (double)N;
    ibex_embed_vm_free(bvm);

    /* Free template strictly AFTER all VMs are freed! */
    ibex_embed_template_free(tmpl);
    printf("GATE30A_OK evalPolicy_call_ns=%.1f fuel_per_call=%" PRIu64 "\n", ns_per_call, bst.fuel_spent);
    return 0;
}

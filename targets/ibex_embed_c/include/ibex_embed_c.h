/*
 * Gate 3.0a (`LLP 0016 §1.1`): Narrow synchronous C ABI over live `ibex3` (`ibex-vm`).
 *
 * Ownership & Safety Contract:
 * 1. Strict no-retained-pointer copy-in/copy-out invariant: NO call retains any pointer into
 *    caller memory past its return.
 * 2. `IbexEmbedTemplate` is strictly immutable and `Sync` — safe to share read-only across N
 *    worker OS threads for `vm_new` and `vm_reset`.
 * 3. `IbexEmbedVm` is strictly thread-affine — MUST be created via `ibex_embed_vm_new` and
 *    called/reset/freed on the owning thread (`IBEX_CALL_ERR_THREAD` on mismatch).
 * 4. Every export is guarded by `catch_unwind` (`panic = "unwind"`): a caught Rust panic
 *    returns `IBEX_CALL_PANIC`; callers MUST free and recreate the VM rather than calling
 *    `vm_reset` on a panicked instance.
 *
 * @ref LLP 0016#11-decision-1--host-entry-point--synchronous-ibex-embed-c-c-abi — 6-function C ABI
 */

#ifndef IBEX_EMBED_C_H
#define IBEX_EMBED_C_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct IbexEmbedTemplate IbexEmbedTemplate;
typedef struct IbexEmbedVm IbexEmbedVm;

/* Call / API return status codes */
#define IBEX_CALL_OK         0
#define IBEX_CALL_OOF        1  /* Fuel budget exhausted */
#define IBEX_CALL_OOM        2  /* Heap or atom-table out of memory */
#define IBEX_CALL_THROW      3  /* Uncaught JS exception */
#define IBEX_CALL_PANIC      4  /* Caught internal Rust panic -> caller MUST free & recreate VM! */
#define IBEX_CALL_ERR_THREAD 5  /* Called from wrong OS thread (thread-affinity violation) */
#define IBEX_CALL_ERR_ARG    6  /* Invalid pointer, unknown export, or bad .ibc/.ts input */

/* Compact tagged value crossing the synchronous C ABI (copied in/out; zero retained pointers) */
#define IBEX_VAL_UNDEF    0u
#define IBEX_VAL_BOOL     1u
#define IBEX_VAL_I32      2u
#define IBEX_VAL_F64      3u
#define IBEX_VAL_BYTES_RO 4u /* UTF-8 / ASCII string copied into VM heap during call */

typedef struct {
    uint32_t       tag;
    uint32_t       len;      /* byte length for IBEX_VAL_BYTES_RO */
    int64_t        i_or_bits;/* bool (0/1), i32, or f64 IEEE-754 bits */
    const uint8_t *bytes_ptr;/* valid only for duration of ibex_embed_vm_call */
} IbexVal;

typedef struct {
    uint64_t fuel_spent; /* exact deterministic fuel units consumed by this call */
    uint64_t gc_count;   /* cumulative minor_gcs + major_gcs on this VM */
} IbexCallStats;

/* Optional `ibex-aot` function table descriptor passed to template_new (NULL = interp mode) */
typedef struct {
    uint64_t       ibc_hash;
    uint32_t       abi_version;
    uint32_t       num_fns;
    const void    *fns_ptr; /* pointer to `Option<IbexAotFn>` array emitted by ibex-aot */
} IbexEmbedAotTable;

/* Deterministic virtual clock callback returning UTC epoch ms (NULL = HostClock::System) */
typedef int64_t (*IbexClockFn)(void *ctx);

/* 1. Compile/verify `.ibc` bytes into an immutable, Sync `RealmTemplate` (optional AOT table) */
int32_t ibex_embed_template_new(
    const uint8_t           *ibc_ptr,
    size_t                   ibc_len,
    const IbexEmbedAotTable *aot_opt,
    IbexEmbedTemplate      **out_tmpl
);

/* Convenience helper for C tests/harnesses: compile TypeScript/JS source -> `.ibc` buffer
   (free via `ibex_embed_bytes_free`). Production binaries embed precompiled `.ibc`. */
int32_t ibex_embed_compile_ts(
    const uint8_t *src_ptr,
    size_t         src_len,
    uint8_t      **out_ibc_ptr,
    size_t        *out_ibc_len
);
void ibex_embed_bytes_free(uint8_t *ptr, size_t len);

/* 2. Allocate a thread-affine worker `IbexEmbedVm` initialized from immutable `tmpl` */
int32_t ibex_embed_vm_new(
    const IbexEmbedTemplate *tmpl,
    uint32_t                 max_heap_bytes,
    uint64_t                 fuel_budget,
    uint64_t                 det_seed,
    IbexClockFn              clock_fn_opt,
    void                    *clock_ctx,
    IbexEmbedVm            **out_vm
);

/* Resolve a global JS function name once into a cached integer slot (`fn_slot`) on this VM */
int32_t ibex_embed_vm_resolve_global(
    IbexEmbedVm   *vm,
    const uint8_t *name_ptr,
    size_t         name_len,
    uint32_t      *out_fn_slot
);

/* 3. Synchronous run-to-completion call (copy-in/copy-out, zero retained caller pointers) */
int32_t ibex_embed_vm_call(
    IbexEmbedVm   *vm,
    uint32_t       fn_slot,
    const IbexVal *args,
    uint32_t       argc,
    uint64_t       fuel_budget,
    IbexVal       *out_ret,
    IbexCallStats *out_stats
);

/* 4. In-place fault-only `reset_from_template` (reseeds per-VM RNG when det_seed != 0) */
int32_t ibex_embed_vm_reset(
    IbexEmbedVm             *vm,
    const IbexEmbedTemplate *tmpl,
    uint64_t                 fuel_budget,
    uint64_t                 det_seed
);

/* 5. Deterministic forced GC hook for `--platform=sim` (`buggify("gc_tick")`) */
int32_t ibex_embed_vm_force_gc(
    IbexEmbedVm *vm,
    uint64_t    *out_gc_count
);

/* 6. Free VM shell / immutable template (free all VMs strictly before freeing template!) */
void ibex_embed_vm_free(IbexEmbedVm *vm);
void ibex_embed_template_free(IbexEmbedTemplate *tmpl);

/* Test-only hook to verify catch_unwind -> IBEX_CALL_PANIC -> free+recreate recovery path */
int32_t ibex_embed_test_trigger_panic(IbexEmbedVm *vm);

#ifdef __cplusplus
}
#endif

#endif /* IBEX_EMBED_C_H */

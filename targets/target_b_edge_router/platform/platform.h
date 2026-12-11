/*
 * Shared Target B Platform ABI (`LLP 0016 §1.2–§1.3`):
 * Implemented identically by `platform_sim.c` (`--platform=sim`, N logical workers interleaved on
 * 1 deterministic scheduler) and `platform_os.c` (`--platform=os`, N OS threads + round-robin
 * acceptor + epoll + 64B-padded SharedI64 atomics).
 *
 * Strictly domain-agnostic shared state: Platform ABI provides ONLY `SharedI64` atomic slots
 * (`shared_i64_load`, `shared_i64_cas`) + cross-worker shutdown wakeup; ALL HTTP/1.1, HMAC,
 * JSON, tenant-quota CAS logic, and connection state transitions execute in verified Beam!
 *
 * @ref LLP 0016#13-decision-3--plain-value-multi-worker-reactors-domain-agnostic-sharedi64-atomics--honest-dst-scope-closing-neon-2-opus-3 — Platform ABI
 */

#ifndef LASER_TARGET_B_PLATFORM_H
#define LASER_TARGET_B_PLATFORM_H

#include <stdbool.h>
#include <stdint.h>
#include <stddef.h>
#include "conn_machine.h"
#include "ibex_embed_c.h"

#define TB_RX_CAP 4096u
#define TB_TX_CAP 1024u
#define TB_MAX_SLOTS 8u
#define TB_POLICY_FUEL 100000u

/* Exact `a2-edge-router` policy script (`app.ts`) evaluated inside live `ibex-vm` on EVERY valid webhook! */
static const char TB_APP_TS[] =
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
    "function faultSpin(): number { let x = 0; while (true) { x = (x + 1) | 0; } return x; }\n";

/* Flat uniform-ownership connection slot stored inside each worker's `LaserPool` (zero heap per conn!). */
typedef struct {
    int32_t   fd;          /* OS socket fd or sim socket id (`-1` = closed) */
    ConnState state;       /* Beam `ConnState` (`ReadHead`, `ReadBody`, `WriteResp`, `Closing`) */
    uint32_t  rx_filled;
    uint32_t  rx_pos;
    uint8_t   rx_buf[TB_RX_CAP];
    uint8_t   body_scratch[TB_RX_CAP]; /* decoded chunked body scratch when Transfer-Encoding: chunked */
    uint8_t   tx_buf[TB_TX_CAP];
} RouterConnSlot;

/* Domain-agnostic Platform VTable passed to shared `router_drive_conn_rx(...)` */
typedef struct RouterPlatformOps {
    uint64_t (*shared_i64_load)(void *pctx, uint32_t slot);
    bool     (*shared_i64_cas)(void *pctx, uint32_t slot, uint64_t expected, uint64_t desired);
    void     (*request_shutdown)(void *pctx);
    void     (*on_event)(void *pctx, uint32_t worker_id, uint32_t ev_kind, uint32_t code,
                         uint64_t fuel_spent, uint64_t gc_count);
    bool     (*buggify)(void *pctx, uint32_t bug_id);
    void     (*assert_sometimes)(void *pctx, uint32_t cov_id);
} RouterPlatformOps;

/* Coverage point IDs for FoundationDB-style `assert_sometimes!` ledger (`Gate 3.2`) */
#define TB_COV_HEALTH_200     0u
#define TB_COV_WEBHOOK_200    1u
#define TB_COV_BAD_SIG_401    2u
#define TB_COV_BAD_JSON_400   3u
#define TB_COV_RATE_LIMIT_429 4u
#define TB_COV_NOT_FOUND_404  5u
#define TB_COV_PARTIAL_SPLIT  6u
#define TB_COV_CAS_RETRY      7u
#define TB_COV_VM_FAULT_RESET 8u
#define TB_COV_MID_CANCEL     9u
#define TB_COV_SHUTDOWN_DRAIN 10u
#define TB_COV_COUNT          11u

/* Buggify fault point IDs (`--platform=sim` only) */
#define TB_BUG_CAS_CONTEND    0u
#define TB_BUG_VM_LOW_FUEL    1u
#define TB_BUG_FORCE_GC       2u
#define TB_BUG_SHORT_WRITE    3u

/* Shared plain-value worker reactor state (zero globals, zero thread-locals!). */
typedef struct {
    uint32_t                 worker_id;
    const IbexEmbedTemplate *tmpl;
    IbexEmbedVm             *vm;
    uint32_t                 eval_policy_slot;
    uint32_t                 fault_spin_slot;
    uint64_t                 vm_seed;
    const uint8_t           *secret_ptr;
    uint32_t                 secret_len;
    const RouterPlatformOps *ops;
    void                    *pctx;
    uint64_t                 vm_faults_reset;
    uint64_t                 reqs_served;
} RouterWorker;

/* Shared worker-atomic synchronous VM call + fault reset + Beam `ConnMachine` driver!
   Called IDENTICALLY by `platform_sim.c` and `platform_os.c`! */
static inline uint32_t router_worker_drive_rx(RouterWorker *w, RouterConnSlot *slot) {
    /* Compact consumed prefix before stepping if needed */
    if (slot->rx_pos > 0u) {
        uint32_t rem = slot->rx_filled - slot->rx_pos;
        if (rem > 0u) memmove(slot->rx_buf, slot->rx_buf + slot->rx_pos, rem);
        slot->rx_filled = rem;
        slot->rx_pos = 0u;
    }

    LaserSliceU8 rx_sl = { slot->rx_buf, TB_RX_CAP };
    LaserSliceU8 sec_sl = { w->secret_ptr, w->secret_len };
    LaserMutSliceU8 scratch_sl = { slot->body_scratch, TB_RX_CAP };
    LaserMutSliceU8 tx_sl = { slot->tx_buf, TB_TX_CAP };
    StepAction act = {0};

    uint32_t st = laser_step_conn_rx(&slot->state, rx_sl, slot->rx_filled, sec_sl, scratch_sl, tx_sl, &act);
    if (st != LASER_OK) {
        slot->state.phase = 3u;
        return 4u; /* ACT_CLOSE */
    }
    slot->state = act.conn;

    if (act.action == 0u /* ACT_WAIT_READ */) {
        if (w->ops->assert_sometimes && slot->rx_filled > 0u) {
            w->ops->assert_sometimes(w->pctx, TB_COV_PARTIAL_SPLIT);
        }
        return 0u;
    }
    if (act.action == 4u /* ACT_CLOSE */) {
        return 4u;
    }
    if (act.action == 1u /* ACT_WAIT_WRITE */ || act.action == 5u /* ACT_SHUTDOWN_AFTER_WRITE */) {
        slot->rx_pos += act.consume_rx_bytes;
        if (w->ops->assert_sometimes) {
            if (act.resp_id == 0u) w->ops->assert_sometimes(w->pctx, TB_COV_HEALTH_200);
            else if (act.resp_id == 1u) w->ops->assert_sometimes(w->pctx, TB_COV_NOT_FOUND_404);
        }
        if (act.action == 5u) {
            if (w->ops->assert_sometimes) w->ops->assert_sometimes(w->pctx, TB_COV_SHUTDOWN_DRAIN);
            w->ops->request_shutdown(w->pctx);
        }
        if (w->ops->on_event) w->ops->on_event(w->pctx, w->worker_id, 1u, act.resp_id, 0u, 0u);
        w->reqs_served += 1u;
        return 1u;
    }

    /* ACT_ACQUIRE_SLOT (2): valid `/webhook/<tenant>` request — run verified Beam auth + JSON! */
    uint32_t body_off = slot->state.body_off;
    uint32_t body_len = slot->state.content_len;
    uint32_t sig_off = slot->state.sig_off;
    uint32_t sig_len = slot->state.sig_len;
    LaserSliceU8 body_sl = {
        slot->state.is_chunked ? slot->body_scratch : (slot->rx_buf + body_off),
        body_len
    };
    LaserSliceU8 sig_sl = {
        (sig_off + sig_len <= slot->rx_filled) ? (slot->rx_buf + sig_off) : slot->rx_buf,
        (sig_off + sig_len <= slot->rx_filled) ? sig_len : 0u
    };

    StepAction auth_act = {0};
    st = laser_step_webhook_auth_and_json(&slot->state, sec_sl, body_sl, sig_sl, tx_sl, &auth_act);
    if (st != LASER_OK) {
        slot->state.phase = 3u;
        return 4u;
    }
    slot->state = auth_act.conn;
    if (auth_act.action != 3u /* ACT_CALL_VM */) {
        slot->rx_pos += act.consume_rx_bytes;
        if (w->ops->assert_sometimes) {
            if (auth_act.resp_id == 2u) w->ops->assert_sometimes(w->pctx, TB_COV_BAD_SIG_401);
            else if (auth_act.resp_id == 3u) w->ops->assert_sometimes(w->pctx, TB_COV_BAD_JSON_400);
        }
        if (w->ops->on_event) w->ops->on_event(w->pctx, w->worker_id, 2u, auth_act.resp_id, 0u, 0u);
        w->reqs_served += 1u;
        return 1u;
    }

    /* Shared-state CAS loop driven by Beam `laser_rate_limit_cas_step` over domain-agnostic `SharedI64`! */
    uint32_t rate_ok = 0u;
    uint32_t slot_id = auth_act.cas_slot & 3u;
    for (;;) {
        uint64_t cur = w->ops->shared_i64_load(w->pctx, slot_id);
        uint32_t allow_cas = 0u;
        (void)laser_rate_limit_cas_step(slot->state.route, cur, &allow_cas);
        if (allow_cas == 0u) {
            rate_ok = 0u;
            break;
        }
        if (w->ops->buggify && w->ops->buggify(w->pctx, TB_BUG_CAS_CONTEND)) {
            if (w->ops->assert_sometimes) w->ops->assert_sometimes(w->pctx, TB_COV_CAS_RETRY);
            continue;
        }
        if (w->ops->shared_i64_cas(w->pctx, slot_id, cur, cur + 1u)) {
            rate_ok = 1u;
            break;
        }
        if (w->ops->assert_sometimes) w->ops->assert_sometimes(w->pctx, TB_COV_CAS_RETRY);
    }

    /* Worker-atomic synchronous VM call + immediate fault reset (`LLP 0016 §1.2`)! */
    uint32_t vm_ok = 0u;
    int32_t packed_res = 0;
    IbexCallStats vm_stats = {0};
    if (rate_ok != 0u) {
        if (w->ops->buggify && w->ops->buggify(w->pctx, TB_BUG_FORCE_GC)) {
            uint64_t gcs = 0u;
            (void)ibex_embed_vm_force_gc(w->vm, &gcs);
        }
        uint64_t fuel = TB_POLICY_FUEL;
        uint32_t call_slot = w->eval_policy_slot;
        uint32_t call_argc = 3u;
        if (w->ops->buggify && w->ops->buggify(w->pctx, TB_BUG_VM_LOW_FUEL)) {
            fuel = 256u;
            call_slot = w->fault_spin_slot; /* real JS OOF loop -> atomic worker VM reset! */
            call_argc = 0u;
        }
        IbexVal args[3] = {
            { IBEX_VAL_I32, 0u, (int64_t)slot->state.route, NULL },
            { IBEX_VAL_I32, 0u, (int64_t)slot->state.event_code, NULL },
            { IBEX_VAL_I32, 0u, (int64_t)slot->state.amount, NULL },
        };
        IbexVal ret = {0};
        int32_t vrc = ibex_embed_vm_call(w->vm, call_slot, args, call_argc, fuel, &ret, &vm_stats);
        if (vrc == IBEX_CALL_OK && ret.tag == IBEX_VAL_I32) {
            vm_ok = 1u;
            packed_res = (int32_t)ret.i_or_bits;
        } else {
            /* Fault-only atomic VM recovery strictly inside WorkerState! */
            w->vm_faults_reset += 1u;
            if (w->ops->assert_sometimes) w->ops->assert_sometimes(w->pctx, TB_COV_VM_FAULT_RESET);
            if (vrc == IBEX_CALL_PANIC) {
                ibex_embed_vm_free(w->vm);
                w->vm = NULL;
                (void)ibex_embed_vm_new(w->tmpl, 4u * 1024u * 1024u, TB_POLICY_FUEL, w->vm_seed, NULL, NULL, &w->vm);
                (void)ibex_embed_vm_resolve_global(w->vm, (const uint8_t *)"evalPolicy", 10u, &w->eval_policy_slot);
            } else {
                (void)ibex_embed_vm_reset(w->vm, w->tmpl, TB_POLICY_FUEL, w->vm_seed);
            }
            vm_ok = 0u;
        }
    }

    StepAction fin_act = {0};
    st = laser_step_webhook_finish_policy(&slot->state, rate_ok, vm_ok, packed_res, body_sl, tx_sl, &fin_act);
    if (st != LASER_OK) {
        slot->state.phase = 3u;
        return 4u;
    }
    slot->state = fin_act.conn;
    slot->rx_pos += act.consume_rx_bytes;

    if (w->ops->assert_sometimes) {
        if (fin_act.resp_id == 0u) w->ops->assert_sometimes(w->pctx, TB_COV_WEBHOOK_200);
        else if (fin_act.resp_id == 4u) w->ops->assert_sometimes(w->pctx, TB_COV_RATE_LIMIT_429);
    }
    if (w->ops->on_event) {
        w->ops->on_event(w->pctx, w->worker_id, 3u, fin_act.resp_id, vm_stats.fuel_spent, vm_stats.gc_count);
    }
    w->reqs_served += 1u;
    return 1u; /* ACT_WAIT_WRITE */
}

#endif /* LASER_TARGET_B_PLATFORM_H */

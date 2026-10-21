#ifndef FIRE_PAGE_STORE_H
#define FIRE_PAGE_STORE_H
#include <stdint.h>
#include <stdio.h>
#ifdef __cplusplus
extern "C" {
#endif
/* Experimental single-threaded C ABI; host must serialize calls and not unwind callbacks. */
typedef enum { PS_OK, PS_IO, PS_OOM, PS_FORMAT, PS_CAPACITY, PS_BUSY, PS_STALE,
               PS_ALIAS, PS_REENTRY, PS_STATE, PS_NOT_FOUND } ps_error;
typedef enum { PS_CALLBACK, PS_SCOPED, PS_DIRECT } ps_style;
typedef struct {
  const char *fault_kind;
  uint64_t fault_at, fault_count, fault_triggered;
  int persistent;
  const char *fault_site;
  FILE *trace;
  uint64_t trace_seq, stop_after, crash_at;
  const char *bug;
  uint64_t allocations, allocation_bytes, live_allocations, live_bytes, peak_bytes;
  uint64_t owned_fds, reads, writes, read_bytes, write_bytes, syncs, truncates;
  uint64_t page_lookups, cache_hits, evictions, reservations, validations;
  uint64_t splits, access_payload_copies, algorithm_record_copy_bytes, journal_copy_bytes, recovery_copy_bytes;
} ps_env;
typedef struct ps_store ps_store;
typedef struct { ps_store *owner; uint64_t serial, last; int started, live; } ps_cursor;
typedef ps_error (*ps_row_fn)(void *, uint64_t, uint64_t);
void ps_env_init(ps_env *env);
const char *ps_error_name(ps_error error);
ps_error ps_open(ps_env *env, const char *directory, int create, ps_style style, ps_store **out);
ps_error ps_begin(ps_store *store);
ps_error ps_insert(ps_store *store, uint64_t key, uint64_t value);
ps_error ps_lookup(ps_store *store, uint64_t key, uint64_t *value);
ps_error ps_scan(ps_store *store, ps_row_fn callback, void *context);
ps_error ps_commit(ps_store *store);
ps_error ps_rollback(ps_store *store);
/* A refusal/error retains *store and all still-owned resources. Retry is supported. */
ps_error ps_close(ps_store **store);
/* 0 idle, 1 active, 2 poisoned/requires rollback, 3 commit uncertain/reopen only. */
int ps_tx_state(const ps_store *store);
ps_error ps_cursor_open(ps_store *store, ps_cursor *cursor);
ps_error ps_cursor_next(ps_cursor *cursor, uint64_t *key, uint64_t *value);
void ps_cursor_close(ps_cursor *cursor);
ps_error ps_access_selftest(ps_store *store, unsigned *passed, unsigned *failed);
#ifdef __cplusplus
}
#endif
#endif

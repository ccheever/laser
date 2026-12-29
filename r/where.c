// What `laser.py where` puts beside a program (where.py). A thread of its own stops each one that runs some thousand times a second and looks where it is.
// With COUNT it is asked instead by what copies and what gives memory, so those numbers are exact. Only for a Mac with Arm64.
#include <fcntl.h>
#include <mach/mach.h>
#include <mach/mach_time.h>
#include <os/lock.h>
#include <malloc/malloc.h>
#include <pthread.h>
#include <stdlib.h>
#include <sys/mman.h>
#include <unistd.h>
#undef memcpy
#undef memmove
typedef unsigned long U;
extern const unsigned where_at[], where_in[], where_many;                  // at which offset each part of the code begins, and in which function it is
extern char *const where_from;
enum { DEEP = 500, SLOTS = 1 << 20, POOL = 1 << 28 };
typedef struct { U hash, much, times; unsigned kind, at, n, _; } Slot;
static Slot *slots;
static unsigned *pool, used, filled;
static U lost;
static __thread U low, top;                                                // the stack that is looked at

static unsigned find(U pc) {                                               // the part that this belongs to, from 1, or 0
  U off = pc - (U)where_from, lo = 0, hi = where_many;
  if (pc < (U)where_from || off >= where_at[hi]) return 0;
  while (hi - lo > 1) { U mid = (lo + hi) / 2; if (where_at[mid] <= off) lo = mid; else hi = mid; }
  return (unsigned)lo + 1;
}
static void stack_of(pthread_t t) { top = (U)pthread_get_stackaddr_np(t), low = top - pthread_get_stacksize_np(t); }
static int on_stack(U p) { return p >= low && p + 16 <= top && !(p & 7); }
static unsigned walk(U pc, U lr, U fp, unsigned *to) {
  const U bits = (1ul << 47) - 1;
  unsigned n = 0, here = find(pc), up = find((lr & bits) - 4);
  if (here) to[n++] = here;
  // who has no frame of its own yet is only known to the link register. If that leads into the same function, it is left from an earlier call
  if (up && !(on_stack(fp) && (((U *)fp)[1] & bits) == (lr & bits)) && !(here && where_in[here - 1] == where_in[up - 1])) to[n++] = up;
  while (on_stack(fp) && n < DEEP) {
    if ((up = find((((U *)fp)[1] & bits) - 4))) to[n++] = up;
    U next = *(U *)fp;
    if (next <= fp) break;
    fp = next;
  }
  return n;
}
static void note(unsigned kind, U much, const unsigned *ids, unsigned n) {
  U h = 1469598103934665603ul + kind;
  for (unsigned i = 0; i < n; i++) h = (h ^ ids[i]) * 1099511628211ul;
  h |= 1;
  Slot *s = slots + (h >> 20) % SLOTS;
  while (s->hash && s->hash != h) if (++s == slots + SLOTS) s = slots;
  if (!s->hash) {
    if (filled > SLOTS / 4 * 3 || used + n > POOL) { lost += much; return; }
    *s = (Slot){.hash = h, .kind = kind, .at = used, .n = n};
    for (unsigned i = 0; i < n; i++) pool[used++] = ids[i];
    filled++;
  }
  s->much += much, s->times++;
}
static void *fresh(U n) { return mmap(0, n, PROT_READ | PROT_WRITE, MAP_ANON | MAP_PRIVATE | MAP_NORESERVE, -1, 0); }

#ifdef COUNT
static void begin(void) {}
static void end(void) {}
__attribute__((noinline)) static void counts(unsigned kind, U n, U lr, U fp) {
  static unsigned ids[DEEP + 2];
  static os_unfair_lock one = OS_UNFAIR_LOCK_INIT;
  if (!slots || !n) return;
  if (!top) stack_of(pthread_self());
  os_unfair_lock_lock(&one);
  note(kind, n, ids, walk(lr - 4, lr, fp, ids));
  os_unfair_lock_unlock(&one);
}
#define HERE (U)__builtin_return_address(0), *(U *)__builtin_frame_address(0)
#define OURS __attribute__((visibility("hidden")))
void *__memmove_chk(void *, const void *, size_t, size_t);
static void *(*volatile theirs)(void *, const void *, size_t, size_t) = __memmove_chk;     // called by its name, Clang makes a call of `memmove` of it, and that is the one below
OURS void *memcpy(void *to, const void *from, size_t n) { counts(1, n, HERE); return theirs(to, from, n, -1ul); }
OURS void *memmove(void *to, const void *from, size_t n) { counts(1, n, HERE); return theirs(to, from, n, -1ul); }
OURS void *malloc(size_t n) { counts(2, n, HERE); return malloc_zone_malloc(malloc_default_zone(), n); }
OURS void *calloc(size_t n, size_t m) { counts(2, n * m, HERE); return malloc_zone_calloc(malloc_default_zone(), n, m); }
OURS void *realloc(void *p, size_t n) { counts(2, n, HERE); return malloc_zone_realloc(malloc_default_zone(), p, n); }
#else
static pthread_t watcher;
static volatile int over;
static void *watch(void *_) {
  static unsigned ids[DEEP + 2];
  mach_timebase_info_data_t t;
  mach_timebase_info(&t);
  unsigned r = 12345;
  U at = mach_absolute_time();
  pthread_set_qos_class_self_np(QOS_CLASS_USER_INTERACTIVE, 0);
  mach_port_t me = mach_thread_self(), *all = 0;
  mach_msg_type_number_t many = 0;
  for (unsigned turn = 0; !over; turn++) {
    if (turn % 32 == 0) {                                                  // there may be new ones
      for (unsigned i = 0; i < many; i++) mach_port_deallocate(mach_task_self(), all[i]);
      if (all) vm_deallocate(mach_task_self(), (vm_address_t)all, many * sizeof *all);
      if (task_threads(mach_task_self(), &all, &many)) all = 0, many = 0;
    }
    r = r * 1103515245 + 12345;                                            // never in step with a loop of the program
    U now, ns = 150000 + (r >> 16) % 200000;
    mach_wait_until(at += ns * t.denom / t.numer);
    if ((now = mach_absolute_time()) > at) at = now;
    for (unsigned i = 0; i < many && !over; i++) {
      thread_basic_info_data_t info;
      mach_msg_type_number_t k = THREAD_BASIC_INFO_COUNT, n = ARM_THREAD_STATE64_COUNT;
      pthread_t t = all[i] == me ? 0 : pthread_from_mach_thread_np(all[i]);
      if (!t || thread_info(all[i], THREAD_BASIC_INFO, (thread_info_t)&info, &k) || info.run_state != TH_STATE_RUNNING) continue;      // who waits costs nothing
      stack_of(t);
      if (thread_suspend(all[i])) continue;
      arm_thread_state64_t s;
      if (!thread_get_state(all[i], ARM_THREAD_STATE64, (thread_state_t)&s, &n))
        note(0, 1, ids, walk(arm_thread_state64_get_pc(s), arm_thread_state64_get_lr(s), arm_thread_state64_get_fp(s), ids));
      thread_resume(all[i]);
    }
  }
  return 0;
}
static void begin(void) { pthread_create(&watcher, 0, watch, 0); }
static void end(void) { over = 1, pthread_join(watcher, 0); }
#endif

static void finish(void) {
  end();
  int f = open(getenv("WHERE_TO"), O_WRONLY | O_APPEND | O_CREAT, 0600);
  for (Slot *s = slots, *e = s + SLOTS; s < e; s++) if (s->hash) {
    U head[4] = {s->kind, s->much, s->times, s->n};
    write(f, head, sizeof head), write(f, pool + s->at, s->n * 4ul);
  }
  U head[4] = {3, lost, 0, 0};
  write(f, head, sizeof head), close(f);
}
__attribute__((constructor)) static void start(void) {
  if (!getenv("WHERE_TO")) return;
  pool = fresh(POOL * 4ul), slots = fresh(SLOTS * sizeof(Slot));
  atexit(finish), begin();
}

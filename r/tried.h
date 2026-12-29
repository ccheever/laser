/* `build --tried`: what is closed stops whoever touches it. AddressSanitizer watches, and this says who closed what, by names, without asking a program for lines. */
#if !defined __has_feature || !__has_feature(address_sanitizer)
#error "what --tried builds has to be compiled with -fsanitize=address"
#endif
#include <sanitizer/asan_interface.h>
#include <execinfo.h>
#ifndef LASER_TRIED
#define LASER_TRIED
enum { TRIED_LAST = 1 << 16 };
typedef struct { const char *at, *who; unsigned long long n; } Closed_;
__attribute__((weak)) Closed_ laser_closed_[TRIED_LAST];                    // the last ones, one behind the other. Older ones are closed too, only nobody can say by whom
__attribute__((weak)) unsigned long long laser_closings_;
__attribute__((weak, no_sanitize("address"))) void laser_touched_(const char *said) {
  const char *p = (const char *)__asan_get_report_address(); (void)said;
  fprintf(stderr, "\nstopped: %s %llu bytes that are closed, at %p\n", __asan_get_report_access_type() ? "writes" : "reads", (unsigned long long)__asan_get_report_access_size(), (const void *)p);
  unsigned long long far = 0; while (far < 4096 && __asan_address_is_poisoned(p - far)) far++;       // most mistakes begin right behind something
  if (far && far < 4096) fprintf(stderr, "that is %llu bytes behind the end of what is open before it\n", far - 1);
  unsigned long long n = __atomic_load_n(&laser_closings_, __ATOMIC_RELAXED); int found = 0;
  for (unsigned long long i = n; i-- && n - i <= TRIED_LAST;) {
    Closed_ c = laser_closed_[i % TRIED_LAST];
    if (p >= c.at && p < c.at + c.n) { fprintf(stderr, "closed by %s, %llu bytes from %p on, %llu closings ago\n", c.who, c.n, (const void *)c.at, n - i - 1); found = 1; break; }
  }
  if (!found) fprintf(stderr, "nobody closed it among the last %d closings\n", (int)TRIED_LAST);
  void *back[40]; int k = backtrace(back, 40); char **names = backtrace_symbols(back, k);
  for (int i = 0; names && i < k; i++) if (!strstr(names[i], "asan") && !strstr(names[i], "laser_touched_")) fprintf(stderr, "  %s\n", names[i]);
  fflush(stderr);
}
__attribute__((weak, constructor)) void laser_tried_(void) { __asan_set_error_report_callback(laser_touched_); }
#endif
static inline void poison_(const void *p, unsigned long long n, const char *who) {
  if (!n) return;
  laser_closed_[__atomic_fetch_add(&laser_closings_, 1, __ATOMIC_RELAXED) % TRIED_LAST] = (Closed_){ (const char *)p, who, n };
  __asan_poison_memory_region(p, n);
}
__attribute__((unused, noinline, no_sanitize("address"))) static void overread_(void *to, const void *from, unsigned long long n) { for (unsigned long long i = 0; i < n; i++) ((volatile char *)to)[i] = ((const volatile char *)from)[i]; }
static inline void unpoison_(const void *p, unsigned long long n) { if (n) __asan_unpoison_memory_region(p, n); }
/* What a run did, for `show FILE --runs FOLDER`: a file in the folder that LASER_RUNS names, also if the program is stopped. One line for each arm, how often it was taken,
   and one for each sum (`+%`, `-%`, `*%`) that went round, how often, and the first two numbers. All runs of the same program are added up in one file, so a million runs take no more room than one. */
#include <fcntl.h>
#include <sys/file.h>
#include <unistd.h>
#ifndef LASER_RUNS_
#define LASER_RUNS_
enum { MARK_, ADD_, TELL_ };                                                // which program it is, add what the file says to our own, and write all of it
typedef struct Tell_ { unsigned long long (*tell)(FILE *, int, unsigned long long); struct Tell_ *next; } Tell_;   // one for each C file that comes from Laser S
typedef struct { const char *const *files; unsigned at; unsigned long long n; } Went_;
__attribute__((weak)) Tell_ *laser_tells_;
__attribute__((weak, destructor)) void laser_runs_(void) {
  Tell_ *t = __atomic_exchange_n(&laser_tells_, 0, __ATOMIC_ACQ_REL); const char *to = getenv("LASER_RUNS"); if (!t || !to) return;
  unsigned long long mark = 14695981039346656037ull, runs = 0; for (Tell_ *x = t; x; x = x->next) mark = x->tell(0, MARK_, mark);
  char name[1200], new[1200], lock[1200]; snprintf(name, sizeof name, "%s/%016llx.run", to, mark); snprintf(new, sizeof new, "%s/%016llx.new", to, mark); snprintf(lock, sizeof lock, "%s/%016llx.lock", to, mark);
  int one = open(lock, O_CREAT | O_RDWR | O_CLOEXEC, 0666); if (one < 0 || flock(one, LOCK_EX)) return;
  FILE *f = fopen(name, "r"); if (f) { if (fscanf(f, "%llu runs\n", &runs) == 1) for (Tell_ *x = t; x; x = x->next) x->tell(f, ADD_, 0); fclose(f); }
  if ((f = fopen(new, "w"))) { fprintf(f, "%llu runs\n", runs + 1); for (; t; t = t->next) t->tell(f, TELL_, 0); if (fclose(f) || rename(new, name)) unlink(new); }
  close(one);
}
#endif
#ifdef __APPLE__
#define WENT_IN "__DATA,laser_went"
extern Went_ went_from_ __asm("section$start$__DATA$laser_went"), went_to_ __asm("section$end$__DATA$laser_went");
#else
#define WENT_IN "laser_went"
extern Went_ went_from_ __asm("__start_laser_went"), went_to_ __asm("__stop_laser_went");
#endif
#define WENT(at) ({ static Went_ w_ __attribute__((section(WENT_IN), no_sanitize("address"))) = { files, at, 0 }; __atomic_fetch_add(&w_.n, 1, __ATOMIC_RELAXED); (void)0; })
#define ROUND(t, how, x, y, at, near) ({ t x_ = (t)(x), y_ = (t)(y), z_; if (__builtin_##how##_overflow(x_, y_, &z_)) went_round_(at, near, (unsigned long long)x_, (unsigned long long)y_, *#how == 'a' ? '+' : *#how == 's' ? '-' : '*', (t)-1 < 0); z_; })
typedef struct { int at; unsigned long long n, near, x, y; char op, sign; } Round_;
static const char *const files[];
static Round_ rounds_[1 << 14];
__attribute__((unused, noinline, no_sanitize("address"))) static Round_ *round_of_(int at, unsigned long long x, unsigned long long y, char op, char sign) {
  for (unsigned i = (unsigned)at * 2654435761u >> 18, k = 0; k < 1 << 14; k++, i = (i + 1) & 16383) {
    int had = __atomic_load_n(&rounds_[i].at, __ATOMIC_RELAXED);
    if (!had && __atomic_compare_exchange_n(&rounds_[i].at, &had, at, 0, __ATOMIC_RELAXED, __ATOMIC_RELAXED)) had = at, rounds_[i].x = x, rounds_[i].y = y, rounds_[i].op = op, rounds_[i].sign = sign;
    if (had == at) return &rounds_[i];
  }
  return 0;
}
__attribute__((unused, noinline, no_sanitize("address"))) static void went_round_(int at, int near, unsigned long long x, unsigned long long y, char op, char sign) {
  Round_ *r = round_of_(at, x, y, op, sign); if (r) __atomic_fetch_add(near ? &r->near : &r->n, 1, __ATOMIC_RELAXED);
}
__attribute__((no_sanitize("address"))) static unsigned long long tell_(FILE *f, int what, unsigned long long mark) {
  unsigned arms = 0, many = 0; Went_ *w;
  for (w = &went_from_; w < &went_to_; w++) if (w->files == files) arms++, mark = (mark ^ w->at) * 1099511628211ull;
  if (what == MARK_) { for (const char *c = files[0]; *c; c++) mark = (mark ^ (unsigned char)*c) * 1099511628211ull; return mark; }
  if (what == ADD_) {
    unsigned had; if (fscanf(f, "%u arms %u sums\n", &had, &many) != 2 || had != arms) return 0;
    unsigned long long n, near, x, y; unsigned at, sign; char op;
    for (w = &went_from_; w < &went_to_; w++) if (w->files == files && fscanf(f, "%*s %*u %llu\n", &n) == 1) w->n += n;
    while (many-- && fscanf(f, "%*s %*s %*s %*s %llu %llu %u %llu %c %llu %u\n", &n, &near, &at, &x, &op, &y, &sign) == 7) { Round_ *r = round_of_(at, x, y, op, (char)sign); if (r) r->n += n, r->near += near; }
    return 0;
  }
  for (int i = 0; i < 1 << 14; i++) many += rounds_[i].at != 0;
  fprintf(f, "%u arms %u sums\n", arms, many);
  for (w = &went_from_; w < &went_to_; w++) if (w->files == files) fprintf(f, PLACE " %u %llu\n", PLACE_OF((int)(w->at & 0xffffff)), w->at >> 24, w->n);
  for (int i = 0; i < 1 << 14; i++) if (rounds_[i].at) {
    Round_ r = rounds_[i]; fprintf(f, PLACE " ", PLACE_OF(r.at)); fprintf(f, r.sign ? "%lld %c%% %lld" : "%llu %c%% %llu", r.x, r.op, r.y); fprintf(f, " %llu %llu %d %llu %c %llu %d\n", r.n, r.near, r.at, r.x, r.op, r.y, r.sign);
  }
  return 0;
}
__attribute__((constructor)) static void will_tell_(void) { static Tell_ t = { tell_, 0 }; t.next = laser_tells_; laser_tells_ = &t; __sanitizer_set_death_callback(laser_runs_); }
#define TOLD() laser_runs_()                                                // a check that fails ends the program, and what it did until then counts

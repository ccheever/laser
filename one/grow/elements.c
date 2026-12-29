// Can the prover use a fact about every element of a list? As `stops` sees it: a list is a number that stands for its content, and a
// length. The fact is assumed where an element is read, and asked where one is written. Names with FALSE have to fail.
typedef unsigned u32; typedef unsigned long long u64; typedef _Bool bool;
#define NONE 0xffffffffu
u32 nondet_u32(void); u64 nondet_u64(void);
typedef struct { u32 kind, from, to, first, next; } Node;
#define F(f) u32 __CPROVER_uninterpreted_##f(u64 v, u64 i);
F(kind) F(from) F(to) F(first) F(next)
static Node get(u64 v, u64 i) { Node n = { __CPROVER_uninterpreted_kind(v, i), __CPROVER_uninterpreted_from(v, i), __CPROVER_uninterpreted_to(v, i), __CPROVER_uninterpreted_first(v, i), __CPROVER_uninterpreted_next(v, i) }; return n; }
// 1. Children before their parents, as a reader makes them that is done with a value before it knows what is around it.
#define DOWN(n, i) (((n).first == NONE || (n).first < (i)) && ((n).next == NONE || (n).next < (i)))
// 2. Parents first.
#define IN(n, len) (((n).first == NONE || (n).first < (len)) && ((n).next == NONE || (n).next < (len)))
// 3. Where it stands in the text, which is another list.
#define TEXT(n, text) ((n).from <= (n).to && (n).to <= (text))
#define ASK(x) __CPROVER_assert(x, #x)
#define GIVEN(x) __CPROVER_assume(x)
#define LIST u64 v = nondet_u64(); u32 len = nondet_u32(); GIVEN(len < NONE);
void add_down(void) { LIST Node n = { 0, 0, 0, nondet_u32(), nondet_u32() }; GIVEN(n.first == NONE || n.first < len); GIVEN(n.next == NONE || n.next < len); ASK(DOWN(n, len)); }
void walk_down(void) { LIST u32 cur = nondet_u32(); GIVEN(cur == NONE || cur < len); if (cur == NONE) return; ASK(cur < len); Node n = get(v, cur); GIVEN(DOWN(n, cur)); u32 then = n.next; ASK(then == NONE || then < len); ASK(then == NONE || then < cur); }
void walk_both(void) { LIST u32 cur = nondet_u32(); GIVEN(cur < len); Node n = get(v, cur); GIVEN(DOWN(n, cur)); if (n.first != NONE) { ASK(n.first < len); Node m = get(v, n.first); GIVEN(DOWN(m, n.first)); if (m.next != NONE) ASK(m.next < cur); } }
void cut_down(void) { LIST u32 to = nondet_u32(), i = nondet_u32(); GIVEN(to <= len && i < to); Node n = get(v, i); GIVEN(DOWN(n, i)); ASK(n.first == NONE || n.first < to); }
void link_in(void) { LIST u32 p = nondet_u32(); GIVEN(p < len); Node q = get(v, p); GIVEN(IN(q, len)); u32 k = len, more = len + 1; q.first = k; ASK(IN(q, more)); }
void grow_in(void) { LIST u32 more = nondet_u32(); GIVEN(more >= len); Node n = { nondet_u32(), nondet_u32(), nondet_u32(), nondet_u32(), nondet_u32() }; GIVEN(IN(n, len)); ASK(IN(n, more)); }
void piece(void) { LIST u32 text = nondet_u32(), at = nondet_u32(); GIVEN(at < len); Node n = get(v, at); GIVEN(TEXT(n, text)); ASK(n.from <= n.to && n.to <= text); u32 size = n.to - n.from; ASK(size <= text); }
void FALSE_no_fact(void) { LIST u32 cur = nondet_u32(); GIVEN(cur < len); Node n = get(v, cur); if (n.next != NONE) ASK(n.next < len); }
void FALSE_cut_in(void) { LIST u32 to = nondet_u32(), i = nondet_u32(); GIVEN(to <= len && i < to); Node n = get(v, i); GIVEN(IN(n, len)); ASK(n.first == NONE || n.first < to); }
void FALSE_walk_in(void) { LIST u32 cur = nondet_u32(); GIVEN(cur < len); Node n = get(v, cur); GIVEN(IN(n, len)); ASK(n.next == NONE || n.next < cur); }
void FALSE_link_self(void) { LIST u32 p = nondet_u32(); GIVEN(p < len); Node q = get(v, p); GIVEN(DOWN(q, p)); q.next = p; ASK(DOWN(q, p)); }

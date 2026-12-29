// Runs instructions on this processor, for `arm.py`. States come from the same seeds as in `blocks/Blocks/Try.lean`, and what is printed is
// the same number, if the processor does what the model says.
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef uint64_t u64;
typedef struct { u64 x[31], flags, v[64], m[64], pad; } State;

static u64 next(u64 *g) {
	u64 z = *g += 0x9E3779B97F4A7C15;
	z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9;
	z = (z ^ (z >> 27)) * 0x94D049BB133111EB;
	return z ^ (z >> 31);
}
static void values(u64 *to, int n, u64 *g) {
	static const u64 edges[5] = {0, 1, 127, 128, 255};
	u64 was = 0;
	for (int k = 0; k < n; k++) {
		u64 a = next(g), b = next(g), v = b;
		switch (a % 10) {
		case 0: v = 0; break;
		case 1: v = ~0ull; break;
		case 2: v = b & 255; break;
		case 3: v = 1ull << 63; break;
		case 4: v = (b & 255) * 0x0101010101010101; break;
		case 5: v = b % 5 - 2; break;
		case 6: v = 0; for (int j = 0; j < 8; j++) v |= edges[(b >> (8 * j)) % 5] << (8 * j); break;
		case 7: v = was; break;
		}
		to[k] = was = v;
	}
}

typedef void Run(State *);
typedef struct { Run *run; int ptr, start, idx, bytes, states, pad; } Test;
extern Test tests[];
extern int count;

static void make(State *s, const Test *t, u64 seed) {
	values(s->x, 31, &seed);
	s->flags = next(&seed) % 16;
	values(s->v, 64, &seed);
	values(s->m, 64, &seed);
	if (t->ptr < 31) s->x[t->ptr] = (u64)s->m + 3 * t->bytes;
	if (t->start < 31) s->x[t->start] = (u64)s->m;
	if (t->idx < 31) s->x[t->idx] = 3;
}
static void clean(State *s) {
	s->x[18] = s->x[29] = s->x[30] = 0;
	for (int k = 0; k < 31; k++)
		if (s->x[k] - (u64)s->m + 4096 < 8192) s->x[k] -= (u64)s->m;
}

int main(int argc, char **argv) {
	static State s;
	if (argc == 3) {                                        // everything after one of them
		const Test *t = &tests[atoi(argv[1])];
		make(&s, t, strtoull(argv[2], 0, 10)); t->run(&s); clean(&s);
		const u64 *p = (const u64 *)&s;
		for (size_t k = 0; k < 31 + 1 + 64 + 64; k++) printf("%llu ", p[k]);
		puts("0");
		return 0;
	}
	for (int n = 0; n < count; n++) {
		for (int j = 0; j < tests[n].states; j++) {
			make(&s, &tests[n], 1000003ull * n + j); tests[n].run(&s); clean(&s);
			u64 h = 14695981039346656037ull;
			const u64 *p = (const u64 *)&s;
			for (size_t k = 0; k < 31 + 1 + 64 + 64; k++) h = (h ^ p[k]) * 0x100000001b3;
			h = (h ^ 0) * 0x100000001b3;                    // the model has not stopped
			printf("%s%llu", j ? " " : "", h);
		}
		puts("");
	}
	return 0;
}

// @ref LLP 0001.011#6 — bounded numeric probe only.
import { readFileSync } from 'node:fs';

type Answer = { id: number; provider: number; sample: number; created: number };
type Comment = { id: number; answer: number; created: number; payload: number };
type Pair = { id: number; value: number };
type Input = { answers: Answer[]; comments: Comment[]; votes: Pair[]; upvotes: Pair[]; people: Pair[]; scores: Pair[] };
type Output = { id: number; score: number; vote: number; comments: number[][]; voters: number[] }[];

function decode(text: string): Input {
  const v = text.trim().split(/\s+/).map(Number);
  let p = 0;
  const counts = v.slice(p, p += 6);
  const answers = Array.from({ length: counts[0] }, () => ({ id: v[p++], provider: v[p++], sample: v[p++], created: v[p++] }));
  const comments = Array.from({ length: counts[1] }, () => ({ id: v[p++], answer: v[p++], created: v[p++], payload: v[p++] }));
  const pairs = (count: number): Pair[] => Array.from({ length: count }, () => ({ id: v[p++], value: v[p++] }));
  const votes = pairs(counts[2]), upvotes = pairs(counts[3]), people = pairs(counts[4]), scores = pairs(counts[5]);
  if (p !== v.length || v.some(n => !Number.isSafeInteger(n))) throw new Error('bad numeric protocol');
  return { answers, comments, votes, upvotes, people, scores };
}

function direct(g: Input, broken: string): Output {
  const scores = new Map(g.scores.map(p => [p.id, p.value]));
  const people = new Map(g.people.map(p => [p.id, p.value]));
  const visible = g.answers.filter(a => broken === 'visibility' || !a.sample || !a.provider || !g.answers.some(b => b.provider === a.provider && !b.sample));
  visible.sort((a, b) => (scores.get(b.id) ?? 0) - (scores.get(a.id) ?? 0) || (broken === 'order' ? b.created - a.created : a.created - b.created));
  return visible.map(a => ({
    id: a.id, score: scores.get(a.id) ?? 0, vote: g.votes.find(v => v.id === a.id)?.value ?? 0,
    comments: g.comments.filter(c => c.answer === a.id).sort((a, b) => a.created - b.created).map(c => [c.id, c.payload]),
    voters: g.upvotes.filter(v => v.id === a.id).map(v => people.get(v.value)).filter((v): v is number => !!v),
  }));
}

function indexed(g: Input): Output {
  const scores = new Map(g.scores.map(p => [p.id, p.value]));
  const people = new Map(g.people.map(p => [p.id, p.value]));
  const real = new Set(g.answers.filter(a => !a.sample).map(a => a.provider));
  const votes = new Map<number, number>();
  for (const v of g.votes) if (!votes.has(v.id)) votes.set(v.id, v.value);
  const comments = new Map<number, Comment[]>();
  for (const c of g.comments) {
    const group = comments.get(c.answer);
    if (group) group.push(c); else comments.set(c.answer, [c]);
  }
  const voters = new Map<number, number[]>();
  for (const v of g.upvotes) {
    const name = people.get(v.value);
    if (!name) continue;
    const group = voters.get(v.id);
    if (group) group.push(name); else voters.set(v.id, [name]);
  }
  const visible = g.answers.filter(a => !a.sample || !a.provider || !real.has(a.provider));
  visible.sort((a, b) => (scores.get(b.id) ?? 0) - (scores.get(a.id) ?? 0) || a.created - b.created);
  return visible.map(a => ({
    id: a.id, score: scores.get(a.id) ?? 0, vote: votes.get(a.id) ?? 0,
    comments: (comments.get(a.id) ?? []).sort((a, b) => a.created - b.created).map(c => [c.id, c.payload]),
    voters: [...(voters.get(a.id) ?? [])],
  }));
}

function encode(output: Output): string {
  return `${output.length}\n` + output.map(a => [a.id, a.score, a.vote, a.comments.length, ...a.comments.flat(), a.voters.length, ...a.voters].join(' ') + '\n').join('');
}

function main(): void {
  const [arm, samplesText, warmupText, broken = ''] = process.argv.slice(2);
  const samples = Number(samplesText), warmup = Number(warmupText);
  if (!['direct', 'indexed'].includes(arm) || samples < 1 || warmup < 0) throw new Error('arguments');
  const text = readFileSync(0, 'utf8');
  const before = process.hrtime.bigint();
  const input = decode(text);
  const decodeNs = Number(process.hrtime.bigint() - before);
  const kernel = arm === 'direct' ? () => direct(input, broken) : () => indexed(input);
  let output: Output = [];
  for (let i = 0; i < warmup; i++) output = kernel();
  const times: number[] = [];
  let observed = 0;
  const loopStart = process.hrtime.bigint();
  for (let i = 0; i < samples; i++) {
    const start = process.hrtime.bigint();
    const next = kernel();
    times.push(Number(process.hrtime.bigint() - start));
    output = next;
    observed += output.length + (output[0]?.comments.length ?? 0);
  }
  const cycleNs = Number(process.hrtime.bigint() - loopStart);
  const start = process.hrtime.bigint();
  const encoded = encode(output);
  const serializeNs = Number(process.hrtime.bigint() - start);
  process.stdout.write(JSON.stringify({ pid: process.pid, decode_ns: decodeNs, serialize_ns: serializeNs, samples_ns: times, cycle_ns: cycleNs, observed }) + '\n' + encoded);
}

main();

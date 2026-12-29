# Optimizers

How to show that a pass changes nothing that anybody can see, for programs of every length, with loops, calls, and a way back to an interpreter. The example is `one/optimizer/whole`: 14 kinds of instructions, ten rules, proved in minutes. [Proofs](proofs.md) comes first.

**Don't prove the optimizer. Prove a small checker.** The optimizer writes the new program and, beside it, how each value is held and what is known at each instruction. The checker goes through all of that once, in every build. If it says no, the old program ships.

## The parts, in the order in which to write them

1. **What an instruction does is a value**, worked out from the few words that it sees. No array is in there.
   ```
   fn look(i: Ins, v: u64[], shape: u32[], slot: u64[]) -> Seen     // its operands, the field, the shape
   fn effect(i: Ins, s: Seen, r: Now) -> Done                       // which value, field and shape are new, where it goes on, and if it leaves
   fn apply(d: Done, edit v: u64[], …, edit r: Now):
   	gives each x, n in v: x == (d.value if n == d.place else old(v)[n])
   ```
   The last line is what others call an effect: everything else stays as it was.
2. **How a value is held**: the same, as a whole number of 32 bits, as a constant that nobody holds, or gone. `stands(how, x, y, k)` says if `y` stands for `x`. Two runs of an optimized program are never simply equal.
3. **The rules**, `rule(i, j, …) -> bool`: may `j` stand for `i`? It sees words and no arrays.
4. **What is known**, `follows(now, i, n, later) -> bool`: is `later` so after `i`, if `now` was before it? The checker asks for the next instruction and for the one that a jump goes to. So a loop needs nothing special.
5. **The checker**: `fits(p, q, how, know, n)` is all of it for one instruction.

## The proof

Each of these is a function with `needs` and `gives`, and small enough for the prover:

| | |
| --- | --- |
| `effect_right` | if both see the same, both do the same, or the second one leaves. This is where the rules are shown, and there is **no array in it** |
| `sees_right` | they see the same, if the values are tied and what is known is so |
| `known_right` | what is said to be known afterwards is so |
| `step_right` | one step of both, from these three: first what both do, in a lemma `does_right`, then that all is tied again |
| `both_run` | a loop around it. It `keep`s what `step_right` gives |
| `back` | what the first program goes on from if the second one leaves |

- **The way back costs no second proof.** The old program is a new one for itself in which some values are gone. So `both_run` is called once more, with the same program twice.
- **A lemma that calls other lemmas should not look into anything.** The prover tries that first: a function that is called is then only something that gives the same for the same. So if a proof needs what a function *means*, say it in a `gives`: `fit_says` tells what a yes of the checker is worth.
- Arithmetic with fractions goes into lemmas of its own, one for each combination of signs.
- Plant mistakes: drop a condition from a rule, let a call forget nothing. Each has to be refused, and it should be refused in the lemma that it belongs to.

What it doesn't show: that the machine does what `effect` says, and anything about steps that don't go side by side, like code that is moved out of a loop.

import S4Shape.Callee.Replay
import S4Shape.Cells

/-!
[inferred] The unchanged-body assembly, with local simulation work exposed as
named sub-rows. In particular CallsReplay still has to be built from the
callee refinements and the frozen call-site facts; equality of bodies does not
discharge it. No completed variant execution is an entry hypothesis.
-- @ref LLP 0002.003#118-s4-the-route — retain the exact FunctionRefines boundary while isolating local call substitution.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

structure Invocation (q : Program) (fn vn : Function) (P : EntryInput → Config → Prop) where
  af : EntryInput
  av : EntryInput
  frozen : Config
  variant : Config
  pre : P af frozen
  entries : EntryPair fn vn (Public af) frozen variant
  same : FragmentV1Machine.SameCaller lexerS3 af av frozen.state.mem variant.state.mem
  contract : InputContract q av variant.state.mem
  pools : PoolsReady q av variant

structure FrozenRun (fn : Function) (a : EntryInput) (c : Config)
    (writes : Addr → Prop) (mutable : List Name) where
  values : List Value
  exit : Config
  count : Nat
  segment : Segment lexerS3 fn.body c .returned values exit count
  safe : AccessSafe lexerS3 a count {c with todo := .stmt fn.body :: c.todo}
  immutable : ImmutablePreserved lexerS3 a c.state.mem exit.state.mem
  effect : Effect fn c exit writes mutable

def FrozenReturns (fn : Function) (P : EntryInput → Config → Prop)
    (writes : EntryInput → Config → Addr → Prop) (mutable : List Name) : Prop :=
  ∀ a c, P a c → Nonempty (FrozenRun fn a c (writes a c) mutable)

abbrev Related (q : Program) (fn vn : Function) (P : EntryInput → Config → Prop) :=
  Invocation q fn vn P → Config → Config → Prop

/-- Only the final, scope-local control data. It does not assume a target run. -/
def ReturnAligned (fn : Function) (i : Invocation q fn vn P)
    (R : Config → Config → Prop) : Prop :=
  ∀ vs t u n, Segment lexerS3 fn.body i.frozen .returned vs t n → R t u →
    (∃ es rest, u.todo = .stmt (.ret es) :: rest ∧ evalList u.frame u.state es = .ok vs) ∧
    u.callers = i.variant.callers

/-- The enclosing scope-local return, retaining its entry frame and callers. -/
def LocalStop (i : Invocation q fn vn P) (t : Config) : Prop :=
  t.frame = i.frozen.frame ∧ t.callers = i.frozen.callers ∧
    ∃ es rest, t.todo = .stmt (.ret es) :: rest

structure BodyRows (q : Program) (fn vn : Function) (P : EntryInput → Config → Prop)
    (writes : EntryInput → Config → Addr → Prop) (mutable : List Name)
    (R : Related q fn vn P) : Prop where
  initial : ∀ i, R i {i.frozen with todo := .stmt fn.body :: i.frozen.todo}
    {i.variant with todo := .stmt vn.body :: i.variant.todo}
  internal : ∀ i, InternalReplay lexerS3 q i.av (R i) (LocalStop i)
  returned : ∀ i, ReturnAligned fn i (R i)
  effects : ∀ i vs t u n,
    Segment lexerS3 fn.body i.frozen .returned vs t n → R i t u →
    Effect fn i.frozen t (writes i.af i.frozen) mutable →
    Effect vn i.variant u (writes i.af i.frozen) mutable
  bytes : ∀ i vs t u n,
    Segment lexerS3 fn.body i.frozen .returned vs t n → R i t u →
    PublicEqual (Public i.af) t u
  mutableValues : ∀ i vs t u n,
    Segment lexerS3 fn.body i.frozen .returned vs t n → R i t u →
    ∀ name ∈ mutable, t.frame.read t.state name = u.frame.read u.state name

structure LocalRows (q : Program) (fn vn : Function) (P : EntryInput → Config → Prop)
    (writes : EntryInput → Config → Addr → Prop) (mutable : List Name)
    (R : Related q fn vn P) extends BodyRows q fn vn P writes mutable R : Prop where
  calls : ∀ i, CallsReplay lexerS3 q i.av (R i) (LocalStop i)

/-- Proved assembly over local sub-rows. Read-only formals and all mapped
caller/inout cells follow from the existing Effects and EntryPair; they are
not additional replay hypotheses. The result is the original local relation. -/
theorem functionRefines_of_localRows
    (q : Program) (fn vn : Function) (P : EntryInput → Config → Prop)
    (writes : EntryInput → Config → Addr → Prop) (mutable : List Name)
    (R : Related q fn vn P) (frozen : FrozenReturns fn P writes mutable)
    (rows : LocalRows q fn vn P writes mutable R) :
    FunctionRefines q fn vn P writes mutable := by
  intro af av c d pre entries same contract pools
  let i : Invocation q fn vn P := ⟨af,av,c,d,pre,entries,same,contract,pools⟩
  obtain ⟨run⟩ := frozen af c pre
  have stopped : LocalStop i run.exit := by
    refine ⟨run.effect.1,run.effect.2.1,?_⟩
    cases run.segment with
    | returned path pending scope evaluated => exact ⟨_,_,pending⟩
  obtain ⟨u,⟨prefix_⟩,paired⟩ := replay_path lexerS3 q av (R i) (LocalStop i)
    (rows.internal i) (rows.calls i) run.segment.path (rows.initial i) stopped
  obtain ⟨⟨es,rest,pending,evaluated⟩,scope⟩ := rows.returned i run.values run.exit u run.count run.segment paired
  have variant : Segment q vn.body d .returned run.values u prefix_.count :=
    .returned prefix_.steps pending scope evaluated
  have effectV := rows.effects i run.values run.exit u run.count run.segment paired run.effect
  have formals : ∀ name ∈ fn.params.flatMap paramNames,
      run.exit.frame.read run.exit.state name = u.frame.read u.state name := by
    intro name member
    by_cases changed : name ∈ mutable
    · exact rows.mutableValues i run.values run.exit u run.count run.segment paired name changed
    · have frozenPreserved := run.effect.2.2.2.2.2.2.2.1 name member changed
      have memberV : name ∈ vn.params.flatMap paramNames := by
        rw [entries.parameterModes]
        exact member
      have variantPreserved := effectV.2.2.2.2.2.2.2.1 name memberV changed
      exact frozenPreserved.trans ((entries.formals name member).trans variantPreserved.symm)
  exact ⟨run.values,run.exit,u,run.count,prefix_.count,run.segment,variant,
    run.safe,prefix_.safe,run.immutable,prefix_.immutable,
    rows.bytes i run.values run.exit u run.count run.segment paired,formals,
    caller_cells_equal entries run.effect effectV formals,run.effect,effectV⟩

theorem unchanged_refines_of_localRows
    (q : Program) (fn : Function) (P : EntryInput → Config → Prop)
    (writes : EntryInput → Config → Addr → Prop) (mutable : List Name)
    (R : Related q fn fn P) (frozen : FrozenReturns fn P writes mutable)
    (rows : LocalRows q fn fn P writes mutable R) :
    FunctionRefines q fn fn P writes mutable :=
  functionRefines_of_localRows q fn fn P writes mutable R frozen rows

#print axioms functionRefines_of_localRows
#print axioms unchanged_refines_of_localRows
end S4Shape.Callee

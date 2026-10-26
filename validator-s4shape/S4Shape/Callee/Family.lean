import S4Shape.Callee.Calls

/-!
[inferred] Ranked reuse of the unchanged-body assembly. A changed member is
supplied in FunctionRefines form. Each unchanged member needs only its local
body rows and prepared/admitted call sites referring to smaller-ranked rows.
-- @ref LLP 0002.003#118-s4-the-route — propagate leaf refinements recursively through unchanged callers.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

structure Row where
  frozen : Function
  variant : Function
  pre : EntryInput → Config → Prop
  writes : EntryInput → Config → Addr → Prop
  mutable : List Name

def Row.Refines (row : Row) (q : Program) : Prop :=
  FunctionRefines q row.frozen row.variant row.pre row.writes row.mutable

abbrev Row.Related (row : Row) (q : Program) :=
  S4Shape.Callee.Related q row.frozen row.variant row.pre

/-- Admission is over actual frozen prefixes related to the variant. The
prepared pair contains the callee's own precondition, EntryPair, SameCaller,
InputContract and PoolsReady. ResumeAligned contains the precise remaining
return/caller-alignment and frozen-budget obligations. -/
def CallSites (q : Program) (caller : Row) (R : caller.Related q)
    (ι : Type) (family : ι → Row) (allowed : ι → Prop) : Prop :=
  ∀ i budget c d final, R i c d → CallHead c → 0 < budget →
    Steps lexerS3 budget c final → LocalStop i final →
    ∃ key, allowed key ∧ ∃ setup : PreparedPair q (family key).frozen
      (family key).variant (family key).pre c d,
      setup.entry.av = i.av ∧
      ResumeAligned setup (family key).writes (family key).mutable (R i) budget

def TerminalCallSites (q : Program) (caller : Row) (R : caller.Related q)
    (ι : Type) (family : ι → Row) (allowed : ι → Prop) : Prop :=
  ∀ i budget c d final, R i c d → CallHead c → 0 < budget →
    Steps lexerS3 budget c final → Halted lexerS3 final →
    ∃ key, allowed key ∧ ∃ setup : PreparedPair q (family key).frozen
      (family key).variant (family key).pre c d,
      setup.entry.av = i.av ∧ ResumeData setup (family key).writes (family key).mutable (R i)

theorem terminalCallsReplay_of_callSites
    (q : Program) (caller : Row) (R : caller.Related q)
    (ι : Type) (family : ι → Row) (allowed : ι → Prop)
    (sites : TerminalCallSites q caller R ι family allowed)
    (callees : ∀ key, allowed key → (family key).Refines q) :
    ∀ i, CallsReplayToHalt lexerS3 q i.av (R i) := by
  intro i budget c d final related call positive path ⟨outcome,stopped,halt⟩
  obtain ⟨key,permitted,setup,entryInput,resume⟩ :=
    sites i budget c d final related call positive path ⟨outcome,stopped,halt⟩
  have cut := call_cut_of_refines_to_halt (family key).writes (family key).mutable
    (callees key permitted) setup path halt resume
  simpa only [entryInput] using cut

theorem callsReplay_of_callSites
    (q : Program) (caller : Row) (R : caller.Related q)
    (ι : Type) (family : ι → Row) (allowed : ι → Prop)
    (sites : CallSites q caller R ι family allowed)
    (callees : ∀ key, allowed key → (family key).Refines q) :
    ∀ i, CallsReplay lexerS3 q i.av (R i) (LocalStop i) := by
  intro i budget c d final related call positive path stopped
  obtain ⟨key,permitted,setup,entryInput,resume⟩ :=
    sites i budget c d final related call positive path stopped
  have cut := call_cut_of_refines (family key).writes (family key).mutable
    (callees key permitted) setup path resume
  simpa only [entryInput] using cut

theorem refines_of_bodyRows_callSites
    (q : Program) (caller : Row) (R : caller.Related q)
    (frozen : FrozenReturns caller.frozen caller.pre caller.writes caller.mutable)
    (body : BodyRows q caller.frozen caller.variant caller.pre caller.writes caller.mutable R)
    (ι : Type) (family : ι → Row) (allowed : ι → Prop)
    (sites : CallSites q caller R ι family allowed)
    (callees : ∀ key, allowed key → (family key).Refines q) : caller.Refines q :=
  functionRefines_of_localRows q caller.frozen caller.variant caller.pre caller.writes caller.mutable
    R frozen ⟨body,callsReplay_of_callSites q caller R ι family allowed sites callees⟩

/-- A proved assembly over strictly smaller local sub-rows, rather than an
assumed whole-function refinement for each unchanged caller. The body equality
is explicit even though the lower-level assembly also permits different bodies.
The semantic local rows remain hypotheses; this is not a closed congruence
proof from body equality alone. -/
theorem family_refines_of_rows
    (q : Program) (ι : Type) (family : ι → Row) (rank : ι → Nat)
    (rows : ∀ key,
      (family key).Refines q ∨
      ((family key).variant = (family key).frozen ∧
        ∃ R : (family key).Related q,
          FrozenReturns (family key).frozen (family key).pre
            (family key).writes (family key).mutable ∧
          BodyRows q (family key).frozen (family key).variant (family key).pre
            (family key).writes (family key).mutable R ∧
          CallSites q (family key) R ι family (fun child => rank child < rank key))) :
    ∀ key, (family key).Refines q := by
  suffices ∀ n key, rank key = n → (family key).Refines q by
    intro key
    exact this (rank key) key rfl
  intro n
  induction n using Nat.strongRecOn with
  | ind n ih =>
    intro key equal
    rcases rows key with closed | ⟨_unchanged,R,frozen,body,sites⟩
    · exact closed
    · apply refines_of_bodyRows_callSites q (family key) R frozen body ι family
        (fun child => rank child < rank key) sites
      intro child smaller
      exact ih (rank child) (by omega) child rfl

#print axioms callsReplay_of_callSites
#print axioms terminalCallsReplay_of_callSites
#print axioms refines_of_bodyRows_callSites
#print axioms family_refines_of_rows
end S4Shape.Callee

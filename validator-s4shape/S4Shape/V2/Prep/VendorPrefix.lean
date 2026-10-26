import S4Shape.V2.Prep.ReturnSyntax
import S4Shape.V2.Prep.TailSyntax
import S4Shape.V2.Prep.VendorSites
import Validator.Showcase.LexerLeaf.Scanners.VendorBefore
import Validator.Showcase.LexerLeaf.Scanners.VendorCallParts

-- @ref LLP 0002.003#118-s4-the-route — reuse S3's bounded vendor prefix while retaining its actual return head.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
open Lower.FragmentV1.Simulation
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false

private theorem controlReadAtom_normal
    (run : controlReadAtom locals readonly lengths fetch env stmt = .ok (env',flow)) : flow = .normal := by
  cases stmt <;> try contradiction
  case load dst buf idx field check =>
    obtain ⟨_,_,run⟩ := bind_ok.mp run
    obtain ⟨_,_,run⟩ := bind_ok.mp run
    obtain ⟨_,_,run⟩ := bind_ok.mp run
    obtain ⟨_,_,run⟩ := bind_ok.mp run
    split at run
    · contradiction
    · split at run
      · exact (Prod.mk.inj (Except.ok.inj run)).2.symm
      · contradiction

private theorem atReadAtom_normal
    (run : atReadAtom locals readonly a m arg dst site env stmt = .ok (env',flow)) : flow = .normal := by
  unfold atReadAtom at run
  split at run
  · obtain ⟨value,_,run⟩ := bind_ok.mp run
    cases value with
    | bits width bits =>
      cases width <;> try contradiction
      obtain ⟨_,_,run⟩ := bind_ok.mp run
      split at run
      · contradiction
      · split at run
        · exact (Prod.mk.inj (Except.ok.inj run)).2.symm
        · contradiction
    | _ => contradiction
  · exact controlReadAtom_normal run

private theorem atReadAtom_execution
    (run : atReadAtom locals readonly a m arg dst site env stmt = .ok (env',flow)) :
    execControl (atReadAtom locals readonly a m arg dst site) locals readonly (sourceLengths a) env stmt = .ok (env',flow) := by
  have actual := run
  unfold atReadAtom at actual
  split at actual
  · next equal => subst stmt; exact run
  · cases stmt <;> try contradiction
    case load => exact run

theorem vendor_exec_return_sound (c : Config)
    (shape : c.frame.bindings.map (·.decl) = LaserFragment.fn_949.locals)
    (distinct : CellDistinct c.frame) (source : Source a c) (live : Live c)
    (agree : Agrees c.frame c.state env)
    (cert : returnsAllowed allowed stmt = true)
    (run : vendorExec a c.state.mem arg dst site env stmt = .ok (env',flow)) :
    ∃ t, Checked lexerS3 a stmt c flow.exit flow.values t ∧ t.frame = c.frame ∧
      AllocReadEffect ["start@3890","limit@3903"] c.frame c.state t.state ∧
      Agrees t.frame t.state env' ∧ ExitStack flow c t ∧ ReturnHead allowed flow t := by
  let Inv : Frame → State → Prop := fun f s => f = c.frame ∧ s.mem = c.state.mem ∧
    s.initialized = c.state.initialized ∧ (∀ b ∈ f.bindings, b.cell < s.nextCell) ∧
    ∀ cell, s.nextCell ≤ cell → s.cells cell = none
  apply execControl_return_sound lexerS3 a c.callers allowed _ (AllocReadEffect ["start@3890","limit@3903"])
    (allocReadEffectSystem _) Inv ?_ ?_ stmt cert c shape distinct agree
    ⟨rfl,rfl,rfl,live.bounds,live.fresh⟩ rfl (source_lengths source) run
  · intro f s t he hi
    exact ⟨hi.1,he.memory.trans hi.2.1,he.initialized.trans hi.2.2.1,
      (fun b hb => Nat.lt_of_lt_of_le (hi.2.2.2.1 b hb) he.grows),
      he.fresh hi.2.2.2.1 hi.2.2.2.2⟩
  · intro stmt env env' out d shape distinct agree inv scope lens executed _
    have sourceD : Source a d := by
      simpa only [Source,Context,inv.1,inv.2.1,inv.2.2.1] using source
    have normal := atReadAtom_normal executed
    subst out
    have ranks : ∀ caller ∈ d.callers, 0 < callRank caller.frame.function := by
      simpa only [scope] using live.ranks
    obtain ⟨t,checked,frame,effect,agrees,stack⟩ := at_read_exec_sound d shape distinct sourceD agree
      inv.2.2.2.1 inv.2.2.2.2 (by simpa only [inv.1] using live.rank) ranks (by simpa only [inv.2.1] using atReadAtom_execution executed)
    exact ⟨t,checked,frame,effect,agrees,stack,trivial⟩

end S4Shape.Callee

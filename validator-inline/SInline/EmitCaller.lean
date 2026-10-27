import SInline.EmitArguments
import SInline.EmitPrepare
import SInline.EmitEquivalence

/-!
[inferred] The seven finite argument certificates discharge real call setup
and source FrameReady from live caller facts. Shared cloned locals need no
initial values: the checked snapshot prefix establishes every value parameter.
-- @ref LLP 0002.003#118-s4-the-route — turn the one helper comparison into a caller-facing substitution rule.
-/
namespace SInline.Sites
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple
open S4Shape.EmitProof S4Shape.Callee
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000

 theorem emission_ready (site : Call) (cert : EmitCertificate site) (args : EmitArguments site cert)
    (a : EntryInput) (source : Config) (slots : StateSlots) (s : LexState)
    (kind begin finish col : Nat)
    (live : LiveFrame (sourceFunction site) source)
    (bundle : StateBundle source (callerStateName site) slots)
    (inputs : Inputs source (s.values (callerStateName site)))
    (tokens : Tokens a source)
    (rank : 0 < callRank (sourceFunction site).name)
    (read0 : Showcase.FragmentV1.eval source.frame source.state (valueArgument site 0) = .ok (u32 kind))
    (read1 : Showcase.FragmentV1.eval source.frame source.state (valueArgument site 1) = .ok (u64 begin))
    (read2 : Showcase.FragmentV1.eval source.frame source.state (valueArgument site 2) = .ok (u64 finish))
    (read3 : Showcase.FragmentV1.eval source.frame source.state (valueArgument site 3) = .ok (u64 col)) :
    FrameReady S4Shape.V2.shapeEmit
      (S4Shape.V2.RootMemory.DirectEmit.emitEntry a source slots kind begin finish col) ∧
    prepareCall S4Shape.V2.shapeProgram source [] "emit" site.arguments =
      .ok (S4Shape.V2.RootMemory.DirectEmit.emitCallee a source slots kind begin finish col) := by
  have rankCurrent : 0 < callRank source.frame.function := by rw [live.function]; exact rank
  have rankCallers : ∀ caller ∈ source.callers, 0 < callRank caller.frame.function := by
    intro caller member
    exact Nat.lt_trans rank (live.callers caller member)
  have safe : ∀ i, i < 4 → ∃ roots,
      Showcase.FragmentV1.reads source.frame (valueArgument site i) = .ok roots ∧
      overlap roots [.region "toks"] = false := by
    intro i bound
    apply ReadRoots.safe
    · exact args.scalar _ (args.membership i bound)
    · intro n member
      apply ReadRoots.binding_exists
      have namesEq := congrArg (List.map (fun d : Local => d.name)) live.shape
      simp only [List.map_map,Function.comp_def] at namesEq
      rw [namesEq]
      exact args.declared _ (args.membership i bound) n member
  have ready := EmitAdmission.emit_ready (callerStateName site) a source slots s kind begin finish col
    bundle (bundle.holds inputs) live.fresh rankCurrent rankCallers
  have prepared := EmitAdmission.emit_call_prepared (callerStateName site) a source slots
    (valueArgument site 0) (valueArgument site 1) (valueArgument site 2) (valueArgument site 3)
    kind begin finish col read0 read1 read2 read3 (safe 0 (by decide)) (safe 1 (by decide))
    (safe 2 (by decide)) (safe 3 (by decide)) tokens.2 tokens.1.2.1 bundle
    (fun b member => (live.bounds b member).1) rankCurrent rankCallers
  exact ⟨ready,by simpa only [args.pattern] using prepared⟩

 theorem snapshots_ready (site : Call) (cert : EmitCertificate site) (args : EmitArguments site cert)
    (source : Config) (kind begin finish col : Nat)
    (read0 : Showcase.FragmentV1.eval source.frame source.state (valueArgument site 0) = .ok (u32 kind))
    (read1 : Showcase.FragmentV1.eval source.frame source.state (valueArgument site 1) = .ok (u64 begin))
    (read2 : Showcase.FragmentV1.eval source.frame source.state (valueArgument site 2) = .ok (u64 finish))
    (read3 : Showcase.FragmentV1.eval source.frame source.state (valueArgument site 3) = .ok (u64 col)) :
    ∀ item ∈ emitSnapshotItems cert.expansion kind begin finish col,
      Showcase.FragmentV1.eval source.frame source.state item.expression = .ok item.value := by
  intro item member
  simp only [emitSnapshotItems,Arguments.bindValues,args.snapshots,List.zip_cons_cons,List.zip_nil_right,
    List.map_cons,List.map_nil,List.mem_cons,List.mem_nil_iff,or_false] at member
  rcases member with rfl | rfl | rfl | rfl <;> assumption

#print axioms emission_ready
end SInline.Sites

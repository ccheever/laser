import Validator.Lower.FragmentV1.Simulation.Contracts
import Validator.Lower.FragmentV1.CertificateParts

/-!
[inferred] Inversion of the syntactic certificate at the entry function and
resolved instruction boundary. These statements describe builder executions
and list membership; they assume no machine or source simulation.
-- @ref LLP 0002.003#34-producers — expose the independently checked image's actual root lowering.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1
set_option Elab.async false

theorem static_parts (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) :
    ∃ root head tail spec,
      p.function p.entry.function = .ok root ∧
      Certificate.lowerFunctionState p candidate root 0 = .ok head ∧
      Certificate.lowerFunctions p candidate
        (p.functions.filter (fun fn => fn.name != p.entry.function)) head.fresh = .ok tail ∧
      Certificate.resolve image.poolOffsets (Certificate.appendFunction head tail) = .ok spec ∧
      image.entryOffset = 0 ∧ image.intentions = spec.instructions ∧
      image.nodes = spec.nodes ∧ image.calls = spec.calls := by
  obtain ⟨spec, hs, he, hi, hn, hc⟩ := Certificate.layout p candidate image h.certificate
  unfold Certificate.expected at hs
  cases hl : Certificate.lowerProgram p candidate with
  | error e => simp [hl, bind, Except.bind] at hs
  | ok symbolic =>
    simp only [hl, bind, Except.bind] at hs
    unfold Certificate.lowerProgram at hl
    cases hf : p.function p.entry.function with
    | error e => simp [Certificate.fromIR, hf, Except.mapError, bind, Except.bind] at hl
    | ok root =>
      simp only [Certificate.fromIR, hf, Except.mapError, bind, Except.bind] at hl
      unfold Certificate.lowerFunctions at hl
      cases hh : Certificate.lowerFunctionState p candidate root 0 with
      | error e => simp [hh, bind, Except.bind] at hl
      | ok head =>
        simp only [hh, bind, Except.bind] at hl
        cases ht : Certificate.lowerFunctions p candidate
            (p.functions.filter (fun fn => fn.name != p.entry.function)) head.fresh with
        | error e => simp [ht, bind, Except.bind] at hl
        | ok tail =>
          have hs' : Certificate.appendFunction head tail = symbolic := by
            simpa only [ht, bind, Except.bind, pure, Except.pure, Except.ok.injEq] using hl
          subst symbolic
          exact ⟨root, head, tail, spec, rfl, hh, ht, hs, he, hi, hn, hc⟩

theorem resolve_parts (pools : List FragmentV1Machine.PoolOffset) (symbolic : Certificate.BuildState)
    (spec : Certificate.Resolved) (h : Certificate.resolve pools symbolic = .ok spec) :
    ∃ labels finish all,
      Certificate.gatherLabels symbolic.items 0 {} = .ok (labels,finish) ∧
      Certificate.withPools labels pools = .ok all ∧
      Certificate.resolveItems labels all symbolic.items 0 = .ok spec.instructions ∧
      symbolic.nodes.mapM (Certificate.resolveNode labels) = .ok spec.nodes ∧
      symbolic.calls.mapM (Certificate.resolveCall labels) = .ok spec.calls := by
  unfold Certificate.resolve at h
  cases hg : Certificate.gatherLabels symbolic.items 0 {} with
  | error e => simp [hg, bind, Except.bind] at h
  | ok pair =>
    rcases pair with ⟨labels,finish⟩
    simp only [hg, bind, Except.bind] at h
    cases hp : Certificate.withPools labels pools with
    | error e => simp [hp, bind, Except.bind] at h
    | ok all =>
      simp only [hp, bind, Except.bind] at h
      cases hi : Certificate.resolveItems labels all symbolic.items 0 with
      | error e => simp [hi, bind, Except.bind] at h
      | ok instructions =>
        simp only [hi, bind, Except.bind] at h
        cases hn : symbolic.nodes.mapM (Certificate.resolveNode labels) with
        | error e => simp [hn, bind, Except.bind] at h
        | ok nodes =>
          simp only [hn, bind, Except.bind] at h
          cases hc : symbolic.calls.mapM (Certificate.resolveCall labels) with
          | error e => simp [hc, bind, Except.bind] at h
          | ok calls =>
            simp only [hc, bind, Except.bind, pure, Except.pure, Except.ok.injEq] at h
            subst spec
            exact ⟨labels, finish, all, rfl, hp, hi, hn, hc⟩

theorem mapM_member {α β ε : Type} (f : α → Except ε β) (xs : List α) (ys : List β)
    (h : xs.mapM f = .ok ys) (y : β) (hy : y ∈ ys) :
    ∃ x ∈ xs, f x = .ok y := by
  induction xs generalizing ys with
  | nil => simp [pure, Except.pure] at h; subst ys; simp at hy
  | cons x xs ih =>
    cases hx : f x with
    | error e => simp [hx, bind, Except.bind] at h
    | ok value =>
      cases ht : xs.mapM f with
      | error e => simp [hx, ht, bind, Except.bind] at h
      | ok values =>
        have he : value::values = ys := by
          simpa [hx, ht, bind, Except.bind, pure, Except.pure] using h
        subst ys
        rcases List.mem_cons.mp hy with rfl | hy
        · exact ⟨x, by simp, hx⟩
        · obtain ⟨a, ha, hf⟩ := ih values ht hy
          exact ⟨a, by simp [ha], hf⟩

theorem resolve_instructionItems (code all : Certificate.Labels)
    (instructions : List Arm64.Instr) (pc : Nat) :
    Certificate.resolveItems code all (instructions.map Certificate.Item.instruction) pc = .ok instructions := by
  induction instructions generalizing pc with
  | nil => rfl
  | cons i instructions ih =>
    simp [Certificate.resolveItems, Certificate.resolveItem, ih, bind, Except.bind, pure, Except.pure]

theorem itemBytes_instructionItems (instructions : List Arm64.Instr) :
    Certificate.itemBytes (instructions.map Certificate.Item.instruction) = 4*instructions.length := by
  induction instructions with
  | nil => rfl
  | cons i instructions ih => simp [Certificate.itemBytes, ih, Nat.mul_add, Nat.add_comm]

theorem resolve_instruction_prefix (code all : Certificate.Labels)
    (prefix_ : List Arm64.Instr) (tail : List Certificate.Item) (pc : Nat)
    (output : List Arm64.Instr)
    (h : Certificate.resolveItems code all
      (prefix_.map Certificate.Item.instruction ++ tail) pc = .ok output) :
    ∃ suffix_, Certificate.resolveItems code all tail (pc+4*prefix_.length) = .ok suffix_ ∧
      output = prefix_++suffix_ := by
  rw [Certificate.resolveItems_append_ok (resolve_instructionItems code all prefix_ pc) tail,
    itemBytes_instructionItems] at h
  cases ht : Certificate.resolveItems code all tail (pc+4*prefix_.length) with
  | error e => simp [ht, bind, Except.bind] at h
  | ok suffix_ =>
    refine ⟨suffix_, rfl, ?_⟩
    symm
    simpa [ht, bind, Except.bind, pure, Except.pure] using h

#print axioms static_parts
#print axioms resolve_parts
#print axioms resolve_instruction_prefix
end Validator.Lower.FragmentV1.Simulation.Boundary

import Layout.Dscan.Slices
import Layout.SourceGuards

/-! [inferred] The fixed pairing fields establish the initial instance of the
shared relation, independently of the entry slice's construction of a pairing.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — preserve the universal canonical entry and initialized-byte boundary.
-/
namespace Layout.Dscan.SliceN
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000

theorem link_bounds : ∀ off ∈ SPromote.Context.links,
    off+8 ≤ lexerS3.entry.frameBytes := by decide +kernel

theorem slots_uninitialized {c : Candidate} {e : Entry c} (p : Pairing e)
    (slot : Addr) (member : slot ∈ p.policy.slots) :
    p.initial.initialized slot = false := by
  rw [p.slots] at member
  obtain ⟨off, present, rfl⟩ := List.mem_map.mp member
  have bound := link_bounds off present
  have noWrap := p.artifact.frameNoWrap
  change p.a.frames.toNat+lexerS3.entry.frameBytes ≤ 2^64 at noWrap
  have ghost : p.initial.initialized = entryInitialized lexerS3 p.a := p.machine.2.1
  rw [ghost]
  apply private_entry_uninitialized lexerS3 p.a p.memory p.contract
  change p.a.frames.toNat ≤ (p.a.frames+BitVec.ofNat 64 off).toNat ∧
    (p.a.frames+BitVec.ofNat 64 off).toNat < p.a.frames.toNat+lexerS3.entry.frameBytes
  rw [coordinate_toNat p.a.frames off (by omega)]
  constructor <;> omega

theorem positive_fuel {c : Candidate} {e : Entry c} {p : Pairing e}
    (run : OldExecution p) : 0 < run.fuel := by
  by_cases zero : run.fuel = 0
  · have equal : p.initial = run.final := by
      simpa only [zero, FragmentV1Machine.run, Option.some.injEq] using run.ran
    have normal := run.normal
    rw [← equal] at normal
    change p.initial.machine.pc = p.initial.entry.machine.x 30 at normal
    have snapshot : p.initial.entry.machine = p.initial.machine := by
      rw [p.artifact.canonical]
      rfl
    rw [snapshot] at normal
    exact False.elim (p.artifact.returnOutside (normal ▸ p.artifact.entryInCode.2.1))
  · omega

theorem entry_pc {c : Candidate} (checked : check c = true)
    {e : Entry c} (p : Pairing e) :
    CodeRel c.map p.a.imageBase e.a.imageBase p.initial.machine.pc e.initial.machine.pc := by
  have parts := checked
  simp only [check, Bool.and_eq_true, beq_iff_eq] at parts
  have words : c.map.oldCodeWords = 4423 := parts.1.1.1
  have entry : c.map.oldEntry = 0 := parts.1.1.2
  have structureChecked := parts.1.2
  simp only [structural, Bool.and_eq_true, beq_iff_eq] at structureChecked
  have mapped : c.map.relocate (4*c.map.oldEntry) = some (4*c.map.newEntry) :=
    structureChecked.1.1.2
  rw [entry] at mapped
  refine ⟨0, 4*c.map.newEntry, by rw [words]; decide, ?_, ?_, ?_⟩
  · simpa only [Nat.mul_zero] using mapped
  · exact p.artifact.pc
  · exact e.artifact.pc

theorem proof : InitialSlice := by
  intro c checked e p run typing
  have positive := positive_fuel run
  refine ⟨by omega, rfl, rfl, rfl, ?_, p.ghosts, p.poolGhosts,
    p.artifact.placed, e.artifact.placed, fun _ => entry_pc checked p, by omega⟩
  rw [typing.initial]
  refine ⟨?_, p.sp, p.flags, p.vectors, ?_⟩
  · intro r
    by_cases lr : r.val = 30
    · simp only [entryEnv, lr, ite_true, value]
      have equal : r = (30 : Fin 31) := Fin.ext lr
      subst r
      exact Or.inl ⟨rfl, congrFun p.gp 30 |>.symm⟩
    · simp only [entryEnv, lr, ite_false, value]
      exact congrFun p.gp r
  · apply p.policy.live_initial
    · intro address kept
      rw [p.keep] at kept
      exact p.bytes address kept.1
    · exact slots_uninitialized p
    · intro j bound
      rw [p.poolBytes] at bound
      exact p.pool j bound

#print axioms link_bounds
#print axioms slots_uninitialized
#print axioms positive_fuel
#print axioms entry_pc
#print axioms proof
end Layout.Dscan.SliceN

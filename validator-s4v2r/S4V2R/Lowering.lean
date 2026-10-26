import S4Homes.Recipe.Rows
import S4Homes.Recipe.Unsupported
import S4Shape.Assembly
import S4Shape.V2.EntryMemory

-- @ref LLP 0002.003#118-s4-the-route — reuse generic recipe rows for a separately proved source program.
namespace S4V2R
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
open Lower.FragmentV1.S4Homes
set_option Elab.async false
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

theorem input_contract_of_regions (p : Program) (padding : p.entry.paddingBytes = 64) (a : EntryInput) (m n : Mem)
    (hc : InputContract p a m)
    (same : ∀ r ∈ entryRegions p a, ∀ addr, r.Contains addr → n addr = m addr) :
    InputContract p a n := by
  have sourceMember : (⟨p.entry.source, .source, a.source, a.n+64, 1, false⟩ : Region) ∈
      entryRegions p a := by
    rw [← padding]
    exact List.mem_append_left _ (List.mem_cons_self)
  have sourceNoWrap := (hc.2.2.2.2.2.2.1 _ sourceMember).1
  have source (j : Nat) (hj : j < a.n+64) :
      n (a.source + BitVec.ofNat 64 j) = m (a.source + BitVec.ofNat 64 j) := by
    apply same _ sourceMember
    have add : (a.source + BitVec.ofNat 64 j).toNat = a.source.toNat+j := by
      simp only [BitVec.toNat_add, BitVec.toNat_ofNat]
      have nowrap : a.source.toNat + (a.n+64) ≤ 2^64 := sourceNoWrap
      rw [Nat.mod_eq_of_lt (by omega : j < 2^64), Nat.mod_eq_of_lt (by omega)]
    change a.source.toNat ≤ _ ∧ _ < a.source.toNat + (a.n+64)
    rw [add]; omega
  refine ⟨hc.1, hc.2.1, hc.2.2.1, hc.2.2.2.1, ?_, ?_,
    hc.2.2.2.2.2.2.1, hc.2.2.2.2.2.2.2.1, hc.2.2.2.2.2.2.2.2.1, ?_⟩
  · have eq : (List.range a.n).map (fun j => n (a.source + BitVec.ofNat 64 j)) =
        (List.range a.n).map (fun j => m (a.source + BitVec.ofNat 64 j)) := by
      apply List.map_congr_left
      intro j hj
      exact source j (by have := List.mem_range.mp hj; omega)
    rw [eq]; exact hc.2.2.2.2.1
  · intro j hj
    rw [source _ (by omega)]
    exact hc.2.2.2.2.2.1 j hj
  · have pools := hc.2.2.2.2.2.2.2.2.2
    simp only [poolsMatch, Bool.and_eq_true, List.all_eq_true] at pools ⊢
    refine ⟨pools.1, ?_⟩
    intro pool member
    have matched := pools.2 pool member
    cases found : a.pools.find? (·.name == pool.name) with
    | none => simp only [found, Bool.false_eq_true] at matched
    | some placement =>
      simp only [found, List.all_eq_true] at matched ⊢
      intro pair hp
      have regionMember : (⟨pool.name, .constant, placement.base,
          pool.bytes.length, pool.alignment, false⟩ : Region) ∈ entryRegions p a := by
        apply List.mem_append_right
        apply List.mem_filterMap.mpr
        exact ⟨pool, member, by simp only [found, Option.map_some]⟩
      have bound : pair.2 < pool.bytes.length := by
        have := List.mem_zipIdx hp
        omega
      have nowrap := (hc.2.2.2.2.2.2.1 _ regionMember).1
      have add : (placement.base + BitVec.ofNat 64 pair.2).toNat = placement.base.toNat+pair.2 := by
        simp only [BitVec.toNat_add, BitVec.toNat_ofNat]
        change placement.base.toNat + pool.bytes.length ≤ 2^64 at nowrap
        rw [Nat.mod_eq_of_lt (by omega : pair.2 < 2^64), Nat.mod_eq_of_lt (by omega)]
      have eq := same _ regionMember (placement.base + BitVec.ofNat 64 pair.2) (by
        change placement.base.toNat ≤ _ ∧ _ < placement.base.toNat+pool.bytes.length
        rw [add]; omega)
      simpa only [eq] using matched pair hp

/-- Generic recipe lowering. Source termination, safety and immutable memory
come from source-level composition; all instruction rows come from compilation. -/
theorem recipe_lowering (p : Program) (candidate : AllocationCandidate) (image : Image)
    (compiled : (S4Homes.compiler atomicWide).compile_with p candidate = .ok image)
    (pc : ProgramContract p) (complete : S4Shape.SourceComplete p)
    (coverage : FragmentV1Machine.Coverage p image.toArtifact) :
    Refines p image.toArtifact := by
  have rows := Recipe.rows_of_compile p candidate image compiled
  have static := Recipe.static_of_compile atomicWide p candidate image compiled
  have unsupported := Recipe.unsupported_steps p candidate image static home_laws
  have placement := static.placement
  have compatible := placement.1
  refine ⟨pc, compatible, coverage, ?_⟩
  intro a m initial hc he ha
  have canonical := ha.canonical
  generalize hraw : initial.machine = raw at canonical
  subst initial
  obtain ⟨ir, fuel, result, observation, start, hr, ho, hs, hi⟩ := complete a m hc
  have rawContract := input_contract_of_regions p pc.2.2.2.1 a m raw.mem hc
    (fun r member addr inside => he.1 r member addr inside)
  have rawEntry : MachineEntry p image.machine.mem image.machine.initialized image.machine.reg
      a raw.mem (FragmentV1Machine.lift p a raw) := ⟨by intros; rfl,he.2⟩
  let rawIR : Config := {ir with state := {ir.state with mem := raw.mem}}
  have rawStart : entryStart p a raw.mem = .ok rawIR := by
    rw [S4Shape.V2.entry_start_memory p a m raw.mem,start]
    rfl
  obtain ⟨n,body,prefix_,related⟩ := Recipe.ingress_of_syntax atomicWide p candidate image compiled
    rows.entrySyntax a raw rawIR rawContract rawEntry ha rawStart
  have moved := S4Homes.with_memory p image a rawIR body m related
    (fun r member _ addr inside => he.1 r member addr inside)
  obtain ⟨_,_,_,_,_,_,_,_,_,_,memory,_,_,_⟩ :=
    Simulation.Boundary.entryStart_shape p a m ir start
  have restored : {rawIR with state := {rawIR.state with mem := m}} = ir := by
    dsimp only [rawIR]
    rw [← memory]
  rw [restored] at moved
  have completion := (S4Homes.finite_run p image placement
    (Recipe.next_of_rows atomicWide p candidate image rows unsupported)
    (rows.terminal rows.expressions) a fuel ir body observation moved (hr ▸ ho) hs).prepend prefix_
  refine ⟨ir,start,refinesAt_of_raw_completion p image a ir raw fuel result observation
    ha hr ho hs hi completion, ?_⟩
  exact fun n final run exit => completed_run_abi p image a raw observation completion n final run exit

#print axioms recipe_lowering
end S4V2R

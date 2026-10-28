import Layout.LiveSlots
import Layout.UseCertificate

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] instruction rules quantify only over initialized saved links; initial private bytes need no relocation relation.
namespace Layout.AddressUse
open Validator Arm64

noncomputable def MemoryPolicy.livePolicy (p : MemoryPolicy) (initialized : Addr → Bool) : MemoryPolicy := by
  classical
  exact { p with
    slots := p.slots.filter (fun slot => decide (ready initialized slot))
    hidden := fun slot member => p.hidden slot (List.mem_filter.mp member).1
    separate := fun a ha b hb => p.separate a (List.mem_filter.mp ha).1 b (List.mem_filter.mp hb).1
    poolSeparate := fun slot member => p.poolSeparate slot (List.mem_filter.mp member).1 }

theorem MemoryPolicy.livePolicy_member (p : MemoryPolicy) (initialized : Addr → Bool) (slot : Addr) :
    slot ∈ (p.livePolicy initialized).slots ↔ slot ∈ p.slots ∧ ready initialized slot := by
  classical
  simp [MemoryPolicy.livePolicy]

theorem MemoryPolicy.livePolicy_rel (p : MemoryPolicy) (resume : Addr → Addr → Prop)
    (initialized : Addr → Bool) (old new : Mem) :
    (p.livePolicy initialized).Rel resume old new ↔ p.LiveRel resume initialized old new := by
  constructor
  · rintro ⟨kept, slots, pool⟩
    exact ⟨kept, fun slot member live => slots slot ((p.livePolicy_member initialized slot).mpr ⟨member,live⟩), pool⟩
  · rintro ⟨kept, slots, pool⟩
    refine ⟨kept, ?_, pool⟩
    intro slot member
    obtain ⟨member, live⟩ := (p.livePolicy_member initialized slot).mp member
    exact slots slot member live

theorem Related.mapMemory {resume : Addr → Addr → Prop} {oldPool newPool : Addr}
    {a b : Mem → Mem → Prop} {e : Env} {s t : Arm64.State}
    (related : Related resume oldPool newPool a e s t)
    (memory : a s.mem t.mem → b s.mem t.mem) : Related resume oldPool newPool b e s t :=
  ⟨related.regs, related.sp, related.flags, related.vectors, memory related.mem⟩

theorem MemoryPolicy.livePolicy_storeOutside (p : MemoryPolicy) (initialized : Addr → Bool)
    (base : Addr) (bytes : Nat) (outside : p.StoreOutside base bytes) :
    (p.livePolicy initialized).StoreOutside base bytes := by
  refine ⟨?_, outside.2⟩
  intro slot member
  exact outside.1 slot ((p.livePolicy_member initialized slot).mp member).1

/-- Readiness is needed at a restore, rather than assumed for every reserved
slot on entry. Old all-prefix DataSafe supplies it (restore_ready_from_safety). -/
def RestoreReady (initialized : Addr → Bool) (i : Instr) (rule : Rule) (s : Arm64.State) : Prop :=
  match rule, i with
  | .restore, .memory _ _ _ _ (.offset off) => ready initialized (s.readX 6+off)
  | _, _ => True

theorem live_guards (p : MemoryPolicy) (resume : Addr → Addr → Prop)
    (initialized : Addr → Bool) (i j : Instr) (rule : Rule) (s t : Arm64.State)
    (notSave : rule ≠ .save) (guards : Guards p resume i j rule s t)
    (live : RestoreReady initialized i rule s) :
    Guards (p.livePolicy initialized) resume i j rule s t := by
  unfold Guards at guards ⊢
  split at guards <;> simp_all only [RestoreReady] <;> try contradiction
  all_goals first
    | exact (p.livePolicy_member initialized _).mpr ⟨guards, live⟩
    | exact p.livePolicy_storeOutside initialized _ _ guards
    | exact guards

/-- Every checked non-save rule reuses the unconditional rule theorem on the
finite set of currently ready slots. Store initialization is handled below. -/
theorem live_rule_no_save_sound (slots : Array Addr) (e : Env) (i j : Instr) (rule : Rule)
    (checked : checkRule slots e i j rule = true) (notSave : rule ≠ .save)
    (p : MemoryPolicy) (resume : Addr → Addr → Prop) (initialized : Addr → Bool)
    (s t : Arm64.State)
    (related : Related resume p.oldPool p.newPool (p.LiveRel resume initialized) e s t)
    (guards : Guards p resume i j rule s t) (live : RestoreReady initialized i rule s) :
    Related resume p.oldPool p.newPool (p.LiveRel resume initialized)
      (afterRule e i rule) (exec i s) (exec j t) := by
  have projected : Related resume (p.livePolicy initialized).oldPool (p.livePolicy initialized).newPool
      ((p.livePolicy initialized).Rel resume) e s t :=
    related.mapMemory ((p.livePolicy_rel resume initialized _ _).mpr)
  have result := rule_sound slots e i j rule checked (p.livePolicy initialized) resume s t projected
    (live_guards p resume initialized i j rule s t notSave guards live)
  exact result.mapMemory ((p.livePolicy_rel resume initialized _ _).mp)

theorem ready_mark_outside (p : MemoryPolicy) (initialized : Addr → Bool)
    (base : Addr) (bytes : Nat) (outside : p.StoreOutside base bytes) (slot : Addr) (member : slot ∈ p.slots) :
    ready (mark initialized base bytes) slot ↔ ready initialized slot := by
  unfold ready
  constructor <;> intro h k hk
  · simpa only [mark_outside _ _ _ _ (outside.1 slot member k hk)] using h k hk
  · simpa only [mark_outside _ _ _ _ (outside.1 slot member k hk)] using h k hk

theorem MemoryPolicy.live_mark_outside (p : MemoryPolicy) (resume : Addr → Addr → Prop)
    (initialized : Addr → Bool) (base : Addr) (bytes : Nat) (outside : p.StoreOutside base bytes)
    (old new : Mem) (related : p.LiveRel resume initialized old new) :
    p.LiveRel resume (mark initialized base bytes) old new := by
  refine ⟨related.1, ?_, related.2.2⟩
  intro slot member live
  exact related.2.1 slot member ((ready_mark_outside p initialized base bytes outside slot member).mp live)

theorem live_store_rule_sound (slots : Array Addr) (e : Env) (size : Size) (rt rn : Reg) (off : Addr)
    (checked : checkRule slots e (.memory false size rt rn (.offset off))
      (.memory false size rt rn (.offset off)) .store = true)
    (p : MemoryPolicy) (resume : Addr → Addr → Prop) (initialized : Addr → Bool)
    (s t : Arm64.State)
    (related : Related resume p.oldPool p.newPool (p.LiveRel resume initialized) e s t)
    (outside : p.StoreOutside (s.readX rn true+off) size.bytes) :
    Related resume p.oldPool p.newPool
      (p.LiveRel resume (mark initialized (s.readX rn true+off) size.bytes))
      (afterRule e (.memory false size rt rn (.offset off)) .store)
      (exec (.memory false size rt rn (.offset off)) s)
      (exec (.memory false size rt rn (.offset off)) t) := by
  have result := live_rule_no_save_sound slots e _ _ .store checked (by decide)
    p resume initialized s t related outside trivial
  exact result.mapMemory (p.live_mark_outside resume initialized _ _ outside _ _)

def afterInitialized (initialized : Addr → Bool) (i : Instr) (rule : Rule) (s : Arm64.State) : Addr → Bool :=
  match rule with
  | .save => match i with
    | .memory _ _ _ _ (.offset off) => mark initialized (s.readX 6+off) 8
    | _ => initialized
  | .store => match i with
    | .memory _ size _ rn (.offset off) => mark initialized (s.readX rn true+off) size.bytes
    | _ => initialized
  | _ => initialized

theorem live_rule_sound (slots : Array Addr) (e : Env) (i j : Instr) (rule : Rule)
    (checked : checkRule slots e i j rule = true)
    (p : MemoryPolicy) (resume : Addr → Addr → Prop) (initialized : Addr → Bool)
    (s t : Arm64.State)
    (related : Related resume p.oldPool p.newPool (p.LiveRel resume initialized) e s t)
    (guards : Guards p resume i j rule s t) (live : RestoreReady initialized i rule s) :
    Related resume p.oldPool p.newPool
      (p.LiveRel resume (afterInitialized initialized i rule s))
      (afterRule e i rule) (exec i s) (exec j t) := by
  cases rule
  case save =>
    dsimp only [checkRule] at checked
    split at checked <;> simp only [Bool.false_eq_true, Bool.and_eq_true, decide_eq_true_eq,
      beq_iff_eq, and_assoc] at checked
    rcases checked with ⟨rfl, rfl, rfl, rfl, rfl, _, frame, link⟩
    exact live_save_sound p resume initialized e s t related _ frame link guards
  case store =>
    dsimp only [checkRule] at checked
    split at checked <;> simp only [Bool.false_eq_true, Bool.and_eq_true, decide_eq_true_eq,
      beq_iff_eq, and_assoc] at checked
    rcases checked with ⟨rfl, rfl, typed, stored⟩
    exact live_store_rule_sound slots e _ _ _ _ (by simpa [checkRule] using And.intro typed stored)
      p resume initialized s t related guards
  all_goals exact live_rule_no_save_sound slots e i j _ checked (by decide) p resume initialized s t related guards live

theorem pure_no_stores (e : Env) (i : Instr) (checked : checkPure e i = true) (s : Arm64.State) :
    Conformance.stores i s = [] := by
  cases i <;> simp_all [checkPure, pureEffect, Conformance.stores]

theorem checked_initialization (slots : Array Addr) (e : Env) (i j : Instr) (rule : Rule)
    (checked : checkRule slots e i j rule = true) (initialized : Addr → Bool) (s : Arm64.State) :
    afterInitialized initialized i rule s =
      fun addr => initialized addr || Showcase.FragmentV1.FragmentV1Machine.written i s addr := by
  cases rule <;> dsimp only [checkRule] at checked
  case pure =>
    obtain ⟨_, accepted⟩ : i = j ∧ checkPure e i = true := by simpa using checked
    simp [afterInitialized, Showcase.FragmentV1.FragmentV1Machine.written, pure_no_stores e i accepted s]
  all_goals
    split at checked <;> simp only [Bool.false_eq_true, Bool.and_eq_true, Bool.or_eq_true,
      decide_eq_true_eq, beq_iff_eq, and_assoc] at checked
  · rcases checked with ⟨rfl,rfl,rfl,rfl,rfl,_,_,_⟩
    funext addr
    simp [afterInitialized, mark, Showcase.FragmentV1.FragmentV1Machine.written,
      Conformance.stores, address, Size.bytes, State.readX]
  · rcases checked with ⟨rfl,rfl,rfl,rfl,rfl,_,_⟩
    simp [afterInitialized, Showcase.FragmentV1.FragmentV1Machine.written, Conformance.stores]
  · rcases checked with ⟨rfl,rfl,_⟩
    simp [afterInitialized, Showcase.FragmentV1.FragmentV1Machine.written, Conformance.stores]
  · rcases checked with ⟨rfl,rfl,_,_⟩
    funext addr
    simp [afterInitialized, mark, Showcase.FragmentV1.FragmentV1Machine.written, Conformance.stores, address]
  · rcases checked with ⟨rfl,rfl,rfl,_⟩
    simp [afterInitialized, Showcase.FragmentV1.FragmentV1Machine.written, Conformance.stores]
  · rcases checked with ⟨rfl,rfl,rfl,rfl,rfl,rfl,_,_,_,_⟩
    simp [afterInitialized, Showcase.FragmentV1.FragmentV1Machine.written, Conformance.stores]
  · rcases checked with ⟨rfl,rfl,_,_⟩
    simp [afterInitialized, Showcase.FragmentV1.FragmentV1Machine.written, Conformance.stores]
  · rcases checked with ⟨rfl,rfl⟩
    simp [afterInitialized, Showcase.FragmentV1.FragmentV1Machine.written, Conformance.stores]
  · rcases checked with ⟨rfl,rfl⟩
    simp [afterInitialized, Showcase.FragmentV1.FragmentV1Machine.written, Conformance.stores]
  · rcases checked with ⟨rfl,rfl,rfl,rfl,_⟩
    simp [afterInitialized, Showcase.FragmentV1.FragmentV1Machine.written, Conformance.stores]
  · simp [afterInitialized, Showcase.FragmentV1.FragmentV1Machine.written, Conformance.stores]
  · simp [afterInitialized, Showcase.FragmentV1.FragmentV1Machine.written, Conformance.stores]
  · simp [afterInitialized, Showcase.FragmentV1.FragmentV1Machine.written, Conformance.stores]
  · simp [afterInitialized, Showcase.FragmentV1.FragmentV1Machine.written, Conformance.stores]

theorem ghost_rule_step (slots : Array Addr) (e : Env) (i j : Instr) (rule : Rule)
    (checked : checkRule slots e i j rule = true) (s : Paths.MState)
    (decoded : decode (s.machine.mem.readLE s.machine.pc 4) = some i) :
    Showcase.FragmentV1.FragmentV1Machine.step s = some {
      machine := exec i s.machine
      initialized := afterInitialized s.initialized i rule s.machine
      entry := s.entry } := by
  rw [checked_initialization slots e i j rule checked]
  simp [Showcase.FragmentV1.FragmentV1Machine.step, Arm64.step, decoded]

/-- The fast checker used on V2 supplies the paired instruction and every
successor's environment. The remaining origin/footprint guards are explicit. -/
theorem checked_retained_live_step (old new : Array (BitVec 32)) (c : Certificate)
    (uses : UseCertificate) (layout : Layout.check old new c = true)
    (accepted : checkUsesFast old new c uses = true)
    (b : Block) (member : b ∈ c.blocks.toList) (k : Nat) (inside : k < b.words)
    (codeInside : b.oldStart+k < c.oldCodeWords) (row : Row) (i : Instr)
    (atRow : uses.row? (b.oldStart+k) = some row)
    (decoded : old[b.oldStart+k]?.bind decode = some i)
    (retained : ¬ (b.edit = .deleteJump ∧ k+1 = b.words))
    (p : MemoryPolicy) (resume : Addr → Addr → Prop) (initialized : Addr → Bool) (s t : Arm64.State)
    (related : Related resume p.oldPool p.newPool (p.LiveRel resume initialized) row.env s t)
    (live : RestoreReady initialized i row.rule s)
    (guards : ∀ j, new[b.newStart+k]?.bind decode = some j → Guards p resume i j row.rule s t) :
    ∃ j, new[b.newStart+k]?.bind decode = some j ∧
      c.relocate (4*(b.oldStart+k)) = some (4*(b.newStart+k)) ∧
      ∀ dst ∈ successors (continuations old c.oldCodeWords) (4*(b.oldStart+k)) i,
        ∃ next, uses.row? (dst/4) = some next ∧
          Related resume p.oldPool p.newPool
            (p.LiveRel resume (afterInitialized initialized i row.rule s)) next.env (exec i s) (exec j t) := by
  obtain ⟨j, newDecoded, checked, relocated⟩ :=
    checkUsesFast_rule old new c uses layout accepted b member k inside row i atRow decoded retained
  have nextRel := live_rule_sound uses.slots row.env i j row.rule checked p resume initialized s t related
    (guards j newDecoded) live
  simp only [checkUsesFast, Bool.and_eq_true] at accepted
  have edges := List.all_eq_true.mp accepted.1.2 (b.oldStart+k) (List.mem_range.mpr codeInside)
  refine ⟨j, newDecoded, relocated, ?_⟩
  intro dst edge
  obtain ⟨next, atNext, flow⟩ := checkEdges_flow old c uses _ _ row i dst atRow decoded edge edges
  exact ⟨next, atNext, flows_sound _ _ flow _ _ _ _ _ _ nextRel⟩

end Layout.AddressUse

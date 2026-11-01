import Layout.Dscan.Checker
import Layout.Composition
import Layout.LiveRules
import Layout.IndexedRules
import Layout.PCRelation
import Layout.SafetyFrames
import SPromote.Context
import SPromote.ShiftedRegions
import Validator.Lower.FragmentV1.Completion

/-! [inferred] One relation for every layout slice. The old execution supplies
image-specific policy; the new execution changes only control coordinates,
opaque links and translated pool addresses. Counts are independent.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — preserve the canonical universal-entry, safety, observation and ABI boundary.
-/
namespace Layout.Dscan
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000

abbrev MState := FragmentV1Machine.State

/-- [inferred] Only old code offsets name replay cuts. Unbounded PCRel also
admits suffix offsets congruent modulo 2^64, which can move a genuine code PC. -/
def CodeRel (c : Layout.Certificate) (oldBase newBase a b : Addr) : Prop :=
  ∃ o n : Nat, o < 4*c.oldCodeWords ∧ c.relocate o = some n ∧
    a = oldBase+BitVec.ofNat 64 o ∧ b = newBase+BitVec.ofNat 64 n

theorem CodeRel.functional {c : Layout.Certificate} {oldBase newBase a b b' : Addr}
    (extent : 4*c.oldCodeWords ≤ 2^64)
    (left : CodeRel c oldBase newBase a b) (right : CodeRel c oldBase newBase a b') : b = b' := by
  obtain ⟨o,n,small,mapped,oldPC,newPC⟩ := left
  obtain ⟨o',n',small',mapped',oldPC',newPC'⟩ := right
  have offsets := (BitVec.add_right_inj oldBase).mp (oldPC.symm.trans oldPC')
  have equal : o = o' := by
    have nums := congrArg BitVec.toNat offsets
    simp only [BitVec.toNat_ofNat, Nat.mod_eq_of_lt (by omega : o < 2^64),
      Nat.mod_eq_of_lt (by omega : o' < 2^64)] at nums
    exact nums
  subst o'
  have outputs := Option.some.inj (mapped.symm.trans mapped')
  exact newPC.trans ((congrArg (fun k => newBase+BitVec.ofNat 64 k) outputs).trans newPC'.symm)

theorem CodeRel.functional_checked {c : Candidate} (checked : check c = true)
    {oldBase newBase a b b' : Addr}
    (left : CodeRel c.map oldBase newBase a b) (right : CodeRel c.map oldBase newBase a b') : b = b' := by
  have size : c.map.oldCodeWords = 4423 := by
    have parts := checked
    simp only [check, Bool.and_eq_true, beq_iff_eq] at parts
    exact parts.1.1.1
  exact left.functional (by rw [size]; decide) right

theorem CodeRel.toPCRel {c : Layout.Certificate} {oldBase newBase a b : Addr}
    (related : CodeRel c oldBase newBase a b) : PCRel c oldBase newBase a b := by
  obtain ⟨o,n,_,mapped,oldPC,newPC⟩ := related
  exact ⟨o,n,mapped,oldPC,newPC⟩

def FixedByte (a : EntryInput) (address : Addr) : Prop :=
  ∃ region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 a, region.Contains address

def KeptByte (a : EntryInput) (address : Addr) : Prop :=
  FixedByte a address ∧ ∀ offset ∈ SPromote.Context.links,
    ¬ Window (a.frames+BitVec.ofNat 64 offset) 8 address

def newPoolOffset (c : Candidate) : Nat :=
  4*c.map.newCodeWords+(24108-4*4423)

structure Entry (c : Candidate) where
  a : EntryInput
  memory : Mem
  initial : MState
  contract : InputContract lexerS3 a memory
  machine : MachineEntry lexerS3 c.artifact.model.mem c.artifact.model.initialized
    c.artifact.model.reg a memory initial
  artifact : ArtifactEntryFor lexerS3 c.artifact a initial

/-- Pairing may place the old image at a fresh base. Requiring the old image
to fit at the new base would exclude genuine universal target entries. -/
structure Pairing {c : Candidate} (e : Entry c) where
  a : EntryInput
  memory : Mem
  initial : MState
  contract : InputContract lexerS3 a memory
  machine : MachineEntry lexerS3 oldImage.machine.mem oldImage.machine.initialized
    oldImage.machine.reg a memory initial
  artifact : ArtifactEntryFor lexerS3 oldImage.toArtifact a initial
  fixed : SPromote.ShiftedRegions.fixedRegions lexerS3 a =
    SPromote.ShiftedRegions.fixedRegions lexerS3 e.a
  frames : a.frames = e.a.frames
  gp : initial.machine.x = e.initial.machine.x
  sp : initial.machine.sp = e.initial.machine.sp
  flags : initial.machine.flags = e.initial.machine.flags
  vectors : initial.machine.v = e.initial.machine.v
  bytes : ∀ address, FixedByte a address → initial.machine.mem address = e.initial.machine.mem address
  ghosts : ∀ address, FixedByte a address → initial.initialized address = e.initial.initialized address
  policy : MemoryPolicy
  keep : policy.keep = KeptByte a
  slots : policy.slots = SPromote.Context.links.map (fun off => a.frames+BitVec.ofNat 64 off)
  oldPool : policy.oldPool = a.imageBase+24108
  newPool : policy.newPool = e.a.imageBase+BitVec.ofNat 64 (newPoolOffset c)
  poolBytes : policy.poolBytes = 309
  pool : ∀ j, j < 309 →
    initial.machine.mem (policy.oldPool+BitVec.ofNat 64 j) =
      e.initial.machine.mem (policy.newPool+BitVec.ofNat 64 j)
  poolGhosts : ∀ j, j < 309 →
    initial.initialized (policy.oldPool+BitVec.ofNat 64 j) =
      e.initial.initialized (policy.newPool+BitVec.ofNat 64 j)

def Pairing.resume {c : Candidate} {e : Entry c} (p : Pairing e) : Addr → Addr → Prop :=
  Resume oldWords c.map p.a.imageBase e.a.imageBase (p.initial.machine.x 30)

/-- A single actual completed old execution, with no assumed prefix policy. -/
structure OldExecution {c : Candidate} {e : Entry c} (p : Pairing e) where
  observation : Observation
  fuel : Nat
  final : MState
  ran : FragmentV1Machine.run fuel p.initial = some final
  normal : oldImage.machine.normalReturn final
  observed : oldImage.machine.observation p.a final = some observation
  dataSafe : oldImage.machine.dataSafe p.a fuel p.initial
  fetched : oldImage.machine.fetchedPCsValid fuel p.initial
  external : oldImage.machine.externalReturnOnlyAtCompletion fuel p.initial
  stack : oldImage.machine.spConstant fuel p.initial
  link : oldImage.machine.linkRestored p.initial final
  immutable : oldImage.machine.immutablePreserved p.a p.initial final
  abi : ABIFrame p.initial.machine final.machine
  reserved : ReservedConstant fuel p.initial

/-- [observed] Existing old fetch validity supplies a bounded coordinate at
every interior cut, independently of the new relation or any adapter. -/
theorem OldExecution.code_offset {c : Candidate} {e : Entry c} {p : Pairing e}
    (run : OldExecution p) (checked : check c = true) (k : Nat) (before : k < run.fuel)
    (s : MState) (reached : FragmentV1Machine.run k p.initial = some s) :
    ∃ o, o < 4*c.map.oldCodeWords ∧ o % 4 = 0 ∧
      s.machine.pc = p.a.imageBase+BitVec.ofNat 64 o := by
  have raw : Arm64.run k p.initial.machine = some s.machine := by
    rw [← FragmentV1Machine.run_projection, reached]
    rfl
  have valid := run.fetched k before s.machine raw
  have input : p.initial.entry.input = p.a := by rw [p.artifact.canonical]; rfl
  rw [input] at valid
  have coord := SafetyFrames.codePC_coordinate oldImage.words oldImage.codeBitmap p.a.imageBase
    s.machine.pc p.artifact.aligned valid
  have bitmap := valid.2.2
  let word := (s.machine.pc.toNat-p.a.imageBase.toNat)/4
  have inside : word < 4423 := by
    change (List.replicate 4423 true ++ List.replicate 1682 false)[word]? = some true at bitmap
    by_cases inside : word < 4423
    · exact inside
    · rw [List.getElem?_append_right (by simpa using (Nat.le_of_not_gt inside))] at bitmap
      simp only [List.length_replicate, List.getElem?_replicate] at bitmap
      split at bitmap <;> contradiction
  have size : c.map.oldCodeWords = 4423 := by
    have parts := checked
    simp only [check, Bool.and_eq_true, beq_iff_eq] at parts
    exact parts.1.1.1
  exact ⟨4*word,by omega,by omega,coord⟩

inductive Site where
  | normal (rule : Rule)
  | indexed (rule : IndexedRule)

/-- Classification is deterministic, not an arbitrary annotation chosen by
the policy producer. In particular, LR reloads cannot become scalar loads. -/
def site (env : AddressUse.Env) (i : Instr) : Site :=
  match i with
  | .memory load .x 30 6 (.offset _) => .normal (if load then .restore else .save)
  | .memory load _ _ rn (.reg ..) =>
    .indexed (if load then if tag env rn == .pool then .poolLoad else .load else .store)
  | .memory load _ _ rn _ =>
    .normal (if load then if tag env rn == .pool then .poolLoad else .load else .store)
  | .adr .. => .normal .poolAdr
  | .literal .. => .normal .literal
  | .branch true _ => .normal .call
  | .branch false _ => .normal .jump
  | .branchReg .. => .normal .ret
  | .branchCond .. | .compareBranch .. | .testBranch .. => .normal .condition
  | .addSub _ _ _ _ rn _ => if tag env rn == .pool then .normal .poolAdd else .normal .pure
  | _ => .normal .pure

def siteCheck (env : AddressUse.Env) (i : Instr) : Bool :=
  match site env i with
  | .normal rule => checkRule
      (SPromote.Context.links.map (BitVec.ofNat 64)).toArray env i i rule
  | .indexed rule => checkIndexed env i i rule

def siteAfter (env : AddressUse.Env) (i : Instr) : AddressUse.Env :=
  match site env i with
  | .normal rule => afterRule env i rule
  | .indexed rule => afterIndexed env i rule

def entryEnv : AddressUse.Env := fun r => if r.val = 30 then .link else .data

def ExitEnv (env : AddressUse.Env) : Prop :=
  tag env 30 = .link ∧ ∀ r : Fin 31,
    (r.val ∈ [0,1,2,18] ∨ 19 ≤ r.val ∧ r.val ≤ 29) → env r = .data

structure Typing {c : Candidate} {e : Entry c} {p : Pairing e} (run : OldExecution p) where
  env : Nat → AddressUse.Env
  initial : env 0 = entryEnv
  step : ∀ k, k < run.fuel → ∀ s i,
    FragmentV1Machine.run k p.initial = some s →
    decode (s.machine.mem.readLE s.machine.pc 4) = some i →
    siteCheck (env k) i = true ∧ env (k+1) = siteAfter (env k) i
  terminal : ExitEnv (env run.fuel)

/-- Old-side memory evidence, with full byte windows. ADR and BL guards
involving new PCs are deliberately left to the checked control slices. -/
def AccessAt {c : Candidate} {e : Entry c} (p : Pairing e)
    (env : AddressUse.Env) (i : Instr) (s : MState) : Prop :=
  match site env i with
  | .indexed rule => indexedGuards p.policy i rule s.machine
  | .normal rule =>
    match rule, i with
    | .load, .memory _ size _ rn (.offset off) =>
      ∀ byte, byte < size.bytes → p.policy.keep (s.machine.readX rn true+off+BitVec.ofNat 64 byte)
    | .store, .memory _ size _ rn (.offset off) =>
      p.policy.StoreOutside (s.machine.readX rn true+off) size.bytes
    | .poolLoad, .memory _ size _ rn (.offset off) =>
      ∃ offset : Nat, s.machine.readX rn+off = p.policy.oldPool+BitVec.ofNat 64 offset ∧
        offset+size.bytes ≤ p.policy.poolBytes
    | .save, .memory _ _ _ _ (.offset off) => s.machine.readX 6+off ∈ p.policy.slots
    | .restore, .memory _ _ _ _ (.offset off) =>
      s.machine.readX 6+off ∈ p.policy.slots ∧ ready s.initialized (s.machine.readX 6+off)
    | .literal, .literal vector _ off =>
      ∃ offset : Nat, s.machine.pc+off = p.policy.oldPool+BitVec.ofNat 64 offset ∧
        offset+(if vector then 16 else 8) ≤ p.policy.poolBytes
    | _, _ => True

def AccessPolicy {c : Candidate} {e : Entry c} {p : Pairing e}
    (run : OldExecution p) (typing : Typing run) : Prop :=
  ∀ k, k < run.fuel → ∀ s i, FragmentV1Machine.run k p.initial = some s →
    decode (s.machine.mem.readLE s.machine.pc 4) = some i → AccessAt p (typing.env k) i s

/-- One relation at every old step boundary, including the returned boundary.
All vector lanes agree, even where scalar liveness would omit v8–v15. -/
structure Related {c : Candidate} {e : Entry c} {p : Pairing e}
    (run : OldExecution p) (typing : Typing run) (k : Nat) (s t : MState) : Prop where
  bound : k ≤ run.fuel
  reached : FragmentV1Machine.run k p.initial = some s
  oldEntry : s.entry = p.initial.entry
  newEntry : t.entry = e.initial.entry
  state : AddressUse.Related p.resume p.policy.oldPool p.policy.newPool
    (p.policy.LiveRel p.resume s.initialized) (typing.env k) s.machine t.machine
  ghosts : ∀ address, FixedByte p.a address → s.initialized address = t.initialized address
  poolGhosts : ∀ j, j < 309 →
    s.initialized (p.policy.oldPool+BitVec.ofNat 64 j) = t.initialized (p.policy.newPool+BitVec.ofNat 64 j)
  oldPlaced : Placed oldImage.words p.a.imageBase s.machine.mem
  newPlaced : Placed c.artifact.words e.a.imageBase t.machine.mem
  pc : k < run.fuel → CodeRel c.map p.a.imageBase e.a.imageBase s.machine.pc t.machine.pc
  returned : k = run.fuel → t.machine.pc = e.initial.machine.x 30

/-- Every interior target instruction supplies actual decode, safe access,
valid fetch and reserved-register evidence on this SAME code list. -/
structure Segment (c : Candidate) (code : List Instr) (s : MState) : Prop where
  decoded : Word.Decodes code s
  safe : Word.Safe code s
  inCode : Word.InCode c.artifact code s
  reserved : ∀ i ∈ code, ReservedInstruction i

def Advance {c : Candidate} {e : Entry c} {p : Pairing e}
    (run : OldExecution p) (typing : Typing run) (k : Nat) (s' t : MState) : Prop :=
  ∃ code : List Instr, code.length ≤ 2 ∧ Segment c code t ∧
    Related run typing (k+1) s' (Word.execute code t)

end Layout.Dscan

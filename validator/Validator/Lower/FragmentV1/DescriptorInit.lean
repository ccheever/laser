import Validator.Lower.FragmentV1.SlotValues

/-!
[inferred] Whole descriptor-initialization lists compose the actual constant,
copy and add/store blocks. Independent targets retain earlier values; sources
are captured slots disjoint from every target. Private bytes start arbitrary.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — derive all descriptor values and initialization from actual stores.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1 FragmentV1Machine
namespace Recipe
namespace DescriptorInit
set_option backward.isDefEq.respectTransparency false
attribute [-simp] Lower.exec_memory

inductive Op where
  | constant (target : Nat) (value : Addr)
  | copy (target source : Nat)
  | add (target source : Nat) (delta : Addr)

def Op.target : Op → Nat
  | .constant target _ | .copy target _ | .add target _ _ => target

def Op.source : Op → Option Nat
  | .constant .. => none
  | .copy _ source | .add _ source _ => some source

def Op.value (base : Addr) (mem : Mem) : Op → Addr
  | .constant _ value => value
  | .copy _ source => mem.readLE (base+BitVec.ofNat 64 source) 8
  | .add _ source delta => mem.readLE (base+BitVec.ofNat 64 source) 8+delta

def Op.code : Op → List Arm64.Instr
  | .constant target value => constantSlot target value
  | .copy target source => copySlot target source
  | .add target source delta => addSlot target source delta

def code (ops : List Op) : List Arm64.Instr := ops.flatMap Op.code

theorem code_cons (op : Op) (rest : List Op) : code (op::rest) = op.code++code rest := rfl

def Separate (base : Addr) (x y : Nat) : Prop :=
  ∀ i, i < 8 → ∀ j, j < 8 →
    base+BitVec.ofNat 64 x+BitVec.ofNat 64 i ≠ base+BitVec.ofNat 64 y+BitVec.ofNat 64 j

theorem Op.base (op : Op) (s : Arm64.State) :
    (Lower.execList op.code s).x 6 = s.x 6 := by
  cases op <;> simp [Op.code, constantSlot, copySlot, addSlot, compactMemoryAt_store_other,
    compactMemoryAt_load_other, compactConstant_other, Recipe.add_correct, write_reg_other]

theorem Op.mem (op : Op) (s : Arm64.State) :
    (Lower.execList op.code s).mem =
      s.mem.writeLE (s.x 6+BitVec.ofNat 64 op.target) 8 (op.value (s.x 6) s.mem) := by
  cases op <;> simp only [Op.code, Op.target, Op.value, constantSlot_mem, copySlot_mem, addSlot_mem]

theorem Op.target_value (op : Op) (s : Arm64.State) :
    (Lower.execList op.code s).mem.readLE (s.x 6+BitVec.ofNat 64 op.target) 8 =
      op.value (s.x 6) s.mem := by
  rw [Op.mem]
  exact readLE_writeLE _ _ 8 _ (by decide)

theorem Op.read_frame (op : Op) (s : Arm64.State) (base : Addr) (off : Nat)
    (hb : s.x 6 = base) (hs : Separate base off op.target) :
    (Lower.execList op.code s).mem.readLE (base+BitVec.ofNat 64 off) 8 =
      s.mem.readLE (base+BitVec.ofNat 64 off) 8 := by
  rw [Op.mem, hb]
  exact readLE_writeLE_frame _ _ _ _ _ _ hs

theorem Op.value_frame (op previous : Op) (s : Arm64.State) (base : Addr)
    (hb : s.x 6 = base)
    (hs : ∀ source, op.source = some source → Separate base source previous.target) :
    op.value base (Lower.execList previous.code s).mem = op.value base s.mem := by
  cases op with
  | constant target value => rfl
  | copy target source => exact previous.read_frame s base source hb (hs source rfl)
  | add target source delta =>
    exact congrArg (·+delta) (previous.read_frame s base source hb (hs source rfl))

theorem code_base (ops : List Op) (s : Arm64.State) :
    (Lower.execList (code ops) s).x 6 = s.x 6 := by
  induction ops generalizing s with
  | nil => rfl
  | cons op rest ih => rw [code_cons, Lower.execList_append, ih, Op.base]

theorem code_read_frame (ops : List Op) (s : Arm64.State) (base : Addr) (off : Nat)
    (hb : s.x 6 = base) (hs : ∀ op ∈ ops, Separate base off op.target) :
    (Lower.execList (code ops) s).mem.readLE (base+BitVec.ofNat 64 off) 8 =
      s.mem.readLE (base+BitVec.ofNat 64 off) 8 := by
  induction ops generalizing s with
  | nil => rfl
  | cons op rest ih =>
    rw [code_cons, Lower.execList_append,
      ih _ ((op.base s).trans hb) (fun op hm => hs op (by simp [hm]))]
    exact op.read_frame s base off hb (hs op (by simp))

theorem values (ops : List Op) (s : Arm64.State) (base : Addr) (hb : s.x 6 = base)
    (ht : ops.Pairwise (fun x y => Separate base x.target y.target))
    (hs : ∀ op ∈ ops, ∀ previous ∈ ops, ∀ source, op.source = some source →
      Separate base source previous.target) :
    ∀ op ∈ ops, (Lower.execList (code ops) s).mem.readLE
      (base+BitVec.ofNat 64 op.target) 8 = op.value base s.mem := by
  induction ops generalizing s with
  | nil => simp
  | cons head rest ih =>
    obtain ⟨hfirst,hrest⟩ := List.pairwise_cons.mp ht
    intro op hm
    rcases List.mem_cons.mp hm with heq | hm
    · subst op
      rw [code_cons, Lower.execList_append,
        code_read_frame rest _ base head.target ((head.base s).trans hb) hfirst]
      simpa only [hb] using head.target_value s
    · have hi := ih (Lower.execList head.code s) ((head.base s).trans hb) hrest
        (fun op ho previous hp source hsource => hs op (by simp [ho]) previous (by simp [hp]) source hsource)
        op hm
      rw [Op.value_frame op head s base hb
        (fun source hsource => hs op (by simp [hm]) head (by simp) source hsource)] at hi
      simpa only [code_cons, Lower.execList_append] using hi

theorem Op.initialized (op : Op) (s : FragmentV1Machine.State) :
    SlotInitialized (Word.execute op.code s) (s.machine.x 6+BitVec.ofNat 64 op.target) := by
  cases op with
  | constant target value => exact constantSlot_initialized s target value
  | copy target source => exact copySlot_initialized s target source
  | add target source delta =>
    let prefix_ := compactMemoryAt true .x 0 6 source ++ compactConstant 1 delta ++ [Recipe.add 0 0 1]
    have hb : (Word.execute prefix_ s).machine.x 6 = s.machine.x 6 := by
      rw [Word.execute_machine]
      simp [prefix_, Recipe.add_correct, compactConstant_other, compactMemoryAt_load_other]
    have hi := compactMemoryAt_initializes (Word.execute prefix_ s) 0 6 target (by decide)
    rw [hb] at hi
    simpa only [Op.code, addSlot, Op.target, Word.execute_append, prefix_, List.append_assoc] using hi

theorem initialized (ops : List Op) (s : FragmentV1Machine.State) :
    ∀ op ∈ ops, SlotInitialized (Word.execute (code ops) s)
      (s.machine.x 6+BitVec.ofNat 64 op.target) := by
  induction ops generalizing s with
  | nil => simp
  | cons head rest ih =>
    intro op hm
    rw [code_cons, Word.execute_append]
    rcases List.mem_cons.mp hm with heq | hm
    · subst op
      intro j hj
      exact Word.execute_initialized _ _ _ (head.initialized s j hj)
    · have hi := ih (Word.execute head.code s) op hm
      have hb : (Word.execute head.code s).machine.x 6 = s.machine.x 6 := by
        rw [Word.execute_machine]; exact head.base s.machine
      simpa only [hb] using hi

/-- Exact order of B2's derived descriptors after its store-only capture. -/
def ingress (entry : EntryBinding) (source tokens refusals levels saved : DescriptorHome)
    (frameOffset logicalLength tokenCapacity : Nat) : List Op :=
  [.add (frameOffset+source.lengthOffset) (frameOffset+logicalLength) (BitVec.ofNat 64 entry.paddingBytes),
   .copy (frameOffset+tokens.lengthOffset) (frameOffset+tokenCapacity),
   .constant (frameOffset+refusals.lengthOffset) 20,
   .constant (frameOffset+levels.lengthOffset) (BitVec.ofNat 64 entry.levelCount),
   .constant (frameOffset+saved.lengthOffset) (BitVec.ofNat 64 entry.levelCount),
   .add (frameOffset+saved.baseOffset) (frameOffset+levels.baseOffset)
     (BitVec.ofNat 64 (entry.levelCount*entry.levelStride))]

theorem ingress_values (entry : EntryBinding) (source tokens refusals levels saved : DescriptorHome)
    (frameOffset logicalLength tokenCapacity : Nat) (s : Arm64.State) (base scratch : Addr) (n cap : Nat)
    (hb : s.x 6 = base)
    (hn : s.mem.readLE (base+BitVec.ofNat 64 (frameOffset+logicalLength)) 8 = BitVec.ofNat 64 n)
    (hc : s.mem.readLE (base+BitVec.ofNat 64 (frameOffset+tokenCapacity)) 8 = BitVec.ofNat 64 cap)
    (hl : s.mem.readLE (base+BitVec.ofNat 64 (frameOffset+levels.baseOffset)) 8 = scratch)
    (ht : (ingress entry source tokens refusals levels saved frameOffset logicalLength tokenCapacity).Pairwise
      (fun x y => Separate base x.target y.target))
    (hs : ∀ op ∈ ingress entry source tokens refusals levels saved frameOffset logicalLength tokenCapacity,
      ∀ previous ∈ ingress entry source tokens refusals levels saved frameOffset logicalLength tokenCapacity,
      ∀ off, op.source = some off → Separate base off previous.target) :
    let final := Lower.execList
      (code (ingress entry source tokens refusals levels saved frameOffset logicalLength tokenCapacity)) s
    final.mem.readLE (base+BitVec.ofNat 64 (frameOffset+source.lengthOffset)) 8 =
      BitVec.ofNat 64 (n+entry.paddingBytes) ∧
    final.mem.readLE (base+BitVec.ofNat 64 (frameOffset+tokens.lengthOffset)) 8 = BitVec.ofNat 64 cap ∧
    final.mem.readLE (base+BitVec.ofNat 64 (frameOffset+refusals.lengthOffset)) 8 = 20 ∧
    final.mem.readLE (base+BitVec.ofNat 64 (frameOffset+levels.lengthOffset)) 8 = BitVec.ofNat 64 entry.levelCount ∧
    final.mem.readLE (base+BitVec.ofNat 64 (frameOffset+saved.lengthOffset)) 8 = BitVec.ofNat 64 entry.levelCount ∧
    final.mem.readLE (base+BitVec.ofNat 64 (frameOffset+saved.baseOffset)) 8 =
      scratch+BitVec.ofNat 64 (entry.levelCount*entry.levelStride) := by
  have hall := values (ingress entry source tokens refusals levels saved frameOffset logicalLength tokenCapacity)
    s base hb ht hs
  refine ⟨?_,?_,?_,?_,?_,?_⟩
  · have hfirst := hall
      (.add (frameOffset+source.lengthOffset) (frameOffset+logicalLength) (BitVec.ofNat 64 entry.paddingBytes))
      (by simp [ingress])
    simp only [Op.target, Op.value] at hfirst
    rw [hn, ← BitVec.ofNat_add] at hfirst
    exact hfirst
  · simpa only [Op.target, Op.value, hc] using hall
      (.copy (frameOffset+tokens.lengthOffset) (frameOffset+tokenCapacity)) (by simp [ingress])
  · exact hall (.constant (frameOffset+refusals.lengthOffset) 20) (by simp [ingress])
  · exact hall (.constant (frameOffset+levels.lengthOffset) (BitVec.ofNat 64 entry.levelCount)) (by simp [ingress])
  · exact hall (.constant (frameOffset+saved.lengthOffset) (BitVec.ofNat 64 entry.levelCount)) (by simp [ingress])
  · simpa only [Op.target, Op.value, hl] using hall
      (.add (frameOffset+saved.baseOffset) (frameOffset+levels.baseOffset)
        (BitVec.ofNat 64 (entry.levelCount*entry.levelStride))) (by simp [ingress])

#print axioms values
#print axioms initialized
#print axioms ingress_values
end DescriptorInit
end Recipe
end Validator.Lower.FragmentV1

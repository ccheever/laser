-- @ref LLP 0050.001.008#review-of-the-placement-rule
import ObserveField
open ArmBlock Laser.Edit Laser.Edit.K.Product
namespace PCs.Machine.Test
set_option maxHeartbeats 3000000
set_option maxRecDepth 8192

-- Two successful stores followed by an unknown opcode. The first
-- store rewrites a zero. A hypothetical dense store at 101 hits a tag.
def slots : View := ⟨100,2⟩
def views : Views
  | 0 => ⟨0,3⟩
  | 1 => slots
  | _ => ⟨64,256⟩

def sizeAt (i : Nat) := (Quoted.table2_7[i]?.getD 0) % 256

def heap : Heap := fun i =>
  if i = 0 then word 0xff0101
  else if 16 ≤ i ∧ i < 80 then
    let j := 4*(i-16)
    word (sizeAt j + 256*sizeAt (j+1) + 65536*sizeAt (j+2) + 16777216*sizeAt (j+3))
  else if i = 100 then word 0 else word (1000+i)

def env (base : Nat) : Env := ⟨base,fun p => some (heap (p/4)).toNat,512⟩
def start : State := ⟨fun i => [0,3,400,2,64,256,512][i]?.getD 0,
  fun _ => ⟨0,0,0,0⟩,⟨false,false⟩,none⟩

theorem widths : table (projected heap) (views 2) = width := by
  funext w
  have byte (i) : sizeAt i < 256 := Nat.mod_lt _ (by decide)
  have eq : sizeAt w.val = width w := by
    have bound : width w < 256 := Nat.lt_of_le_of_lt Nat.and_le_right (by decide : 15 < 256)
    simp [sizeAt,(lookup w).2,Nat.mod_eq_of_lt bound]
  rw [← eq]
  let j := 4*((64+w.val)/4-16)
  have small : sizeAt j + 256*sizeAt (j+1) + 65536*sizeAt (j+2) + 16777216*sizeAt (j+3) < 2^32 := by
    have := byte j; have := byte (j+1); have := byte (j+2); have := byte (j+3); omega
  change (((heap ((64+w.val)/4)).toNat >>> (8*((64+w.val)%4))) % 256) = _
  rw [heap,ite_eq_right (by omega),ite_eq_left (by omega)]
  change (((word _).toNat >>> (8*((64+w.val)%4))) % 256) = _
  rw [BitVec.toNat_ofNat, Nat.mod_eq_of_lt small, Nat.shiftRight_eq_div_pow]
  have a := byte j; have b := byte (j+1); have c := byte (j+2); have d := byte (j+3)
  have pos : j+(64+w.val)%4 = w.val := by unfold j; omega
  have four := Nat.mod_lt (64+w.val) (by decide : 0 < 4)
  generalize (64+w.val)%4 = k at *
  have cases : k = 0 ∨ k = 1 ∨ k = 2 ∨ k = 3 := by omega
  conv => rhs; rw [← pos]
  rcases cases with rfl|rfl|rfl|rfl <;> simp <;> omega

theorem usable {ws : Words} {pc target : Nat} (f : Field) (small : f.stride ≤ 2)
    (a : 1024 ≤ pc) (b : 1024 ≤ target) :
    Ready f ws pc target (2*f.stride) views (env target) start heap := by
  refine ⟨rfl,?_,?_,?_,?_,?_,?_,?_,?_,?_,rfl,widths⟩
  · constructor <;> rfl
  · constructor <;> simp [legal,separate,views,slots,env,limit]
  · constructor <;> simp [Field.region,separate,slots,views,env] <;> omega
  · simp [views,Field.region,slots,Nat.mul_comm]
  · simp [views,slots]; omega
  · simp [Apart,Field.region,separate,env,views,slots]; omega
  · simp [separate,Field.region,views,slots]; omega
  · right; exact Nat.le_trans (by decide : 512+8 ≤ 1024) a
  · intro i
    simp [env]

theorem exampleCall {ws : Words} {pc target call bl op : Nat} {f : Field}
    (small : f.stride ≤ 2) (a : 1024 ≤ pc) (b : 1024 ≤ target) (host : 1024 ≤ call)
    (linked : Called f ws call bl pc op target) :
    PCs.Machine.invoke call bl start = some (pc,start.set 30 (call+4)) ∧
    Fulfilled f ws pc op target views (env target) (start.set 30 (call+4)) heap ⟨call,8⟩ := by
  apply linked.2.2.2 (usable f small a b)
  · simp [separate,Field.region,views,slots]; omega
  · right; exact Nat.le_trans (by decide : 512+8 ≤ 1024) host

-- The source or table starts just inside the last record. A separate
-- case puts the return slot over the final pair of words.
example {ws pc base capacity s g} :
    ¬ Ready Field.tagged ws pc base capacity
      (fun i => if i = 0 then ⟨412,1⟩ else views i) (env base) s g :=
  fun ready => (by unfold separate; decide : ¬ separate ⟨412,1⟩ (Field.tagged.region slots))
    ready.storage.bytes

example {ws pc base capacity s g} :
    ¬ Ready Field.tagged ws pc base capacity
      (fun i => if i = 2 then ⟨412,256⟩ else views i) (env base) s g :=
  fun ready => (by unfold separate; decide : ¬ separate ⟨412,256⟩ (Field.tagged.region slots))
    ready.storage.widths

example {ws pc base capacity s g} :
    ¬ Ready Field.tagged ws pc base capacity views { env base with output := 408 } s g :=
  fun ready => (by unfold separate; decide : ¬ separate ⟨408,8⟩ (Field.tagged.region slots))
    ready.storage.answer

theorem short {ws pc target} :
    ¬ Ready Field.tagged ws pc target 3 views (env target) start heap :=
  fun ready => (by decide : ¬ 4 ≤ 3) ready.extent

-- The last tag is disjoint from the dense lane. The record layout
-- must exclude it from the source, table and return slot loans.
example : separate ⟨412,1⟩ slots ∧ ¬ separate ⟨412,1⟩ (Field.tagged.region slots) := by
  unfold separate
  decide

example : (Field.tagged.addr slots 1 = 408 ∧ Field.dense.addr slots 1 = 404) ∧
    (List.range 2).map (Field.tagged.addr slots) ≠ [400,404] ∧
    (List.range 2).map (Field.tagged.addr slots) ≠ [400,404,408] ∧
    (List.range 2).map (Field.tagged.addr slots) ≠ [408] := by decide

def probe (f : Field) := do
  let r ← Quoted.closed0 (projected heap) views (pull f slots heap)
  let result ← Quoted.closed1 (projected heap) views (pull f slots heap)
  return (r.values,r.events,result.values,result.events)

example : probe Field.tagged = some ([2,0,2,2,255],
    [.wrote 101 (word 1),.wrote 100 (word 0)],[limit],[.returned 0]) := by decide +kernel

#print axioms usable
#print axioms exampleCall
end PCs.Machine.Test

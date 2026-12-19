-- @ref LLP 0050.001.008#review-of-the-placement-rule
import ObserveField
open ArmBlock Laser.Edit Laser.Edit.K.Product
namespace PCs.Machine.Test
set_option maxHeartbeats 3000000
set_option maxRecDepth 8192

-- With two slots the scan can stop on capacity. With three it
-- encounters the unassigned opcode 255 after the same two stores.
def slots : View := ⟨100,2⟩
def window (n : Nat) : Views
  | 0 => ⟨0,3⟩
  | 1 => ⟨100,n⟩
  | _ => ⟨64,256⟩
def views := window 2

def sizeAt (i : Nat) := (Quoted.table2_7[i]?.getD 0) % 256

def heap : Heap := fun i =>
  if i = 0 then word 0xff0101
  else if 16 ≤ i ∧ i < 80 then
    let j := 4*(i-16)
    word (sizeAt j + 256*sizeAt (j+1) + 65536*sizeAt (j+2) + 16777216*sizeAt (j+3))
  else if i = 100 then word 0 else word (1000+i)

def env (base : Nat) : Env := ⟨base,fun p => some (heap (p/4)).toNat,512⟩
def initial (n : Nat) : State := ⟨fun i => [0,3,400,n,64,256,512][i]?.getD 0,
  fun _ => ⟨0,0,0,0⟩,⟨false,false⟩,none⟩

def start := initial 2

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

theorem usable {ws : Words} {pc target : Nat} (f : Field) (small : f.stride ≤ 3)
    (a : 1024 ≤ pc) (b : 1024 ≤ target) :
    ∀ n, n ≤ 3 → Ready f ws pc target (n*f.stride) (window n) (env target) (initial n) heap := by
  intro n count
  refine ⟨rfl,?_,?_,?_,?_,?_,?_,?_,?_,?_,rfl,widths⟩
  · constructor <;> try rfl
    change W n = n
    exact Nat.mod_eq_of_lt (by omega)
  · constructor <;> simp [legal,separate,window,env,limit] <;> omega
  · have span : f.stride*n ≤ 3*3 := Nat.mul_le_mul small count
    constructor <;> simp [Field.region,separate,window,env] <;> omega
  · simp [window,Field.region,Nat.mul_comm]
  · have := Nat.mul_le_mul count small
    simp [window]; omega
  · have := Nat.mul_le_mul small count
    simp [Apart,Field.region,separate,env,window]; omega
  · have := Nat.mul_le_mul small count
    simp [separate,Field.region,window]; omega
  · right; exact Nat.le_trans (by decide : 512+8 ≤ 1024) a
  · intro i
    simp [env]

theorem exampleCall {ws : Words} {pc target call bl op : Nat} {f : Field}
    (small : f.stride ≤ 3) (a : 1024 ≤ pc) (b : 1024 ≤ target) (host : 1024 ≤ call)
    (linked : Called f ws call bl pc op target) :
    ∀ n, n ≤ 3 → PCs.Machine.invoke call bl (initial n) = some (pc,(initial n).set 30 (call+4)) ∧
    Fulfilled f ws pc op target (window n) (env target) ((initial n).set 30 (call+4)) heap ⟨call,8⟩ := by
  intro n count
  apply linked.2.2.2 (usable f small a b n count)
  · have := Nat.mul_le_mul small count
    simp [separate,Field.region,window]; omega
  · right; exact Nat.le_trans (by decide : 512+8 ≤ 1024) host

theorem exampleDirect {ws : Words} {target call bl : Nat} {f : Field}
    (small : f.stride ≤ 3) (b : 1024 ≤ target) (host : 1024 ≤ call)
    (linked : Direct f ws call bl target) :
    ∀ n, n ≤ 3 → PCs.Machine.invoke call bl (initial n) = some (target,(initial n).set 30 (call+4)) ∧
    Delivered f ws call target (window n) (env target) ((initial n).set 30 (call+4)) heap ⟨call,8⟩ := by
  intro n count
  apply linked.2.2.2.2.2.2 (usable f small host b n count)
  · have := Nat.mul_le_mul small count
    simp [separate,Field.region,window]; omega
  · right; exact Nat.le_trans (by decide : 512+8 ≤ 1024) host

-- @ref LLP 0050.001.008#one-contract-across-store-schedules
-- An ordinary offset store away from the slot cannot silently publish.
example : exec (env 0) 0 start (.store 9 2 (.plus 4)) = none := by decide +kernel

-- Neither a scratch edit nor a second publication may follow publication.
example {ws pc k t e w d a off x} {s : State}
    (code : fetch ws pc = some (.act (.store d a off)))
    (published : s.result = some x) (progress : pc ≠ k) :
    ¬ ArmBlock.Edit.Runs ws e pc s w k t := by
  intro run
  cases run with
  | same => exact progress rfl
  | plain h step =>
    rw [code] at h
    cases h
    simp [next,exec,guard,published] at step
    contradiction
  | storeAt _ empty => rw [published] at empty; contradiction
  | store h | storeW h | storePost h => rw [code] at h; cases h

example : ¬ ArmBlock.Edit.SlotFor 8 (env 0) [(516,1)] := by
  intro h
  have bad := h.2.2 516 1 (by simp)
  simp [env] at bad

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

def probeAt (f : Field) (n : Nat) := do
  let d := window n 1
  let r ← Quoted.closed0 (projected heap) (window n) (pull f d heap)
  let result ← Quoted.closed1 (projected heap) (window n) (pull f d heap)
  return (r.values,r.events,result.values,result.events)
def probe (f : Field) := probeAt f 2

example : probe Field.tagged = some ([2,0,2,2,255],
    [.wrote 101 (word 1),.wrote 100 (word 0)],[limit],[.returned 0]) := by decide +kernel

-- @ref LLP 0050.001.008#checking-both-choices
def inside := Field.ofLane 3 1 (by decide)
def finalPC := Field.ofLane 3 2 (by decide)
example : (List.range 2).map (inside.addr slots) = [404,416] ∧
    (List.range 2).map (finalPC.addr slots) = [408,420] ∧
    probe inside = probe Field.tagged ∧ probe finalPC = probe Field.tagged := by decide +kernel
example :
    probeAt inside 3 = probe Field.tagged ∧ probeAt finalPC 3 = probe Field.tagged := by decide +kernel

-- A valid first opcode and invalid second leave one edit even
-- when storing zero did not change the old PC. No PC is published.
def failedSecond := do
  let g : Heap := fun i => if i = 0 then word 0x01ff01
    else if i = 101 then word 0 else heap i
  let v := window 3
  let h := pull inside (v 1) g
  let row ← Quoted.closed0 (projected g) v h
  let result ← Quoted.closed1 (projected g) v h
  return (row.events,result.values,result.events)
example : failedSecond = some ([.wrote 100 (word 0)],[limit],[.returned 0]) := by decide +kernel

-- Keep the bytes constant except at position two. Only the
-- three-slot consumer can publish the third PC on success.
def third (n : Nat) (wire : Nat) := do
  let g : Heap := fun i => if i = 0 then word (0x0101 + 65536*wire) else heap i
  let result ← Quoted.closed1 (projected g) (window n) (pull inside (window n 1) g)
  return result.values
example : third 2 255 = some [limit] ∧ third 2 1 = some [limit] ∧
    third 3 255 = some [limit] ∧ third 3 1 = some [2] := by decide +kernel

example {ws pc base capacity s g} :
    ¬ Ready inside ws pc base capacity
      (fun i => if i = 0 then ⟨400,1⟩ else views i) (env base) s g :=
  fun ready => (by unfold separate; decide : ¬ separate ⟨400,1⟩ (inside.region slots))
    ready.storage.bytes
example {ws pc base capacity s g} :
    ¬ Ready inside ws pc base capacity
      (fun i => if i = 2 then ⟨420,256⟩ else views i) (env base) s g :=
  fun ready => (by unfold separate; decide : ¬ separate ⟨420,256⟩ (inside.region slots))
    ready.storage.widths
example {ws pc target} :
    ¬ Ready finalPC ws pc target 5 views (env target) start heap :=
  fun ready => (by decide : ¬ 6 ≤ 5) ready.extent

#print axioms usable
#print axioms exampleDirect
#print axioms exampleCall
end PCs.Machine.Test

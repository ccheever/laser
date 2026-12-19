-- @ref LLP 0049.017.010.003#a-ranked-rule-at-loop-headers
import Fare
import Receipt
namespace Trail.Feed
open ArmBlock Laser.Portable

def uses (a : Views) (m : Memory) (p q : Nat) (s : State) :=
  s.result = none ∧ s.r 0 = a.ptr ∧ W (s.r 1) = a.cap ∧
    m p = some (W (s.r 2)) ∧ s.r 3 = q

-- Interpret the actual result event, leaving memory alone if absent.
def delivered (e : Env) (t : State) : Memory :=
  match t.result with
  | some x => update e.read e.output x
  | none => e.read

def consumed (a : Views) (e : Env) (w : Writes) (i n q : Nat) :=
  let after := publishedEnv e w i n q
  after.read e.output = some n ∧ after.read (e.output+4) = some i ∧
  (∃ s, uses a after.read e.output q s) ∧
  ∃ xs, Fare.prefixAt (Edit.replay e w).read a.ptr n xs ∧ Fare.prefixAt after.read a.ptr n xs ∧
    stored a e w i n q (Fare.total xs n) ∧
    ∀ s, uses a after.read e.output q s →
      W (s.r 2) = n ∧ Edit.Slot after [] ∧
      run after.read (3*n+5) (initial s.r reader.source.params 0) reader.source.body =
          .value (Fare.total xs n) ∧
      ∃ k t, Edit.Runs reader.words after 0 s [] k t ∧ fetch reader.words k = some .ret ∧
        t.r 0 = 0 ∧ t.result = some (Fare.total xs n) ∧ reader.frame.kept s t ∧
        delivered after t = receipt e w i n q (Fare.total xs n)

theorem transfer {a : Views} {e : Env} {w : Writes} {i n q : Nat}
    (outSlot : Slot e) (inside : Wide.inside a.ptr a.cap w = true)
    (loan : Loans a e) (slot : ConsumerSlot a e q)
    (le : i ≤ a.len) (mem : accessible a (Edit.replay e w).read n) :
    consumed a e w i n q := by
  obtain ⟨_,small,valid,cells⟩ := mem
  have bound := loan.len
  have size : n < 4294967296 := by omega
  let r := publishedEnv e w i n q
  have parts : r.read e.output = some n ∧ r.read (e.output+4) = some i :=
    published (Edit.replay e w) i n (by omega) size
  refine ⟨parts.1,parts.2,?_,?_⟩
  · let s : State := ⟨fun j => [a.ptr,a.cap,n,q][j]?.getD 0,fun _ => ⟨0,0,0,0⟩,
      ⟨false,false⟩,none⟩
    refine ⟨s,rfl,rfl,?_,?_,rfl⟩
    · exact Nat.mod_eq_of_lt (show a.cap < 4294967296 by omega)
    · exact parts.1.trans (congrArg some (Nat.mod_eq_of_lt size).symm)
  let xs := fun j => ((Edit.replay e w).read (a.ptr+4*j)).getD 0
  have before : Fare.prefixAt (Edit.replay e w).read a.ptr n xs := by
    intro j hj
    obtain ⟨x,cell⟩ := cells j hj
    simp [xs,cell]
  have after : Fare.prefixAt r.read a.ptr n xs := by
    intro j hj
    have free := loan.data (by omega)
    have far : a.ptr+4*j < e.output ∨ e.output+8 ≤ a.ptr+4*j := by omega
    exact (Wide.untouched (Edit.replay e w) (pack i n) _ far).trans (before j hj)
  refine ⟨xs,before,after,preserve outSlot loan slot inside parts.1 parts.2 _,?_⟩
  intro s called
  obtain ⟨clear,ptr,cap,read,out⟩ := called
  have count := Option.some.inj (read.symm.trans parts.1)
  have agree := Fare.agrees (e:=r) (xs:=xs) (s:=s) ⟨clear,out,slot.fits⟩ rfl
    ⟨slot.align,slot.fits,by simp⟩ ptr cap count
    (fun _ _ => ⟨fun _ => by have := loan.buf (by omega); omega,after⟩)
  have exactSum : Fare.answer xs a.cap n = Fare.total xs n := by
    simp [Fare.answer,Nat.not_lt.mpr small,Nat.not_lt.mpr valid]
  rw [exactSum] at agree
  obtain ⟨_,validSlot,source,k,t,run,ret,status,result,frame⟩ := agree
  refine ⟨count,validSlot,source,k,t,run,ret,status,result,frame,?_⟩
  change delivered r t = _
  rw [delivered,result]
  rfl

#print axioms transfer
end Trail.Feed

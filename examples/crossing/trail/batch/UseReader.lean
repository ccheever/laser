-- @ref LLP 0049.017.011#moving-data-across-branches
import Facts
import Selected
namespace Trail.Fare
open ArmBlock Laser.Portable
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

theorem matchesReader :
    reader.source = Selected.Trail.reader.source ∧ reader.words = Selected.Trail.reader.words :=
  ⟨rfl,rfl⟩

variable {e : Env} {s : State} {p n : Nat} {xs : Nat → Nat}
theorem agrees {c} (ready : clean e s) (atImage : e.origin = reader.origin)
    (slot : Edit.Slot e []) (src : s.r 0 = p)
    (len : W (s.r 1) = c) (used : W (s.r 2) = n) (free : storage e p c n xs) :
    e.origin = reader.origin ∧ Edit.Slot e [] ∧
    run e.read (3*n+5) (initial s.r reader.source.params 0) reader.source.body =
        .value (answer xs c n) ∧
    ∃ k t, Edit.Runs reader.words e 0 s [] k t ∧ fetch reader.words k = some .ret ∧
      t.r 0 = 0 ∧ t.result = some (answer xs c n) ∧ reader.frame.kept s t := by
  subst p
  obtain ⟨k,t,ran,hit,ok,value,_⟩ := FareLoop.Trail.Fare.machine ready rfl len used free
  obtain ⟨j,moved,found⟩ := Selected.Trail.Fare.moved ran hit
  exact ⟨atImage,slot,FareLoop.Trail.Fare.portable s.r (fun small valid => (free small valid).2) len used,
    j,t,moved,found,ok,value,Edit.preserved roles.2.2.2.2 moved⟩

#print axioms matchesReader
#print axioms agrees
end Trail.Fare

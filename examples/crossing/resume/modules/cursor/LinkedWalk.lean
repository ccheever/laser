-- @ref LLP 0049.017.010.001#byte-inputs-and-register-schedules
import RunWalk
open ArmBlock ArmBlock.ByteAccess Laser.Edit Laser.Edit.K.Product
namespace PCs.Machine
set_option maxRecDepth 4096
set_option maxHeartbeats 1200000
variable {ws : Words} {a : Plan} {e : Env} {s : State} {c d t : View} {h : Heap}
  {es : List Event} {r : Row} {p n : Nat} {b : Bytes}

variable {v : Views}
-- The return area is caller-owned, outside the K event log. This is
-- the projection of the final two-word write in Wide.End.
theorem published (mem : models e h) (x i : Nat) :
    (Wide.publish e x).read (4*i) = some (if 4*i = e.output+4 then W (x/limit)
      else if 4*i = e.output then W x else (h i).toNat) := by
  unfold models at mem
  simp only [Wide.publish,ArmBlock.Edit.replay,ArmBlock.Edit.pairW,Laser.Portable.applyWrites,
    Laser.Portable.update,mem,limit]
  split <;> first | rfl | split <;> rfl

def Agreement (ws : Words) (v : Views) (e : Env) (s : State) (x : Nat)
    (heap : Heap) (events : List Event) :=
  ∃ w u, Run ws (permits (v 0) (v 2)) e 0 s w x u ∧ frame.kept s u ∧
    events = w.reverse.map event ∧ models (ArmBlock.Edit.replay e w) heap ∧
    ArmBlock.Edit.SlotFor 8 e w ∧
    ∀ i, (Wide.publish (ArmBlock.Edit.replay e w) x).read (4*i) =
      some (if 4*i = e.output+4 then W (x/limit)
        else if 4*i = e.output then W x else (heap i).toNat)

theorem agree (ok : matchesPlan Field.dense ws a) (proof : Result Field.dense ws (v 0) (v 1) (v 2) e 0 s [] r) :
    Agreement ws v e s (r.see (v 1)) r.heap r.events := by
  obtain ⟨w,u,run,log,m,slot⟩ := proof
  exact ⟨w,u,run,run.kept ok.2.2,by rw [List.append_nil] at log; exact log,m,slot,published m _⟩

-- No fixed table or canonical high halves for u32 parameters.
theorem arbitrary (ok : matchesPlan Field.dense ws a) (input : Input (v 0) (v 1) (v 2) e s)
    (safe : Ranges (v 0) (v 1) (v 2) e) (initial : models e h) :
    ∃ x heap events, Authored.closed0 (projected h) v h = some ⟨[x],heap,events⟩ ∧
      Agreement ws v e s x heap events := by
  have mem := startMemory safe initial
  by_cases sizeT : (v 2).len = 256
  · obtain ⟨r,path⟩ := totalWith (table (projected h) (v 2)) (projected h)
      (v 0) (v 1) 0 0 h [] (Nat.zero_le _) (Nat.zero_le _)
    exact ⟨_,_,_,supplied sizeT safe.code path,agree ok (execute ok input mem sizeT path)⟩
  · let bad : Row := ⟨0,0,1,0,h,[]⟩
    have actual : Result Field.dense ws (v 0) (v 1) (v 2) e 0 s [] bad :=
      beginWalk ok mem input (fun eq => False.elim (sizeT eq)) (fun _ => ⟨rfl,rfl,rfl⟩)
    exact ⟨_,_,_,rejected _ _ _ sizeT,agree ok actual⟩

-- Relate the generated provider, its imported caller, the generated
-- single-pass edit and the checked machine schedule through one scan.
theorem decoder (ok : matchesPlan Field.dense ws a) (input : Input (v 0) (v 1) (v 2) e s)
    (safe : Ranges (v 0) (v 1) (v 2) e) (initial : models e h)
    (sizeT : (v 2).len = 256) (layout : table (projected h) (v 2) = width) :
    ∃ row : Row, Quoted.closed0 (projected h) v h = some row.out ∧
      Quoted.closed1 (projected h) v h = some (watch (v 1) row.count row.heap) ∧
      Quoted.closed2 (projected h) v h = some (row.fused (v 1)) ∧
      Authored.closed0 (projected h) v h = some (row.fused (v 1)) ∧
      Agreement ws v e s (row.see (v 1)) row.heap row.events := by
  obtain ⟨row,path⟩ := total (projected h) (v 0) (v 1) 0 0 h [] (Nat.zero_le _) (Nat.zero_le _)
  have suppliedPath : ScanWith (table (projected h) (v 2)) (projected h) (v 0) (v 1) 0 0 h [] row :=
    by rw [layout]; exact path
  exact ⟨row,provider _ _ _ row safe.code path,observe safe.code path,fused safe.code path,
    supplied sizeT safe.code suppliedPath,
    agree ok (execute ok input (startMemory safe initial) sizeT suppliedPath)⟩

-- Name the closed statement once so each linked image can apply it
-- directly. Neither the input heap nor the table is fixed by the image.
def Certificate (ws : Words) :=
  ∀ (v : Views) (e : Env) (s : State) (h : Heap), Input (v 0) (v 1) (v 2) e s →
    Ranges (v 0) (v 1) (v 2) e → models e h →
    (∃ x heap events, Authored.closed0 (projected h) v h = some ⟨[x],heap,events⟩ ∧
      Agreement ws v e s x heap events) ∧
    ((v 2).len = 256 → table (projected h) (v 2) = width →
      ∃ row : Row, Quoted.closed0 (projected h) v h = some row.out ∧
        Quoted.closed1 (projected h) v h = some (watch (v 1) row.count row.heap) ∧
        Quoted.closed2 (projected h) v h = some (row.fused (v 1)) ∧
        Authored.closed0 (projected h) v h = some (row.fused (v 1)) ∧
        Agreement ws v e s (row.see (v 1)) row.heap row.events)

theorem certify (ok : matchesPlan Field.dense ws a) : Certificate ws :=
  fun _ _ _ _ input safe initial =>
    ⟨arbitrary ok input safe initial,decoder ok input safe initial⟩

#print axioms arbitrary
#print axioms decoder
end PCs.Machine

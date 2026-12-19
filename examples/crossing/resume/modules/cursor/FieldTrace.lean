-- @ref LLP 0050.001.008#moving-the-pc-field
import PlacedWalk
open ArmBlock ArmBlock.ByteAccess Laser.Edit Laser.Edit.K.Product
namespace PCs.Machine
set_option maxHeartbeats 1600000
variable {f : Field} {ws other : Words} {c d t : View} {e : Env}
  {s u : State} {h : Heap} {r : Row} {w : Laser.Portable.Writes}

-- Separate control-flow and register changes from the choice of storage.
-- The caller gets the very same scan at this placement, including failures.
def WritesField (f : Field) (ws : Words) (column : Nat := f.column) :=
  frame.check ws = true ∧
  ∀ {c d t e s h r}, Input c d t e s column → Ranges c d t e → Backed f c d t e →
    f.models d e h → t.len = 256 → table (projected h) t = width →
    Scan (projected h) c d 0 0 h [] r → Result f ws c d t e 0 s [] r

theorem writesField {a} (ok : matchesPlan f ws a) : WritesField f ws := by
  refine ⟨ok.2.2,?_⟩
  intro c d t e s h r input safe space initial size layout scan
  apply execute ok input (positioned safe space initial) size
  rw [layout]
  exact scan

theorem WritesField.change {column : Nat} (original : WritesField f ws column) (route : Replays ws other)
    (checked : frame.check other = true) : WritesField f other column := by
  refine ⟨checked,?_⟩
  intro c d t e s h r input safe space initial size layout scan
  obtain ⟨w,u,run,more⟩ := original.2 input safe space initial size layout scan
  obtain ⟨v,run'⟩ := route run more.2.2
  exact ⟨w,v,run',more⟩

theorem WritesField.move (original : WritesField f ws) (ok : Route.check ws other = true)
    (checked : frame.check other = true) : WritesField f other :=
  original.change (fun run _ => (Route.published ok run).imp fun _ h => h.1) checked

theorem WritesField.rename {column : Nat} (original : WritesField f ws column) (ok : Values.Certifies ws other)
    (checked : frame.check other = true) : WritesField f other column :=
  original.change (fun run slot => (Values.published ok run slot).imp fun _ h => h.1) checked

def writtenAt : Event → Nat
  | .wrote i _ => i
  | _ => 0

theorem ordered {p n es b}
    (scan : Scan b c d p n h es r)
    (past : es.reverse.map writtenAt = List.range' d.base n) :
    r.events.reverse.map writtenAt = List.range' d.base r.written := by
  induction scan with
  | done | failed => exact past
  | emit _ _ _ _ ih =>
    apply ih
    rw [List.reverse_cons,List.map_append,past,List.range'_1_concat]
    rfl

theorem addresses (scan : Scan (projected h) c d 0 0 h [] r)
    (run : Run ws (permits c t) e 0 s w (r.see d) u)
    (log : r.events = w.reverse.map (f.event d)) :
    w.map Prod.fst = (List.range r.written).map (f.addr d) := by
  have ord := ordered scan rfl
  simp only [log, List.map_reverse, List.reverse_reverse,List.range'_eq_map_range] at ord
  have bound := (PCs.frame scan (Nat.zero_le _)).2.1
  have same := congrArg (List.map (fun i => 4*f.place d i)) ord
  refine Eq.trans ?_ (same.trans ?_)
  · simp only [List.map_map]
    apply List.map_congr_left
    rintro ⟨p,x⟩ mem
    have ok := alignedRun run p x mem
    simp only [Function.comp_apply,Field.event,writtenAt,f.right]
    omega
  · rw [List.map_map]
    apply List.map_congr_left
    intro n mem
    have inside := Nat.lt_of_lt_of_le (List.mem_range.mp mem) bound
    simp only [Function.comp_apply,f.lane d n inside,Field.addr]

-- Include the return slot. This equation covers *every* physical word,
-- including the padding and any untouched suffix of the records.
def After (f : Field) (d : View) (e : Env) (w : Laser.Portable.Writes) (r : Row) :=
  ∀ i, (Wide.publish (ArmBlock.Edit.replay e w) (r.see d)).read (4*i) =
    some (if 4*i = e.output+4 then W (r.see d/limit)
      else if 4*i = e.output then W (r.see d) else (r.heap (f.index d i)).toNat)

theorem afterField (mem : f.models d (ArmBlock.Edit.replay e w) r.heap) :
    After f d e w r := by
  intro i
  have here := mem (f.index d i)
  rw [f.right] at here
  have slot : (ArmBlock.Edit.replay e w).output = e.output := rfl
  generalize ArmBlock.Edit.replay e w = m at here slot ⊢
  simp only [Wide.publish,ArmBlock.Edit.replay,ArmBlock.Edit.pairW,Laser.Portable.applyWrites,
    Laser.Portable.update,slot,here,limit]
  split <;> first | rfl | split <;> rfl

#print axioms writesField
#print axioms addresses
end PCs.Machine

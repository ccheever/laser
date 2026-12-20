-- @ref LLP 0049.017.014#replaying-effects
import Journal
import Mapped

namespace Stamp
open Route Journal

-- Public entry through the instruction after the first BL, before
-- the status test. The callback sees all saves and initializers.
def job (p : Mapped.Images) : Job :=
  ⟨p.caller.code 0 14,[p.caller.pc 14],15,p.caller.base⟩

def writes (r : Regs) : History :=
  let b := Wrapper.base r
  [.write ⟨b+8,0,true⟩,.write ⟨b+16+8,0,true⟩,.write ⟨b+16,0,true⟩,
   .write ⟨b+64+8,r 30,true⟩,.write ⟨b+64,r 29,true⟩,
   .write ⟨b+48+8,r 19,true⟩,.write ⟨b+48,r 20,true⟩,
   .write ⟨b+32+8,r 21,true⟩,.write ⟨b+32,r 22,true⟩]

def entry (p : Mapped.Images) (r : Regs) : State := {r := Chain.entry (Mapped.program p) r}

def called (p : Mapped.Images) (r : Regs) (t : State) (ws : List Write) : Answer History :=
  ⟨t,.exit (p.caller.pc 14),.call p.validator.base (entry p r) ws :: writes r⟩

def Checked (p : Mapped.Images) :=
  ∀ r m c, trace (job p) c {r := r} m =
    (do
      let (t,ws) ← c p.validator.base (entry p r) (Chain.stack r m)
      return (t,Event.call p.validator.base (entry p r) ws :: writes r)).bind fun reply =>
        some ⟨reply.1,.exit (p.caller.pc 14),reply.2⟩

def frame (r : Regs) : Region := ⟨(Wrapper.base r).toNat,80⟩

theorem inside {r} (room : Wrapper.Room r) (d : Word) (wide : Bool)
    (fits : d.toNat ≤ 72 ∧ d.toNat % 4 = 0) :
    (frame r).fits (Wrapper.base r+d) wide := by
  have sp : (Wrapper.base r).toNat = (r 31).toNat-80 :=
    BitVec.toNat_sub_of_le (by rw [BitVec.le_def];change 80 ≤ _;have := room.1;omega)
  have cap := (r 31).isLt
  unfold Wrapper.Room at room
  simp only [frame,Region.fits,BitVec.toNat_add,sp]
  split <;> omega

theorem before {r} (room : Wrapper.Room r) : Within (frame r) (writes r) := by
  simp only [Within,writes,List.mem_cons,List.not_mem_nil,or_false]
  intro e h
  rcases h with (rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl) <;>
    simp only [Event.within,BitVec.add_assoc] <;> apply inside room <;> decide

-- Instantiate with any implementation meeting the validator's observed
-- contract at this input. Its edits describe the boundary, not its trace.
def Installed (p : Mapped.Images) (r : Regs) (m : Memory) (out : Slot.Output) :=
  out.link = BitVec.ofNat 64 (p.caller.pc 14) ∧
  ∃ ws : List Write, ws.flatMap Write.cells =
      [Wrapper.base r+16,Wrapper.base r+16+4,Wrapper.base r+16+8,Wrapper.base r+16+8+4] ∧
    Within (frame r) (called p r {r := out.r} ws).data ∧
    ∀ c : Call, c p.validator.base (entry p r) (Chain.stack r m) = some ({r := out.r},ws) →
      Result (job p) c {r := r} m (called p r {r := out.r} ws) ∧
      run (job p) c {r := r} m = some ⟨{r := out.r},.exit (p.caller.pc 14),out.stack⟩

theorem install {p r m} {out : Slot.Output} (bound : Checked p)
    (link : out.link = BitVec.ofNat 64 (p.caller.pc 14))
    (ws : List Write) (cells : ws.flatMap Write.cells =
      [Wrapper.base r+16,Wrapper.base r+16+4,Wrapper.base r+16+8,Wrapper.base r+16+8+4])
    (room : Wrapper.Room r)
    (fits : ∀ w ∈ ws, (frame r).fits w.address w.wide)
    (mem : ws.foldl (fun a w => w.apply a) (Chain.stack r m) = out.stack) :
    Installed p r m out := by
  refine ⟨link,ws,cells,?_,?_⟩
  · intro e mem
    rcases List.mem_cons.mp mem with rfl|tail
    · exact fits
    · exact before room e tail
  intro c returns
  have run := bound r m c
  rw [returns] at run
  have ok : Result (job p) c {r := r} m (called p r {r := out.r} ws) := result run
  rw [←mem]
  exact ⟨ok,ok.2.1⟩

theorem success {p r m t q out} (bound : Checked p)
    (room : Wrapper.Room r) (h : Slot.Delivered (Mapped.program p).port (entry p r).r t q
      (Wrapper.base r) (Chain.stack r m) out) : Installed p r m out := by
  obtain ⟨_,link,_,_,_,_,_,_,_,a,b,mem⟩ := h
  let s := Wrapper.base r+16
  refine install bound link [⟨s,0,true⟩,⟨s+8,a,false⟩,⟨s+8+4,b,false⟩] rfl room ?_
    (by rw [mem,Slot.record];simp; rfl)
  intro x h
  simp only [List.mem_cons,List.not_mem_nil,or_false] at h
  rcases h with rfl|rfl|rfl <;> simp only [s,BitVec.add_assoc] <;> apply inside room <;> decide

theorem rejection {p r m t out f w} (bound : Checked p)
    (room : Wrapper.Room r) (h : Denial.Delivered (Mapped.program p).port f (entry p r).r t
      (Wrapper.base r) (Chain.stack r m) w out) : Installed p r m out := by
  obtain ⟨_,link,_,_,_,_,mem⟩ := h
  let s := Wrapper.base r+16
  refine install bound link [⟨s,w,true⟩,⟨s+8,0,true⟩] rfl room ?_ (by rw [mem];simp; rfl)
  intro x h
  simp only [List.mem_cons,List.not_mem_nil,or_false] at h
  rcases h with rfl|rfl <;> simp only [s,BitVec.add_assoc] <;> apply inside room <;> decide

-- The chosen summary is inhabited. This exhibits a callback at the
-- particular input, not a global implementation for other arguments.
theorem instanceAt {p r m out} (h : Installed p r m out) :
    ∃ c : Call, run (job p) c {r := r} m =
      some ⟨{r := out.r},.exit (p.caller.pc 14),out.stack⟩ := by
  obtain ⟨_,ws,_,_,apply⟩ := h
  let c : Call := fun _ _ _ => some ({r := out.r},ws)
  exact ⟨c,(apply c rfl).2⟩

end Stamp

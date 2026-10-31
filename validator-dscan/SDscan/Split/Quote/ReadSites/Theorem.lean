import SDscan.Split.Quote.ReadSites.Step

/-! [inferred] The root LF byte and both quote dispatch byte loads are in
source memory. Remaining reads are unchanged contextual program accesses.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — close the quote-specific source memory obligations explicitly.
-/
namespace SDscan.Split.Quote.ReadSites
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem scan_limits (run : Run 2) (stores : MemoryPremises.Stores run) (state : FragmentV1Machine.State)
    (reached : SourceReachable run state) : LimitState run state := by
  have base := MemoryPremises.base_stores run stores
  have frame := RootEnd.base_stores run base
  have quote := FramePointer.source_quote_stores run frame
  have links := protected_link_stores run (quote_store_protected run quote)
  have trimmed := Trim.trim_result run (MemoryPremises.source_flow run stores) (MemoryPremises.length_stores run stores) (MemoryPremises.trim_stores run stores)
  have root := RootEnd.root_limit run links (RootEnd.root_stores run base) trimmed
  exact SDscan.Split.Quote.source_limit_state run (MemoryPremises.source_flow run stores) (quote_store_end run quote) root state reached

theorem source_byte_common (run : Run 2) (state : FragmentV1Machine.State) (q : Fin 31) (rt : Reg)
    (pointer : state.machine.x 1 = run.a.source) (bound : (state.machine.x q).toNat ≤ run.a.n) :
    ∀ event ∈ Lower.accesses (.memory true .b rt 1 (.reg (Recipe.reg q) .uxtx 0)) state.machine,
      event.load = true → ∀ byte, byte < event.bytes → commonByte run.a (event.addr+BitVec.ofNat 64 byte) := by
  intro event member _loaded byte small
  have eq : event = ⟨true,state.machine.x 1+state.machine.x q,1⟩ := by
    simpa [Lower.accesses,Arm64.address,Arm64.State.readX,Arm64.extend,Arm64.Size.bytes,Recipe.read_reg] using member
  subst event
  have zero : byte = 0 := by change byte < 1 at small; omega
  subst byte
  simp only [show BitVec.ofNat 64 0 = 0#64 from rfl,BitVec.add_zero]
  rw [pointer]
  have encoded : BitVec.ofNat 64 (state.machine.x q).toNat = state.machine.x q := by rw [BitVec.ofNat_toNat,BitVec.setWidth_eq]
  rw [←encoded]
  exact source_common run (state.machine.x q).toNat (by omega)

theorem root_read (run : Run 2) (stores : MemoryPremises.Stores run) (state : FragmentV1Machine.State)
    (reached : SourceReachable run state) (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*79)) :
    ∀ event ∈ Lower.accesses (Dead.code 79) state.machine, event.load = true →
      ∀ byte, byte < event.bytes → commonByte run.a (event.addr+BitVec.ofNat 64 byte) := by
  have pointer := (source_facts run stores state reached 79 (by decide) pc).1 (Or.inl rfl)
  have cursor := (RootGuard.source_facts run (MemoryPremises.source_flow run stores) (MemoryPremises.length_stores run stores) state reached 79 (by decide) pc).2.2.2.1 (by constructor <;> decide)
  have actual : Dead.code 79 = .memory true .b 0 1 (.reg 13 .uxtx 0) := by decide +kernel
  rw [actual]
  simpa only [show Recipe.reg (13 : Fin 31) = (13 : Reg) from rfl] using source_byte_common run state 13 0 pointer cursor

theorem quote_read (run : Run 2) (stores : MemoryPremises.Stores run) (state : FragmentV1Machine.State)
    (reached : SourceReachable run state) (i : Nat) (which : i = 3672 ∨ i = 3691)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i)) :
    ∀ event ∈ Lower.accesses (Dead.code i) state.machine, event.load = true →
      ∀ byte, byte < event.bytes → commonByte run.a (event.addr+BitVec.ofNat 64 byte) := by
  have ib : i < 4359 := by rcases which with rfl | rfl <;> decide
  have facts := source_facts run stores state reached i ib pc
  have pointer := facts.1 (Or.inr which)
  have strict : (state.machine.x 11).toNat < (state.machine.x 9).toNat := by
    rcases which with rfl | rfl
    · exact facts.2.2.1 (by constructor <;> decide)
    · exact facts.2.2.2.2.1 (Or.inr (Or.inr rfl))
  have region : limitRegion i = true := by rcases which with rfl | rfl <;> decide +kernel
  have limit := (scan_limits run stores state reached).known i region pc
  have bound : (state.machine.x 11).toNat ≤ run.a.n := by omega
  have actual : Dead.code i = .memory true .b 4 1 (.reg 11 .uxtx 0) := by rcases which with rfl | rfl <;> decide +kernel
  rw [actual]
  simpa only [show Recipe.reg (11 : Fin 31) = (11 : Reg) from rfl] using source_byte_common run state 11 4 pointer bound

def RemainingReads (run : Run 2) : Prop := ∀ state i,
  SourceReachable run state → i < 4359 → state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i) →
  frameRead (Dead.code i) = false → FramePointer.callback i = false → i ∉ [79,3672,3691] →
  ∀ event ∈ Lower.accesses (Dead.code i) state.machine, event.load = true →
    ∀ byte, byte < event.bytes → commonByte run.a (event.addr+BitVec.ofNat 64 byte)

theorem reads_of_remaining (run : Run 2) (stores : MemoryPremises.Stores run) (reads : RemainingReads run) : MemoryPremises.Reads run := by
  intro state i reached bound pc direct callback
  by_cases root : i = 79
  · subst i
    exact root_read run stores state reached pc
  · by_cases quoted : i = 3672 ∨ i = 3691
    · exact quote_read run stores state reached i quoted pc
    · exact reads state i reached bound pc direct callback (by simpa [List.mem_cons,List.mem_singleton,not_or] using And.intro root (by simpa only [not_or] using quoted))

theorem quoteRow_of_remaining (reads : ∀ run : Run 2, RemainingReads run)
    (stores : ∀ run : Run 2, MemoryPremises.Stores run) : QuoteRow :=
  MemoryPremises.quoteRow_of_memory (fun run => reads_of_remaining run (stores run) (reads run)) stores

#print axioms root_read
#print axioms quote_read
#print axioms quoteRow_of_remaining
end SDscan.Split.Quote.ReadSites

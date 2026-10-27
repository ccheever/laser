import S6.Helpers.Scalar
import S6.Helpers.Punct
import S6.Helpers.Traps

-- @ref LLP 0002.003.001#8-the-s6-pilot — all admitted leaf failures at the same frozen entry predicates.
namespace S6.Pilot

theorem letter_trap : Joint.Trap LaserFragment.fn_939 letter Joint.Entry.letter :=
  Joint.trap_of_normal letter_normal

theorem digit_trap : Joint.Trap LaserFragment.fn_940 digit Joint.Entry.digit :=
  Joint.trap_of_normal digit_normal

theorem hex_trap : Joint.Trap LaserFragment.fn_941 hexFn Joint.Entry.hex :=
  Joint.trap_of_normal hex_normal

theorem space_trap : Joint.Trap LaserFragment.fn_942 spaceFn Joint.Entry.space :=
  Joint.trap_of_normal space_normal

theorem word_trap : Joint.Trap LaserFragment.fn_943 word Joint.Entry.word :=
  Joint.trap_of_normal word_normal

theorem at_trap : Joint.Trap LaserFragment.fn_944 atFn Joint.Entry.at :=
  Joint.trap_of_normal at_normal

theorem punct_trap : Joint.Trap LaserFragment.fn_951 punct Joint.Entry.punct :=
  Joint.trap_of_normal punct_normal

theorem threshold_digit_trap : Joint.Trap LaserFragment.fn_937 thresholdDigit Joint.Entry.threshold_digit :=
  Joint.trap_of_normal threshold_digit_normal

#print axioms letter_trap
#print axioms digit_trap
#print axioms hex_trap
#print axioms space_trap
#print axioms word_trap
#print axioms at_trap
#print axioms punct_trap
#print axioms threshold_digit_trap
end S6.Pilot

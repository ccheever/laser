import STune.DecodeFacts

-- @ref LLP 0002.003#34-producers — bounded kernel re-derivation of literal facts.
namespace STune.DecodeAssembly
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
open SPromote.DecodeSound
theorem tail070 : decodePrefix (tail bundle.words 70) (tail bundle.code 70) := by
  change decodePrefix _ []
  trivial
theorem tail069 : decodePrefix (tail bundle.words 69) (tail bundle.code 69) := by
  rw [tail_cons bundle.words 69 (by decide +kernel),tail_cons bundle.code 69 (by decide +kernel)]
  change decodePrefix _ ((bundle.code[69]'(by decide +kernel)).toList ++ [])
  simpa only [List.append_nil] using
    decodePrefix_append (bundle.words[69]'(by decide +kernel)).toList
      (tail bundle.words 70) (bundle.code[69]'(by decide +kernel)).toList DecodeFacts.block069
theorem tail068 : decodePrefix (tail bundle.words 68) (tail bundle.code 68) :=
  join bundle.words bundle.code 68 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block068 tail069
theorem tail067 : decodePrefix (tail bundle.words 67) (tail bundle.code 67) :=
  join bundle.words bundle.code 67 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block067 tail068
theorem tail066 : decodePrefix (tail bundle.words 66) (tail bundle.code 66) :=
  join bundle.words bundle.code 66 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block066 tail067
theorem tail065 : decodePrefix (tail bundle.words 65) (tail bundle.code 65) :=
  join bundle.words bundle.code 65 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block065 tail066
theorem tail064 : decodePrefix (tail bundle.words 64) (tail bundle.code 64) :=
  join bundle.words bundle.code 64 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block064 tail065
theorem tail063 : decodePrefix (tail bundle.words 63) (tail bundle.code 63) :=
  join bundle.words bundle.code 63 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block063 tail064
theorem tail062 : decodePrefix (tail bundle.words 62) (tail bundle.code 62) :=
  join bundle.words bundle.code 62 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block062 tail063
theorem tail061 : decodePrefix (tail bundle.words 61) (tail bundle.code 61) :=
  join bundle.words bundle.code 61 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block061 tail062
theorem tail060 : decodePrefix (tail bundle.words 60) (tail bundle.code 60) :=
  join bundle.words bundle.code 60 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block060 tail061
theorem tail059 : decodePrefix (tail bundle.words 59) (tail bundle.code 59) :=
  join bundle.words bundle.code 59 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block059 tail060
theorem tail058 : decodePrefix (tail bundle.words 58) (tail bundle.code 58) :=
  join bundle.words bundle.code 58 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block058 tail059
theorem tail057 : decodePrefix (tail bundle.words 57) (tail bundle.code 57) :=
  join bundle.words bundle.code 57 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block057 tail058
theorem tail056 : decodePrefix (tail bundle.words 56) (tail bundle.code 56) :=
  join bundle.words bundle.code 56 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block056 tail057
theorem tail055 : decodePrefix (tail bundle.words 55) (tail bundle.code 55) :=
  join bundle.words bundle.code 55 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block055 tail056
theorem tail054 : decodePrefix (tail bundle.words 54) (tail bundle.code 54) :=
  join bundle.words bundle.code 54 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block054 tail055
theorem tail053 : decodePrefix (tail bundle.words 53) (tail bundle.code 53) :=
  join bundle.words bundle.code 53 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block053 tail054
theorem tail052 : decodePrefix (tail bundle.words 52) (tail bundle.code 52) :=
  join bundle.words bundle.code 52 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block052 tail053
theorem tail051 : decodePrefix (tail bundle.words 51) (tail bundle.code 51) :=
  join bundle.words bundle.code 51 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block051 tail052
theorem tail050 : decodePrefix (tail bundle.words 50) (tail bundle.code 50) :=
  join bundle.words bundle.code 50 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block050 tail051
theorem tail049 : decodePrefix (tail bundle.words 49) (tail bundle.code 49) :=
  join bundle.words bundle.code 49 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block049 tail050
theorem tail048 : decodePrefix (tail bundle.words 48) (tail bundle.code 48) :=
  join bundle.words bundle.code 48 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block048 tail049
theorem tail047 : decodePrefix (tail bundle.words 47) (tail bundle.code 47) :=
  join bundle.words bundle.code 47 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block047 tail048
theorem tail046 : decodePrefix (tail bundle.words 46) (tail bundle.code 46) :=
  join bundle.words bundle.code 46 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block046 tail047
theorem tail045 : decodePrefix (tail bundle.words 45) (tail bundle.code 45) :=
  join bundle.words bundle.code 45 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block045 tail046
theorem tail044 : decodePrefix (tail bundle.words 44) (tail bundle.code 44) :=
  join bundle.words bundle.code 44 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block044 tail045
theorem tail043 : decodePrefix (tail bundle.words 43) (tail bundle.code 43) :=
  join bundle.words bundle.code 43 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block043 tail044
theorem tail042 : decodePrefix (tail bundle.words 42) (tail bundle.code 42) :=
  join bundle.words bundle.code 42 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block042 tail043
theorem tail041 : decodePrefix (tail bundle.words 41) (tail bundle.code 41) :=
  join bundle.words bundle.code 41 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block041 tail042
theorem tail040 : decodePrefix (tail bundle.words 40) (tail bundle.code 40) :=
  join bundle.words bundle.code 40 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block040 tail041
theorem tail039 : decodePrefix (tail bundle.words 39) (tail bundle.code 39) :=
  join bundle.words bundle.code 39 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block039 tail040
theorem tail038 : decodePrefix (tail bundle.words 38) (tail bundle.code 38) :=
  join bundle.words bundle.code 38 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block038 tail039
theorem tail037 : decodePrefix (tail bundle.words 37) (tail bundle.code 37) :=
  join bundle.words bundle.code 37 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block037 tail038
theorem tail036 : decodePrefix (tail bundle.words 36) (tail bundle.code 36) :=
  join bundle.words bundle.code 36 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block036 tail037
theorem tail035 : decodePrefix (tail bundle.words 35) (tail bundle.code 35) :=
  join bundle.words bundle.code 35 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block035 tail036
theorem tail034 : decodePrefix (tail bundle.words 34) (tail bundle.code 34) :=
  join bundle.words bundle.code 34 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block034 tail035
theorem tail033 : decodePrefix (tail bundle.words 33) (tail bundle.code 33) :=
  join bundle.words bundle.code 33 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block033 tail034
theorem tail032 : decodePrefix (tail bundle.words 32) (tail bundle.code 32) :=
  join bundle.words bundle.code 32 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block032 tail033
theorem tail031 : decodePrefix (tail bundle.words 31) (tail bundle.code 31) :=
  join bundle.words bundle.code 31 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block031 tail032
theorem tail030 : decodePrefix (tail bundle.words 30) (tail bundle.code 30) :=
  join bundle.words bundle.code 30 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block030 tail031
theorem tail029 : decodePrefix (tail bundle.words 29) (tail bundle.code 29) :=
  join bundle.words bundle.code 29 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block029 tail030
theorem tail028 : decodePrefix (tail bundle.words 28) (tail bundle.code 28) :=
  join bundle.words bundle.code 28 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block028 tail029
theorem tail027 : decodePrefix (tail bundle.words 27) (tail bundle.code 27) :=
  join bundle.words bundle.code 27 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block027 tail028
theorem tail026 : decodePrefix (tail bundle.words 26) (tail bundle.code 26) :=
  join bundle.words bundle.code 26 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block026 tail027
theorem tail025 : decodePrefix (tail bundle.words 25) (tail bundle.code 25) :=
  join bundle.words bundle.code 25 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block025 tail026
theorem tail024 : decodePrefix (tail bundle.words 24) (tail bundle.code 24) :=
  join bundle.words bundle.code 24 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block024 tail025
theorem tail023 : decodePrefix (tail bundle.words 23) (tail bundle.code 23) :=
  join bundle.words bundle.code 23 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block023 tail024
theorem tail022 : decodePrefix (tail bundle.words 22) (tail bundle.code 22) :=
  join bundle.words bundle.code 22 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block022 tail023
theorem tail021 : decodePrefix (tail bundle.words 21) (tail bundle.code 21) :=
  join bundle.words bundle.code 21 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block021 tail022
theorem tail020 : decodePrefix (tail bundle.words 20) (tail bundle.code 20) :=
  join bundle.words bundle.code 20 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block020 tail021
theorem tail019 : decodePrefix (tail bundle.words 19) (tail bundle.code 19) :=
  join bundle.words bundle.code 19 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block019 tail020
theorem tail018 : decodePrefix (tail bundle.words 18) (tail bundle.code 18) :=
  join bundle.words bundle.code 18 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block018 tail019
theorem tail017 : decodePrefix (tail bundle.words 17) (tail bundle.code 17) :=
  join bundle.words bundle.code 17 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block017 tail018
theorem tail016 : decodePrefix (tail bundle.words 16) (tail bundle.code 16) :=
  join bundle.words bundle.code 16 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block016 tail017
theorem tail015 : decodePrefix (tail bundle.words 15) (tail bundle.code 15) :=
  join bundle.words bundle.code 15 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block015 tail016
theorem tail014 : decodePrefix (tail bundle.words 14) (tail bundle.code 14) :=
  join bundle.words bundle.code 14 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block014 tail015
theorem tail013 : decodePrefix (tail bundle.words 13) (tail bundle.code 13) :=
  join bundle.words bundle.code 13 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block013 tail014
theorem tail012 : decodePrefix (tail bundle.words 12) (tail bundle.code 12) :=
  join bundle.words bundle.code 12 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block012 tail013
theorem tail011 : decodePrefix (tail bundle.words 11) (tail bundle.code 11) :=
  join bundle.words bundle.code 11 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block011 tail012
theorem tail010 : decodePrefix (tail bundle.words 10) (tail bundle.code 10) :=
  join bundle.words bundle.code 10 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block010 tail011
theorem tail009 : decodePrefix (tail bundle.words 9) (tail bundle.code 9) :=
  join bundle.words bundle.code 9 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block009 tail010
theorem tail008 : decodePrefix (tail bundle.words 8) (tail bundle.code 8) :=
  join bundle.words bundle.code 8 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block008 tail009
theorem tail007 : decodePrefix (tail bundle.words 7) (tail bundle.code 7) :=
  join bundle.words bundle.code 7 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block007 tail008
theorem tail006 : decodePrefix (tail bundle.words 6) (tail bundle.code 6) :=
  join bundle.words bundle.code 6 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block006 tail007
theorem tail005 : decodePrefix (tail bundle.words 5) (tail bundle.code 5) :=
  join bundle.words bundle.code 5 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block005 tail006
theorem tail004 : decodePrefix (tail bundle.words 4) (tail bundle.code 4) :=
  join bundle.words bundle.code 4 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block004 tail005
theorem tail003 : decodePrefix (tail bundle.words 3) (tail bundle.code 3) :=
  join bundle.words bundle.code 3 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block003 tail004
theorem tail002 : decodePrefix (tail bundle.words 2) (tail bundle.code 2) :=
  join bundle.words bundle.code 2 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block002 tail003
theorem tail001 : decodePrefix (tail bundle.words 1) (tail bundle.code 1) :=
  join bundle.words bundle.code 1 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block001 tail002
theorem tail000 : decodePrefix (tail bundle.words 0) (tail bundle.code 0) :=
  join bundle.words bundle.code 0 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block000 tail001
theorem image_decodePrefix : decodePrefix tunedImage.words tunedImage.intentions := tail000
end STune.DecodeAssembly

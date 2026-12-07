# typed: true
# The Strymon Mobius, which takes CCs (Mobius manual p.24-25) rather than a Meris-style sysex: the app keeps what it
# last sent for each CC as one byte per CC, CC n at byte n, in unspaced hex ("" holds every CC at 0).
# TYPE (CC 19) picks the machine, in the manual's order; the choices
# that are lists of names (a MODE, a waveshape) have them here, the knobs only a highest value. The Rust is mobius.rs;
# the Ruby bodies are the reference its examples check.
module Mobius
  extend T::Sig
  extend GpuiDsl::BindingDsl

  rust_file "mobius.rs", as: :mobius_rt

  # The lists, by CC (Ruby only), matching the Mobius manual (p.24-25): Phaser's waveshape (CC 46) is 0-3 (four shapes),
  # Formant's LFO (CC 67) is 0-6 (seven shapes, one Envelope), and Vintage Trem's Pan (CC 32) is 0-1 (Off/On).
  def self.lists
    spread = ["Off", "1/4", "Half", "3/4", "Full"]
    off_on = ["Off", "On"]
    [
      [[19], ["Chorus", "Flanger", "Rotary", "Vibe", "Phaser", "Filter", "Formant", "Vintage Trem", "Pattern Trem",
              "AutoSwell", "Destroyer", "Quadrature"]],
      [[28], ["dBucket", "Multi", "Vibrato", "Detune", "Digital"]],
      [[24], ["Silver", "Grey", "Black +", "Black -", "Zero +", "Zero -"]],
      [[39, 114, 32], off_on],
      [[43], ["Vibrato", "Chorus"]],
      [[44], ["2 Stage", "4 Stage", "6 Stage", "8 Stage", "12 Stage", "16 Stage", "Barber Pole"]],
      [[46], ["Sine", "Square", "Ramp", "Tri"]],
      [[47, 69, 115], spread],
      [[48], ["Low Pass", "Wah", "High Pass"]],
      [[49], ["Sine", "Triangle", "Square", "Ramp", "Saw", "Random", "Envelope +", "Envelope -"]],
      [[65, 66], ["AA", "EE", "EYE", "OH", "OOH", "Random"]],
      [[67, 56], ["Sine", "Triangle", "Square", "Ramp", "Saw", "Random", "Envelope"]],
      [[31], ["Tube", "Harmonic", "Photoresistor"]],
      [[113], ["Sine", "Triangle", "Square", "Rectangle", "Pulse", "Ramp", "Saw"]],
      [[58], ["Exponential", "Quadratic", "Ramp", "Logarithmic"]],
      [[62], ["Off", "Portable Vintage Amp", "Victrola Phonograph", "70s Clock Radio", "Bullhorn Megaphone",
              "Cheerleader's Megaphone", "Antique Telephone", "Cell Phone", "Apartment Intercom"]],
      [[53], ["AM", "FM", "Freq Shift +", "Freq Shift -"]],
    ]
  end

  # The stepped knobs' tops (manual p.24-25); any other knob runs 0-127 (Ruby only).
  def self.tops
    {
      29 => 17, 30 => 20, 25 => 17, 26 => 17, 34 => 17, 35 => 17, 36 => 17, 37 => 17, 40 => 17, 41 => 20, 42 => 17,
      45 => 17, 68 => 17, 50 => 18, 51 => 18, 52 => 20, 105 => 17, 106 => 18, 107 => 18, 108 => 18, 109 => 18,
      110 => 18, 111 => 18, 112 => 18, 57 => 22, 59 => 20, 61 => 20, 63 => 18, 64 => 20, 54 => 17, 55 => 20
    }
  end

  # What CC cc was last set to; 0 when it never was.
  rust "mobius_rt::value(state, cc)"
  sig { params(state: String, cc: I64).returns(I64) }
  def self.value(state, cc) = cc.between?(0, 127) ? (bytes(state)[cc] || 0) : 0
  example :value, "", 19, expect: 0
  example :value, "000102", 2, expect: 2
  example :value, "000102", 200, expect: 0

  # The state with CC cc set to v, held to 0..top(cc); all 128 CCs, unspaced and lower case.
  rust "mobius_rt::set(state, cc, v)"
  sig { params(state: String, cc: I64, v: I64).returns(String) }
  def self.set(state, cc, v)
    b = bytes(state)
    b += [0] * (128 - b.size) if b.size < 128
    b[cc] = v.clamp(0, top(cc)) if cc.between?(0, 127)
    b.map { |x| format("%02x", x) }.join
  end
  example :set, "", 2, 5, expect: "0000050000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000"
  example :set, "", 29, 90, expect: "0000000000000000000000000000000000000000000000000000000000110000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000"

  # The highest value CC cc takes: a list's last place, a stepped knob's top (the manual's ranges), otherwise 127.
  rust "mobius_rt::top(cc)"
  sig { params(cc: I64).returns(I64) }
  def self.top(cc) = options(cc).empty? ? (tops[cc] || 127) : options(cc).size - 1
  example :top, 29, expect: 17
  example :top, 19, expect: 11
  example :top, 18, expect: 127

  # The names of CC cc's values, in value order; [] for a knob.
  rust "mobius_rt::options(cc)"
  sig { params(cc: I64).returns(T::Array[String]) }
  def self.options(cc) = lists.find { |ccs, _| ccs.include?(cc) }&.last || []

  # The name of the value CC cc is set to; "" for a knob.
  rust "mobius_rt::choice(state, cc)"
  sig { params(state: String, cc: I64).returns(String) }
  def self.choice(state, cc) = options(cc)[value(state, cc)] || ""
  example :choice, "", 19, expect: "Chorus"

  # A name's place in CC cc's list (a dropdown's pick); 0 when it is not there.
  rust "mobius_rt::index(cc, name)"
  sig { params(cc: I64, name: String).returns(I64) }
  def self.index(cc, name) = options(cc).index(name) || 0
  example :index, 19, "Destroyer", expect: 10
  example :index, 19, "Nothing", expect: 0

  # The bytes of a hex string (Ruby only).
  def self.bytes(hex) = hex.gsub(/\s/, "").scan(/../).map { |x| x.to_i(16) }
end

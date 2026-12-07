# typed: true
# MIDI out via native r2r-midir (`crate::midi_rig::runtime`).
# Its functions are effects: an action queues them, the store sends them when the action returns, and a law asks what
# was sent (`sent?(Midi.send_cc("Macrocosm", 1, 14, 72))`). A port is named by a string; the first use opens it.
module Midi
  extend T::Sig
  extend GpuiDsl::BindingDsl

  # The output ports there are now, by name: a select's options (`options: Midi.outputs`), read each time it opens.
  rust "crate::midi_rig::runtime::outputs()", effect: true
  sig { returns(T::Array[String]) }
  def self.outputs = nil

  # Opens the output port named `port` (or the first whose name contains it); its action gets true when it is open.
  rust "crate::midi_rig::runtime::connect(port)", effect: true
  sig { params(port: String).returns(T::Boolean) }
  def self.connect(port) = nil

  # Drops every open output connection, so the next connect or send opens its port afresh.
  rust "crate::midi_rig::runtime::reset()", effect: true
  sig { void }
  def self.reset = nil

  # A control change on a channel, 1 to 16: status B0 + channel - 1, the CC number, its value (0 to 127). Another
  # channel (0: the pedal is off) sends nothing.
  rust "crate::midi_rig::runtime::send_cc_quiet(port, channel, cc, value)", effect: true
  sig { params(port: String, channel: I64, cc: I64, value: I64).void }
  def self.send_cc(port, channel, cc, value) = nil

  # A message written as hex bytes ("F0 00 20 6B ... F7"), such as a sysex.
  rust "crate::midi_rig::runtime::send_hex_quiet(port, hex)", effect: true
  sig { params(port: String, hex: String).void }
  def self.send_sysex(port, hex) = nil

  # A program change on a channel, 1 to 16: status C0 + channel - 1, the program (0 to 127). Another channel sends
  # nothing.
  rust "crate::midi_rig::runtime::send_pc_quiet(port, channel, program)", effect: true
  sig { params(port: String, channel: I64, program: I64).void }
  def self.send_pc(port, channel, program) = nil
end


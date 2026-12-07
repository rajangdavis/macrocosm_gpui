# typed: true
# Your macros: each has a name and, for some pedals, the message (a 39-byte Meris sysex, in
# hex) it sets that pedal to. Pressing one recalls every pedal in it at once. They are one stored string, a line
# "name|slot=message;slot=message" each, in the order made. Slots 0-4 are the Meris pedals (a sysex in hex); 5 is the
# Mobius (its preset, 0-199, in decimal: present = on); 10 + slot and 20 + slot, when present ("1"), leave that pedal
# out of the macros page's expression and tempo. While its expression is in, 30 + slot is the CC that expression
# sends it (absent: the pedal's expression CC) and 40 + slot and 50 + slot the values at heel and toe (absent: 0 and
# 127). Per-macro Morningstar MC8 Pro / ML10X config lives in keys 60-67: 60 = MC8 bank (1-128, default 1), 61 = MC8
# preset (0-23 = A-X, default 0), 62 = MC8 expression slot (0 = off, 1-4, default 0), 63 = "1" to embed ML10X live
# routing SysEx in the MC8 preset, 64 = ML10X mode ("simple" or "advanced", default "simple"), 65 = ML10X edges
# (comma-separated, sanitized), 66 = ML10X preset name (max 12 chars, blank = macro name), 67 = ML10X preset PC (0-127,
# absent = off; sent on @ml10x_channel during recall and before any embedded ML10X routing on MC8 Pro), 68 = active
# custom non-MIDI loop names (comma-separated, referencing @custom_loops). The Rust is macros.rs; the
# Ruby bodies are the reference.

module Macros
  extend T::Sig
  extend GpuiDsl::BindingDsl

  rust_file "macros.rs", as: :macros_rt

  # How many macros there are.
  rust "macros_rt::count(macros)"
  sig { params(macros: String).returns(I64) }
  def self.count(macros) = rows(macros).size
  example :count, "", expect: 0
  example :count, "A|1=f0f7\nB|\n", expect: 2

  # The i-th macro's name; "" past the end.
  rust "macros_rt::name_at(macros, i)"
  sig { params(macros: String, i: I64).returns(String) }
  def self.name_at(macros, i) = (i.negative? ? nil : rows(macros)[i]&.first) || ""
  example :name_at, "A|1=f0f7\nB|\n", 1, expect: "B"
  example :name_at, "A|\n", 3, expect: ""

  # "New macro", then "New macro 2", ...: the first name not taken.
  rust "macros_rt::new_name(macros)"
  sig { params(macros: String).returns(String) }
  def self.new_name(macros) = free(macros, "New macro")
  example :new_name, "", expect: "New macro"
  example :new_name, "New macro|\n", expect: "New macro 2"

  # A copy's name: "<name> copy", then "<name> copy 2", ... A copy of a copy counts on from the same name ("A copy"
  # gives "A copy 2", not "A copy copy"), as Pedals.clone_name does.
  rust "macros_rt::clone_name(macros, name)"
  sig { params(macros: String, name: String).returns(String) }
  def self.clone_name(macros, name) = free(macros, "#{name.sub(/ copy( \d+)?\z/, "")} copy")
  example :clone_name, "A|\nA copy|\n", "A", expect: "A copy 2"
  example :clone_name, "A|\nA copy|\nA copy 2|\n", "A copy", expect: "A copy 3"
  example :clone_name, "A copy 2|\n", "A copy 2", expect: "A copy"

  # The macros with an empty one named `name` at the end ("|" and line breaks become spaces, the ends trimmed).
  # Unchanged when that name is empty or taken.
  rust "macros_rt::add(macros, name)"
  sig { params(macros: String, name: String).returns(String) }
  def self.add(macros, name)
    clean = name.tr("|\n", "  ").strip
    clean.empty? || rows(macros).any? { |n, _| n == clean } ? macros : joined(rows(macros) + [[clean, {}]])
  end
  example :add, "", " a|b ", expect: "a b|\n"
  example :add, "A|\n", "A", expect: "A|\n"

  # The macros with macro `name` setting pedal `slot` to `message`.
  rust "macros_rt::put(macros, name, slot, message)"
  sig { params(macros: String, name: String, slot: I64, message: String).returns(String) }
  def self.put(macros, name, slot, message) = joined(rows(macros).map { |n, m| n == name ? [n, m.merge(slot => message)] : [n, m] })
  example :put, "A|\n", "A", 3, "f0f7", expect: "A|3=f0f7\n"
  example :put, "A|3=f0f7\n", "A", 1, "f0aaf7", expect: "A|1=f0aaf7;3=f0f7\n"

  # The message macro `name` sets pedal `slot` to; "" when the macro leaves that pedal alone.
  rust "macros_rt::message(macros, name, slot)"
  sig { params(macros: String, name: String, slot: I64).returns(String) }
  def self.message(macros, name, slot) = rows(macros).find { |n, _| n == name }&.last&.[](slot) || ""
  example :message, "A|1=f0aaf7;3=f0f7\n", "A", 3, expect: "f0f7"
  example :message, "A|1=f0aaf7\n", "A", 0, expect: ""

  # The number macro `name` keeps for `slot` (the Mobius' preset); -1 when it keeps none.
  rust "macros_rt::number(macros, name, slot)"
  sig { params(macros: String, name: String, slot: I64).returns(I64) }
  def self.number(macros, name, slot) = message(macros, name, slot).then { |m| m.match?(/\A\d+\z/) ? m.to_i : -1 }
  example :number, "A|5=12\n", "A", 5, expect: 12
  example :number, "A|\n", "A", 5, expect: -1

  # The macros with macro `name` leaving pedal `slot` alone.
  rust "macros_rt::without(macros, name, slot)"
  sig { params(macros: String, name: String, slot: I64).returns(String) }
  def self.without(macros, name, slot) = joined(rows(macros).map { |n, m| n == name ? [n, m.except(slot)] : [n, m] })
  example :without, "A|1=f0f7;3=f0f7\n", "A", 1, expect: "A|3=f0f7\n"

  # The macros with macro `name` leaving pedal `slot` alone, and dropping its expression and tempo settings.
  rust "macros_rt::without_pedal(macros, name, slot)"
  sig { params(macros: String, name: String, slot: I64).returns(String) }
  def self.without_pedal(macros, name, slot)
    [0, 10, 20, 30, 40, 50].reduce(macros) { |m, k| without(m, name, slot + k) }
  end
  example :without_pedal, "A|1=f0f7;3=f0f7;11=1;31=18;51=40\n", "A", 1, expect: "A|3=f0f7\n"

  # The number macro `name` keeps at `key`, or `default` when it keeps none (an expression's CC, heel or toe).
  rust "macros_rt::setting(macros, name, key, default)"
  sig { params(macros: String, name: String, key: I64, default: I64).returns(I64) }
  def self.setting(macros, name, key, default) = number(macros, name, key).negative? ? default : number(macros, name, key)
  example :setting, "A|31=18\n", "A", 31, 4, expect: 18
  example :setting, "A|31=18\n", "A", 41, 0, expect: 0

  # What the macros page's expression `v` (0 heel to 127 toe) sends pedal `slot`: its heel to toe values, in step (toe
  # under heel sweeps the other way).
  rust "macros_rt::scaled(macros, name, slot, v)"
  sig { params(macros: String, name: String, slot: I64, v: I64).returns(I64) }
  def self.scaled(macros, name, slot, v)
    heel = setting(macros, name, slot + 40, 0)
    heel + ((setting(macros, name, slot + 50, 127) - heel) * v).div(127)
  end
  example :scaled, "A|\n", "A", 1, 90, expect: 90
  example :scaled, "A|41=20;51=40\n", "A", 1, 127, expect: 40
  example :scaled, "A|41=20;51=40\n", "A", 1, 0, expect: 20
  example :scaled, "A|41=100;51=0\n", "A", 1, 127, expect: 0

  # 0 to 127, as a CC's or a value's dropdown lists them.
  rust "macros_rt::values()"
  sig { returns(T::Array[String]) }
  def self.values = (0..127).map(&:to_s)

  # The macros with macro `old` renamed `new` ("|" and line breaks become spaces, the ends trimmed), in its place.
  # Unchanged when the new name is empty or another macro's.
  rust "macros_rt::rename(macros, old, new)"
  sig { params(macros: String, old: String, new: String).returns(String) }
  def self.rename(macros, old, new)
    clean = new.tr("|\n", "  ").strip
    return macros if clean.empty? || (clean != old && rows(macros).any? { |n, _| n == clean })

    joined(rows(macros).map { |n, m| n == old ? [clean, m] : [n, m] })
  end
  example :rename, "A|1=f0f7\nB|\n", "A", " C ", expect: "C|1=f0f7\nB|\n"
  example :rename, "A|\nB|\n", "A", "B", expect: "A|\nB|\n"

  # The macros with a copy of macro `name`, named `new`, at the end.
  rust "macros_rt::copy(macros, name, new)"
  sig { params(macros: String, name: String, new: String).returns(String) }
  def self.copy(macros, name, new)
    from = rows(macros).find { |n, _| n == name }
    from && !rows(macros).any? { |n, _| n == new } ? joined(rows(macros) + [[new, from.last]]) : macros
  end
  example :copy, "A|1=f0f7\n", "A", "A copy", expect: "A|1=f0f7\nA copy|1=f0f7\n"

  # The macros without macro `name`.
  rust "macros_rt::remove(macros, name)"
  sig { params(macros: String, name: String).returns(String) }
  def self.remove(macros, name) = joined(rows(macros).reject { |n, _| n == name })
  example :remove, "A|\nB|1=f0f7\n", "A", expect: "B|1=f0f7\n"

  # [name, {slot => message}] for each macro, and back; the first of base, "base 2", ... not taken (Ruby only).
  def self.rows(macros)
    macros.split("\n").filter_map do |l|
      n, rest = l.split("|", 2)
      next unless rest

      [n, rest.split(";").to_h { |e| s, m = e.split("=", 2); [s.to_i, m.to_s] }]
    end
  end
  def self.joined(rows) = rows.map { |n, m| "#{n}|#{m.sort.map { |s, x| "#{s}=#{x}" }.join(";")}\n" }.join
  def self.free(macros, base)
    taken = rows(macros).map(&:first)
    ([base] + (2..taken.size + 2).map { |i| "#{base} #{i}" }).find { |c| !taken.include?(c) }
  end
end

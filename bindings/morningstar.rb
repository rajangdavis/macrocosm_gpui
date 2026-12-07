# typed: true
# Morningstar MC8 Pro (v3.14.0) and ML10X rev B (v1.2.0) SysEx encoders (morningstar.rs).
# Pure, loosely coupled functions — no assumptions about which pedals live in which ML10X loops.
module Morningstar
  extend T::Sig
  extend GpuiDsl::BindingDsl

  rust_file "morningstar.rs", as: :morningstar_rt

  rust "morningstar_rt::mc8_connect()"
  sig { returns(String) }
  def self.mc8_connect = "f00021240000001b00000000000000006ef7"
  example :mc8_connect, expect: "f00021240000001b00000000000000006ef7"

  rust "morningstar_rt::mc8_disconnect()"
  sig { returns(String) }
  def self.mc8_disconnect = "f00021240800001c000000000000000061f7"
  example :mc8_disconnect, expect: "f00021240800001c000000000000000061f7"

  rust "morningstar_rt::mc8_select_preset(preset)"
  sig { params(preset: I64).returns(String) }
  def self.mc8_select_preset(preset) = nil

  rust "morningstar_rt::mc8_select_exp(exp)"
  sig { params(exp: I64).returns(String) }
  def self.mc8_select_exp(exp) = nil

  rust "morningstar_rt::mc8_preset_write(bank, preset, name, messages)"
  sig { params(bank: I64, preset: I64, name: String, messages: String).returns(String) }
  def self.mc8_preset_write(bank, preset, name, messages) = nil

  rust "morningstar_rt::mc8_exp_write(bank, exp, assignments)"
  sig { params(bank: I64, exp: I64, assignments: String).returns(String) }
  def self.mc8_exp_write(bank, exp, assignments) = nil

  rust "morningstar_rt::ml10x_simple(edges, name, save)"
  sig { params(edges: String, name: String, save: T::Boolean).returns(String) }
  def self.ml10x_simple(edges, name, save) = nil

  rust "morningstar_rt::ml10x_advanced(edges, name, save)"
  sig { params(edges: String, name: String, save: T::Boolean).returns(String) }
  def self.ml10x_advanced(edges, name, save) = nil

  rust "morningstar_rt::ml10x_ctrl(op, loops, device_id)"
  sig { params(op: String, loops: String, device_id: I64).returns(String) }
  def self.ml10x_ctrl(op, loops, device_id) = nil

  rust "morningstar_rt::ml10x_select(bank, preset)"
  sig { params(bank: I64, preset: I64).returns(String) }
  def self.ml10x_select(bank, preset) = nil

  rust "morningstar_rt::ui_count(payload)"
  sig { params(payload: String).returns(I64) }
  def self.ui_count(payload) = payload.empty? ? 0 : payload.lines.size
  example :ui_count, "", expect: 0
  example :ui_count, "3\npedal\tEnzo", expect: 2

  rust "morningstar_rt::ui_field(payload, row, col)"
  sig { params(payload: String, row: I64, col: I64).returns(String) }
  def self.ui_field(payload, row, col)
    return "" if row < 0 || col < 0
    line = payload.split("\n")[row]
    return "" unless line
    line.split("\t")[col] || ""
  end
  example :ui_field, "3\npedal\tEnzo", 0, 0, expect: "3"
  example :ui_field, "3\npedal\tEnzo", 1, 0, expect: "pedal"
  example :ui_field, "3\npedal\tEnzo", 1, 1, expect: "Enzo"

  rust "morningstar_rt::preset_letter(preset)"
  sig { params(preset: I64).returns(String) }
  def self.preset_letter(preset) = preset >= 0 && preset < 26 ? (65 + preset).chr : "##{preset}"
  example :preset_letter, 0, expect: "A"
  example :preset_letter, 23, expect: "X"

  rust "morningstar_rt::clean_edges(edges)"
  sig { params(edges: String).returns(String) }
  def self.clean_edges(edges) = edges.tr(";", ",").delete("|=\r\n").strip
  example :clean_edges, " input_tip>a_tip; a_tip>output_tip|x=1\n", expect: "input_tip>a_tip, a_tip>output_tipx1"

  rust "morningstar_rt::clean_text(text)"
  sig { params(text: String).returns(String) }
  def self.clean_text(text) = text.tr("|;=\r\n", "     ").strip
  example :clean_text, " lead;1|a=b\n ", expect: "lead 1 a b"

  rust "morningstar_rt::ml10x_loop_options()"
  sig { returns(T::Array[String]) }
  def self.ml10x_loop_options = nil

  rust "morningstar_rt::ml10x_loop_get(loops, slot)"
  sig { params(loops: String, slot: I64).returns(String) }
  def self.ml10x_loop_get(loops, slot)
    return "NONE" if slot < 0 || slot > 6
    normalize_loop_choice(loops.split(",")[slot] || "")
  end
  example :ml10x_loop_get, "", 6, expect: "NONE"
  example :ml10x_loop_get, "NONE,NONE,NONE,NONE,NONE,NONE,E RING", 6, expect: "E RING"

  rust "morningstar_rt::ml10x_loop_set(loops, slot, val)"
  sig { params(loops: String, slot: I64, val: String).returns(String) }
  def self.ml10x_loop_set(loops, slot, val)
    parts = loops.split(",")
    slots = (0..6).map { |i| normalize_loop_choice(parts[i] || "") }
    slots[slot] = normalize_loop_choice(val) if slot >= 0 && slot <= 6
    slots[6] == "NONE" ? slots[0, 6].join(",") : slots.join(",")
  end
  example :ml10x_loop_set, "", 6, "E RING", expect: "NONE,NONE,NONE,NONE,NONE,NONE,E RING"
  example :ml10x_loop_set, "NONE,NONE,NONE,NONE,NONE,NONE,E RING", 6, "NONE", expect: "NONE,NONE,NONE,NONE,NONE,NONE"

  rust "morningstar_rt::custom_loop_clean_name(name)"
  sig { params(name: String).returns(String) }
  def self.custom_loop_clean_name(name) = nil

  rust "morningstar_rt::custom_loop_count(custom)"
  sig { params(custom: String).returns(I64) }
  def self.custom_loop_count(custom) = nil

  rust "morningstar_rt::custom_loop_name_at(custom, idx)"
  sig { params(custom: String, idx: I64).returns(String) }
  def self.custom_loop_name_at(custom, idx) = nil

  rust "morningstar_rt::custom_loop_id_at(custom, idx)"
  sig { params(custom: String, idx: I64).returns(String) }
  def self.custom_loop_id_at(custom, idx) = nil

  rust "morningstar_rt::custom_loop_add(custom, name, loop_id)"
  sig { params(custom: String, name: String, loop_id: String).returns(String) }
  def self.custom_loop_add(custom, name, loop_id) = nil

  rust "morningstar_rt::custom_loop_set_loop(custom, name, loop_id)"
  sig { params(custom: String, name: String, loop_id: String).returns(String) }
  def self.custom_loop_set_loop(custom, name, loop_id) = nil

  rust "morningstar_rt::custom_loop_step_loop(custom, name, delta)"
  sig { params(custom: String, name: String, delta: I64).returns(String) }
  def self.custom_loop_step_loop(custom, name, delta) = nil

  rust "morningstar_rt::custom_loop_rename(custom, old_name, new_name)"
  sig { params(custom: String, old_name: String, new_name: String).returns(String) }
  def self.custom_loop_rename(custom, old_name, new_name) = nil

  rust "morningstar_rt::custom_loop_remove(custom, name)"
  sig { params(custom: String, name: String).returns(String) }
  def self.custom_loop_remove(custom, name) = nil

  rust "morningstar_rt::macro_custom_has(macros, macro_name, loop_name)"
  sig { params(macros: String, macro_name: String, loop_name: String).returns(T::Boolean) }
  def self.macro_custom_has(macros, macro_name, loop_name) = nil

  rust "morningstar_rt::macro_custom_toggle(macros, macro_name, loop_name)"
  sig { params(macros: String, macro_name: String, loop_name: String).returns(String) }
  def self.macro_custom_toggle(macros, macro_name, loop_name) = nil

  rust "morningstar_rt::macro_custom_rename_all(macros, old_name, new_name)"
  sig { params(macros: String, old_name: String, new_name: String).returns(String) }
  def self.macro_custom_rename_all(macros, old_name, new_name) = nil

  rust "morningstar_rt::macro_custom_remove_all(macros, loop_name)"
  sig { params(macros: String, loop_name: String).returns(String) }
  def self.macro_custom_remove_all(macros, loop_name) = nil

  rust "morningstar_rt::ml10x_loop_pedal_label(loops, custom, loop_id)"
  sig { params(loops: String, custom: String, loop_id: String).returns(String) }
  def self.ml10x_loop_pedal_label(loops, custom, loop_id)
    norm = normalize_loop_choice(loop_id)
    return loop_id.strip.upcase if norm == "NONE"
    stereo = %w[A B C D E].include?(norm)
    matches = lambda do |assigned|
      next false if assigned == "NONE"
      if stereo
        assigned == norm || assigned == "#{norm} TIP" || assigned == "#{norm} RING"
      else
        assigned == norm || (%w[A B C D E].include?(assigned) && norm.start_with?(assigned))
      end
    end
    shorts = %w[ENZO HEDRA POLYMOON MERCURY7 OTTOBIT MOBIUS NUX]
    names = []
    (0..6).each { |s| names << shorts[s] if matches.call(ml10x_loop_get(loops, s)) }
    custom.each_line do |line|
      raw_name, raw_loop = line.split("|", 2)
      next unless raw_loop
      cname = raw_name.tr("|;=,\r\n", " ").split.join(" ")
      next if cname.empty?
      names << cname.upcase if matches.call(normalize_loop_choice(raw_loop))
    end
    names.empty? ? norm : "#{norm}: #{names.join("/")}"
  end
  example :ml10x_loop_pedal_label, "NONE,NONE,NONE,NONE,NONE,NONE,E RING", "", "E RING", expect: "E RING: NUX"
  example :ml10x_loop_pedal_label, "NONE,NONE,NONE,NONE,NONE,NONE,E RING", "", "E", expect: "E: NUX"

  rust "morningstar_rt::ml10x_loop_button_count(loops, custom, edges)"
  sig { params(loops: String, custom: String, edges: String).returns(I64) }
  def self.ml10x_loop_button_count(loops, custom, edges) = nil

  rust "morningstar_rt::ml10x_loop_button_at(loops, custom, edges, idx)"
  sig { params(loops: String, custom: String, edges: String, idx: I64).returns(String) }
  def self.ml10x_loop_button_at(loops, custom, edges, idx) = nil

  rust "morningstar_rt::ml10x_chain_count(edges)"
  sig { params(edges: String).returns(I64) }
  def self.ml10x_chain_count(edges) = nil

  rust "morningstar_rt::ml10x_chain_loop_at(edges, idx)"
  sig { params(edges: String, idx: I64).returns(String) }
  def self.ml10x_chain_loop_at(edges, idx) = nil

  rust "morningstar_rt::ml10x_chain_bypassed_at(edges, idx)"
  sig { params(edges: String, idx: I64).returns(T::Boolean) }
  def self.ml10x_chain_bypassed_at(edges, idx) = nil

  rust "morningstar_rt::ml10x_chain_has(edges, loop_id)"
  sig { params(edges: String, loop_id: String).returns(T::Boolean) }
  def self.ml10x_chain_has(edges, loop_id) = nil

  rust "morningstar_rt::ml10x_chain_toggle(edges, loop_id)"
  sig { params(edges: String, loop_id: String).returns(String) }
  def self.ml10x_chain_toggle(edges, loop_id) = nil

  rust "morningstar_rt::ml10x_chain_move(edges, idx, delta)"
  sig { params(edges: String, idx: I64, delta: I64).returns(String) }
  def self.ml10x_chain_move(edges, idx, delta) = nil

  rust "morningstar_rt::ml10x_chain_toggle_bypass(edges, idx)"
  sig { params(edges: String, idx: I64).returns(String) }
  def self.ml10x_chain_toggle_bypass(edges, idx) = nil

  rust "morningstar_rt::ml10x_chain_make_parallel(edges)"
  sig { params(edges: String).returns(String) }
  def self.ml10x_chain_make_parallel(edges) = nil

  rust "morningstar_rt::ml10x_chain_from_pedals(loops, custom, user_macros, macro_name, channels)"
  sig do
    params(
      loops: String,
      custom: String,
      user_macros: String,
      macro_name: String,
      channels: String,
    ).returns(String)
  end
  def self.ml10x_chain_from_pedals(loops, custom, user_macros, macro_name, channels) = nil

  rust "morningstar_rt::ml10x_edges_error(edges)"
  sig { params(edges: String).returns(String) }
  def self.ml10x_edges_error(edges) = nil

  rust "morningstar_rt::mc8_message_slot_count(messages)"
  sig { params(messages: String).returns(I64) }
  def self.mc8_message_slot_count(messages) = nil

  rust "morningstar_rt::build_macro_mc8_messages(user_macros, macro_name, channels, ml10x_channel, custom)"
  sig do
    params(
      user_macros: String,
      macro_name: String,
      channels: String,
      ml10x_channel: I64,
      custom: String,
    ).returns(String)
  end
  def self.build_macro_mc8_messages(user_macros, macro_name, channels, ml10x_channel, custom) = nil

  rust "morningstar_rt::build_macro_ml10x_recall_sysex(user_macros, macro_name)"
  sig { params(user_macros: String, macro_name: String).returns(String) }
  def self.build_macro_ml10x_recall_sysex(user_macros, macro_name) = nil

  rust "morningstar_rt::build_macro_custom_loop_engage_sysex(custom, user_macros, macro_name)"
  sig { params(custom: String, user_macros: String, macro_name: String).returns(String) }
  def self.build_macro_custom_loop_engage_sysex(custom, user_macros, macro_name) = nil

  rust "morningstar_rt::build_macro_custom_loop_bypass_sysex(custom, user_macros, macro_name)"
  sig { params(custom: String, user_macros: String, macro_name: String).returns(String) }
  def self.build_macro_custom_loop_bypass_sysex(custom, user_macros, macro_name) = nil

  rust "morningstar_rt::build_all_custom_loops_bypass_sysex(custom)"
  sig { params(custom: String).returns(String) }
  def self.build_all_custom_loops_bypass_sysex(custom) = nil

  rust "morningstar_rt::mc8_draft_slot_summary(draft_macros, macro_name, channels, ml10x_channel, custom, draft_edges, draft_ml10x_name)"
  sig do
    params(
      draft_macros: String,
      macro_name: String,
      channels: String,
      ml10x_channel: I64,
      custom: String,
      draft_edges: String,
      draft_ml10x_name: String,
    ).returns(String)
  end
  def self.mc8_draft_slot_summary(draft_macros, macro_name, channels, ml10x_channel, custom, draft_edges, draft_ml10x_name) = nil

  rust "morningstar_rt::mc8_draft_over_limit(draft_macros, macro_name, channels, ml10x_channel, custom, draft_edges, draft_ml10x_name)"
  sig do
    params(
      draft_macros: String,
      macro_name: String,
      channels: String,
      ml10x_channel: I64,
      custom: String,
      draft_edges: String,
      draft_ml10x_name: String,
    ).returns(T::Boolean)
  end
  def self.mc8_draft_over_limit(draft_macros, macro_name, channels, ml10x_channel, custom, draft_edges, draft_ml10x_name) = nil

  rust "morningstar_rt::build_macro_mc8_exp(user_macros, macro_name, channels)"
  sig do
    params(
      user_macros: String,
      macro_name: String,
      channels: String,
    ).returns(String)
  end
  def self.build_macro_mc8_exp(user_macros, macro_name, channels) = nil

  # Helpers for Ruby reference bodies above (no sig, no rust: Ruby only).
  def self.normalize_loop_choice(val)
    case val.strip.upcase
    when "A" then "A"
    when "B" then "B"
    when "C" then "C"
    when "D" then "D"
    when "E" then "E"
    when "A TIP", "A_TIP", "A+" then "A TIP"
    when "A RING", "A_RING", "A-" then "A RING"
    when "B TIP", "B_TIP", "B+" then "B TIP"
    when "B RING", "B_RING", "B-" then "B RING"
    when "C TIP", "C_TIP", "C+" then "C TIP"
    when "C RING", "C_RING", "C-" then "C RING"
    when "D TIP", "D_TIP", "D+" then "D TIP"
    when "D RING", "D_RING", "D-" then "D RING"
    when "E TIP", "E_TIP", "E+" then "E TIP"
    when "E RING", "E_RING", "E-" then "E RING"
    else "NONE"
    end
  end
end

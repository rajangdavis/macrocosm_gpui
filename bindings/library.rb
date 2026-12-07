# typed: true
# Preset and macro sharing, `macrocosm-v1` JSON export/import, and backup merge codecs (library.rs).
module Library
  extend T::Sig
  extend GpuiDsl::BindingDsl

  crate "serde_json", "1"
  rust_file "library.rs", as: :library_rt

  rust "library_rt::export_preset(slot, name, sysex)"
  sig { params(slot: I64, name: String, sysex: String).returns(String) }
  def self.export_preset(slot, name, sysex) = nil

  rust "library_rt::export_macro(user_macros, name)"
  sig { params(user_macros: String, name: String).returns(String) }
  def self.export_macro(user_macros, name) = nil

  rust "library_rt::export_backup(user_presets, user_macros, channels, mc8_channel, ml10x_channel, ml10x_loops, custom_loops)"
  sig do
    params(user_presets: String, user_macros: String, channels: String, mc8_channel: I64, ml10x_channel: I64,
           ml10x_loops: String, custom_loops: String).returns(String)
  end
  def self.export_backup(user_presets, user_macros, channels, mc8_channel, ml10x_channel, ml10x_loops, custom_loops) = nil

  rust "library_rt::export_backup_v2(user_presets, user_macros, channels, mc8_channel, ml10x_channel, nux_channel, ml10x_loops, custom_loops)"
  sig do
    params(user_presets: String, user_macros: String, channels: String, mc8_channel: I64, ml10x_channel: I64,
           nux_channel: I64, ml10x_loops: String, custom_loops: String).returns(String)
  end
  def self.export_backup_v2(user_presets, user_macros, channels, mc8_channel, ml10x_channel, nux_channel, ml10x_loops, custom_loops) = nil

  rust "library_rt::import_presets(user_presets, payload, default_slot, replace)"
  sig { params(user_presets: String, payload: String, default_slot: I64, replace: T::Boolean).returns(String) }
  def self.import_presets(user_presets, payload, default_slot, replace) = nil

  rust "library_rt::import_macros(user_macros, payload, replace)"
  sig { params(user_macros: String, payload: String, replace: T::Boolean).returns(String) }
  def self.import_macros(user_macros, payload, replace) = nil

  rust "library_rt::import_summary(user_presets, user_macros, payload, default_slot, replace)"
  sig do
    params(user_presets: String, user_macros: String, payload: String, default_slot: I64,
           replace: T::Boolean).returns(String)
  end
  def self.import_summary(user_presets, user_macros, payload, default_slot, replace) = nil

  rust "library_rt::import_setting(payload, key, fallback)"
  sig { params(payload: String, key: String, fallback: String).returns(String) }
  def self.import_setting(payload, key, fallback) = nil
end

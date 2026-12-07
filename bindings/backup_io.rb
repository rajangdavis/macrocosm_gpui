# typed: true
# File-system backup & preset-pack I/O effects (backup_io.rs).
module BackupIo
  extend T::Sig
  extend GpuiDsl::BindingDsl

  rust_file "backup_io.rs", as: :backup_io_rt

  rust "backup_io_rt::write_backup(json)", effect: true
  sig { params(json: String).returns(String) }
  def self.write_backup(json) = nil

  rust "backup_io_rt::list_backups()", effect: true
  sig { returns(T::Array[String]) }
  def self.list_backups = nil

  rust "backup_io_rt::read_file(path)", effect: true
  sig { params(path: String).returns(String) }
  def self.read_file(path) = nil

  rust "backup_io_rt::write_file(path, content)", effect: true
  sig { params(path: String, content: String).returns(String) }
  def self.write_file(path, content) = nil
end

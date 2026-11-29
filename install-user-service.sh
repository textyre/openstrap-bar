#!/usr/bin/env bash
set -euo pipefail

project_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
runtime_root="${XDG_CACHE_HOME:-$HOME/.cache}/openstrap-bar"
runtime_dir="$runtime_root/build"
install_dir="$HOME/.local/bin"
unit_dir="${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user"
unit_name="openstrap-bar.service"
installed_binary="$install_dir/openstrap-bar"
staged_binary="$install_dir/.openstrap-bar.new"

runtime_files=(
  "dist"
  "src-tauri/Cargo.lock"
  "src-tauri/Cargo.toml"
  "src-tauri/build.rs"
  "src-tauri/capabilities"
  "src-tauri/icons"
  "src-tauri/src"
  "src-tauri/tauri.conf.json"
)

mkdir -p -- "$runtime_dir"

tar -C "$project_dir" -cf - "${runtime_files[@]}" |
  tar -C "$runtime_dir" -xf -

export CARGO_TARGET_DIR="$runtime_root/target"
cargo build --manifest-path "$runtime_dir/src-tauri/Cargo.toml"

built_binary="$CARGO_TARGET_DIR/debug/openstrap-bar"
install -Dm755 "$built_binary" "$staged_binary"
mv -f -- "$staged_binary" "$installed_binary"

install -Dm644 \
    "$project_dir/systemd/$unit_name" \
    "$unit_dir/$unit_name"

systemctl --user daemon-reload
systemctl --user enable "$unit_name"
systemctl --user restart "$unit_name"

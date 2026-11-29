#!/usr/bin/env bash
set -euo pipefail

project_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
test_dir="$(mktemp -d)"
trap 'rm -rf -- "$test_dir"' EXIT

mkdir -p -- "$test_dir/bin" "$test_dir/home"

cat >"$test_dir/bin/systemctl" <<'EOF'
#!/usr/bin/env bash
printf '%s\n' "$*" >>"$SYSTEMCTL_LOG"
EOF
chmod +x "$test_dir/bin/systemctl"

cat >"$test_dir/bin/cargo" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
mkdir -p -- "$CARGO_TARGET_DIR/debug"
printf '#!/usr/bin/env bash\nexit 0\n' >"$CARGO_TARGET_DIR/debug/openstrap-bar"
chmod +x "$CARGO_TARGET_DIR/debug/openstrap-bar"
EOF
chmod +x "$test_dir/bin/cargo"

HOME="$test_dir/home" \
PATH="$test_dir/bin:$PATH" \
SYSTEMCTL_LOG="$test_dir/systemctl.log" \
    bash "$project_dir/install-user-service.sh"

cmp \
    "$project_dir/systemd/openstrap-bar.service" \
    "$test_dir/home/.config/systemd/user/openstrap-bar.service"
grep -Fqx -- "--user daemon-reload" "$test_dir/systemctl.log"
grep -Fqx -- "--user enable openstrap-bar.service" "$test_dir/systemctl.log"
grep -Fqx -- "--user restart openstrap-bar.service" "$test_dir/systemctl.log"
test -x "$test_dir/home/.local/bin/openstrap-bar"

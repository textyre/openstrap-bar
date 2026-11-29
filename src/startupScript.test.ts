import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";

function readProjectFile(path: string): string {
  return readFileSync(resolve(process.cwd(), path), "utf8");
}

describe("VM deployment and startup", () => {
  it("starts the installed binary without build tooling or the shared mount", () => {
    const launcher = readProjectFile("run-vm.sh");
    const unit = readProjectFile("systemd/openstrap-bar.service");

    expect(launcher).toContain('exec "$install_dir/openstrap-bar"');
    expect(launcher).not.toContain("cargo ");
    expect(launcher).not.toContain("tar ");

    expect(unit).toContain("WorkingDirectory=%h/.local/bin");
    expect(unit).toContain("ExecStart=%h/.local/bin/openstrap-bar");
    expect(unit).not.toContain("/mnt/openstrap-bar");
    expect(unit).not.toContain("run-vm.sh");
  });

  it("builds and installs the binary only during deployment", () => {
    const installer = readProjectFile("install-user-service.sh");

    expect(installer).toContain("runtime_files=(");
    expect(installer).toContain('"dist"');
    expect(installer).toContain('"src-tauri/icons"');
    expect(installer).toContain('"src-tauri/src"');
    expect(installer).not.toMatch(/-cf - \.\s*\|/);
    expect(installer).toContain("cargo build --manifest-path");
    expect(installer).toContain('install -Dm755 "$built_binary" "$staged_binary"');
    expect(installer).toContain('mv -f -- "$staged_binary" "$installed_binary"');
  });
});

import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export type Workspace = {
  number: number;
  name: string;
  active: boolean;
  /** Optional only while an older backend instance is handing off to a newer UI. */
  occupied?: boolean;
  icons: string[];
};

const WORKSPACES_CHANGED_EVENT = "workspaces-changed";

export async function watchWorkspaces(
  onChange: (workspaces: Workspace[]) => void,
): Promise<UnlistenFn> {
  const unlisten = await listen<Workspace[]>(
    WORKSPACES_CHANGED_EVENT,
    ({ payload }) => onChange(payload),
  );

  try {
    onChange(await invoke<Workspace[]>("get_workspaces"));
  } catch (error) {
    unlisten();
    throw error;
  }

  return unlisten;
}

export function switchWorkspace(number: number): Promise<void> {
  return invoke("switch_workspace", { number });
}

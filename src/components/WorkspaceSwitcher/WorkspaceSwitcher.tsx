import type { Workspace } from "../../workspace";
import "./WorkspaceSwitcher.css";

export type WorkspaceLinkState = "connecting" | "online" | "offline";

type WorkspaceSwitcherProps = {
  workspaces: Workspace[];
  linkState?: WorkspaceLinkState;
  onSelect: (number: number) => void;
};

const LINK_LABELS: Record<WorkspaceLinkState, string> = {
  connecting: "i3 IPC: подключение",
  online: "i3 IPC: подключено",
  offline: "i3 IPC: нет соединения",
};

const WORKSPACE_ROLE_ICONS: Record<number, string> = {
  1: "\uf0ac",
  2: "\uf121",
  3: "\uf120",
};

const GENERIC_WORKSPACE_ICON = "\uf2d0";

export function WorkspaceSwitcher({
  workspaces,
  linkState = "connecting",
  onSelect,
}: WorkspaceSwitcherProps) {
  return (
    <nav className="workspace-module" aria-label="Рабочие столы">
      <span className="workspace-ident" aria-hidden="true">
        OSB<span>/OPS</span>
      </span>
      <span className="workspace-separator" aria-hidden="true" />
      <div className="workspace-list">
        {workspaces.map((workspace) => {
          // Keep the view usable during a hot frontend/backend version hand-off.
          const icons = workspace.icons ?? [];
          const occupied = workspace.occupied ?? icons.length > 0;
          const state = workspace.active
            ? "active"
            : occupied
              ? "occupied"
              : "empty";
          const visibleIcons = workspace.active
            ? icons.length > 0
              ? icons
              : [
                  WORKSPACE_ROLE_ICONS[workspace.number] ??
                    GENERIC_WORKSPACE_ICON,
                ]
            : [];

          return (
            <button
              key={workspace.number}
              className="workspace"
              type="button"
              data-active={workspace.active}
              data-occupied={occupied}
              data-state={state}
              aria-current={workspace.active ? "page" : undefined}
              aria-label={`Рабочий стол ${workspace.name}`}
              title={workspace.name}
              onClick={() => onSelect(workspace.number)}
            >
              <span className="workspace-number" aria-hidden="true">
                {String(workspace.number).padStart(2, "0")}
                {occupied && (
                  <span className="workspace-occupied-dot" />
                )}
              </span>
              {visibleIcons.length > 0 && (
                <span className="workspace-icons" aria-hidden="true">
                  {visibleIcons.map((icon, index) => (
                    <span className="workspace-app-icon" key={`${icon}-${index}`}>
                      {icon}
                    </span>
                  ))}
                </span>
              )}
            </button>
          );
        })}
      </div>
      <span className="workspace-link-separator" aria-hidden="true" />
      <span
        className="workspace-link"
        data-state={linkState}
        role="status"
        aria-label={LINK_LABELS[linkState]}
        title={LINK_LABELS[linkState]}
      >
        LINK
      </span>
    </nav>
  );
}

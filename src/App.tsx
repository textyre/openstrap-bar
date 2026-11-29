import { useEffect, useRef, useState } from "react";
import { MissionClock } from "./components/MissionClock/MissionClock";
import { SystemTelemetry } from "./components/SystemTelemetry/SystemTelemetry";
import {
  WorkspaceSwitcher,
  type WorkspaceLinkState,
} from "./components/WorkspaceSwitcher/WorkspaceSwitcher";
import {
  switchWorkspace,
  type Workspace,
  watchWorkspaces,
} from "./workspace";
import {
  type SystemTelemetrySnapshot,
  watchSystemTelemetry,
} from "./systemTelemetry";
import { watchWindowShape } from "./windowShape";

const INITIAL_WORKSPACES: Workspace[] = [
  { number: 1, name: "1", active: false, occupied: false, icons: [] },
  { number: 2, name: "2", active: false, occupied: false, icons: [] },
  { number: 3, name: "3", active: false, occupied: false, icons: [] },
];

const INITIAL_TELEMETRY: SystemTelemetrySnapshot = {
  hostname: "—",
  network: null,
  cpuPercent: 0,
  memoryPercent: 0,
};

export function App() {
  const barRef = useRef<HTMLElement>(null);
  const [workspaces, setWorkspaces] =
    useState<Workspace[]>(INITIAL_WORKSPACES);
  const [workspaceLinkState, setWorkspaceLinkState] =
    useState<WorkspaceLinkState>("connecting");
  const [telemetry, setTelemetry] =
    useState<SystemTelemetrySnapshot>(INITIAL_TELEMETRY);

  useEffect(() => {
    if (barRef.current === null) {
      return;
    }

    return watchWindowShape(barRef.current);
  }, []);

  useEffect(() => watchSystemTelemetry(setTelemetry), []);

  useEffect(() => {
    let disposed = false;
    let stopWatching: (() => void) | undefined;

    setWorkspaceLinkState("connecting");

    void watchWorkspaces((nextWorkspaces) => {
      if (!disposed) {
        setWorkspaces(nextWorkspaces);
      }
    })
      .then((unlisten) => {
        if (disposed) {
          unlisten();
        } else {
          stopWatching = unlisten;
          setWorkspaceLinkState("online");
        }
      })
      .catch(() => {
        if (!disposed) {
          setWorkspaceLinkState("offline");
        }
      });

    return () => {
      disposed = true;
      stopWatching?.();
    };
  }, []);

  return (
    <main ref={barRef} className="bar-window" aria-label="OpenStrap Bar">
      <WorkspaceSwitcher
        workspaces={workspaces}
        linkState={workspaceLinkState}
        onSelect={(number) => {
          setWorkspaces((currentWorkspaces) =>
            currentWorkspaces.map((workspace) => ({
              ...workspace,
              active: workspace.number === number,
            })),
          );
          void switchWorkspace(number).catch(() => {
            // The regular browser preview has no Tauri backend.
          });
        }}
      />
      <MissionClock />
      <SystemTelemetry telemetry={telemetry} />
    </main>
  );
}

import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { WorkspaceSwitcher } from "./WorkspaceSwitcher";

describe("WorkspaceSwitcher", () => {
  afterEach(cleanup);

  it("renders exactly the backend-provided workspaces", () => {
    render(
      <WorkspaceSwitcher
        workspaces={[
          { number: 1, name: "1:web", active: false, icons: [] },
          { number: 2, name: "2", active: true, icons: [] },
          { number: 3, name: "3", active: false, icons: [] },
          { number: 5, name: "5:term", active: false, icons: [] },
        ]}
        onSelect={() => undefined}
      />,
    );

    expect(
      screen.getByRole("button", { name: "Рабочий стол 2" }),
    ).toHaveAttribute("aria-current", "page");
    expect(screen.getAllByRole("button")).toHaveLength(4);
    expect(
      screen.getByRole("button", { name: "Рабочий стол 5:term" }),
    ).toBeInTheDocument();
    expect(
      screen.queryByRole("button", { name: "Рабочий стол 4" }),
    ).not.toBeInTheDocument();
  });

  it("shows application icons only on the active workspace", () => {
    render(
      <WorkspaceSwitcher
        workspaces={[
          { number: 1, name: "1:web", active: true, icons: ["\uf269"] },
          { number: 5, name: "5:term", active: false, icons: ["\uf120"] },
        ]}
        onSelect={() => undefined}
      />,
    );

    expect(
      screen.getByRole("button", { name: "Рабочий стол 1:web" }),
    ).toHaveTextContent("01\uf269");
    expect(
      screen.getByRole("button", { name: "Рабочий стол 5:term" }),
    ).toHaveTextContent("05");
    expect(
      screen.getByRole("button", { name: "Рабочий стол 5:term" }),
    ).not.toHaveTextContent("\uf120");
  });

  it("renders application icons even when the i3 workspace name is numeric", () => {
    render(
      <WorkspaceSwitcher
        workspaces={[
          {
            number: 1,
            name: "1",
            active: true,
            icons: ["\uf269", "\uf120"],
          },
        ]}
        onSelect={() => undefined}
      />,
    );

    expect(
      screen.getByRole("button", { name: "Рабочий стол 1" }),
    ).toHaveTextContent("01\uf269\uf120");
  });

  it("shows a role icon immediately when an empty workspace becomes active", () => {
    render(
      <WorkspaceSwitcher
        workspaces={[
          { number: 1, name: "1", active: false, icons: [] },
          { number: 2, name: "2", active: true, icons: [] },
          { number: 3, name: "3", active: false, icons: [] },
        ]}
        onSelect={() => undefined}
      />,
    );

    expect(
      screen.getByRole("button", { name: "Рабочий стол 2" }),
    ).toHaveTextContent("02\uf121");
    expect(
      screen.getByRole("button", { name: "Рабочий стол 1" }),
    ).toHaveTextContent("01");
  });

  it("distinguishes empty, occupied, and active workspace states", () => {
    render(
      <WorkspaceSwitcher
        workspaces={[
          {
            number: 1,
            name: "1",
            active: false,
            occupied: false,
            icons: [],
          },
          {
            number: 2,
            name: "2:web",
            active: false,
            occupied: true,
            icons: ["\uf269"],
          },
          {
            number: 3,
            name: "3:term",
            active: true,
            occupied: true,
            icons: ["\uf120"],
          },
        ]}
        onSelect={() => undefined}
      />,
    );

    const empty = screen.getByRole("button", { name: "Рабочий стол 1" });
    const occupied = screen.getByRole("button", {
      name: "Рабочий стол 2:web",
    });
    const active = screen.getByRole("button", {
      name: "Рабочий стол 3:term",
    });

    expect(empty).toHaveAttribute("data-state", "empty");
    expect(occupied).toHaveAttribute("data-state", "occupied");
    expect(occupied.querySelector(".workspace-occupied-dot")).not.toBeNull();
    expect(active).toHaveAttribute("data-state", "active");
    expect(active).toHaveAttribute("data-occupied", "true");
    expect(active.querySelector(".workspace-occupied-dot")).not.toBeNull();
  });

  it("shows the real i3 subscription state in the LINK indicator", () => {
    const { container } = render(
      <WorkspaceSwitcher
        workspaces={[{ number: 1, name: "1", active: true, icons: [] }]}
        linkState="online"
        onSelect={() => undefined}
      />,
    );

    expect(screen.getByLabelText("i3 IPC: подключено")).toHaveTextContent(
      "LINK",
    );
    expect(
      container.querySelector(".workspace-link-separator"),
    ).toBeInTheDocument();
  });

  it("requests switching to the clicked workspace", () => {
    const onSelect = vi.fn();
    render(
      <WorkspaceSwitcher
        workspaces={[
          { number: 1, name: "1", active: true, icons: [] },
          { number: 2, name: "2", active: false, icons: [] },
          { number: 3, name: "3", active: false, icons: [] },
        ]}
        onSelect={onSelect}
      />,
    );

    fireEvent.click(
      screen.getByRole("button", { name: "Рабочий стол 3" }),
    );

    expect(onSelect).toHaveBeenCalledWith(3);
  });
});

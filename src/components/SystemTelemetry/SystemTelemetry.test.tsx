import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { SystemTelemetry } from "./SystemTelemetry";

describe("SystemTelemetry", () => {
  afterEach(cleanup);

  it("exposes each telemetry channel to assistive technology", () => {
    render(
      <SystemTelemetry
        telemetry={{
          hostname: "archbox",
          network: "10.0.2.15",
          cpuPercent: 47,
          memoryPercent: 63,
        }}
      />,
    );

    expect(
      screen.getByRole("region", { name: "Состояние системы" }),
    ).toBeInTheDocument();
    expect(
      screen
        .getByRole("region", { name: "Состояние системы" })
        .querySelector("[title]"),
    ).toBeNull();
    expect(screen.getByText("archbox")).not.toHaveAttribute("title");
    expect(screen.getByLabelText("Сеть: 10.0.2.15")).toBeInTheDocument();
    expect(screen.getByLabelText("CPU: 47%")).toBeInTheDocument();
    expect(screen.getByLabelText("RAM: 63%")).toBeInTheDocument();
  });

  it("marks channels so each value can reserve its own maximum width", () => {
    render(
      <SystemTelemetry
        telemetry={{
          hostname: "host-with-a-long-name",
          network: null,
          cpuPercent: 1,
          memoryPercent: 100,
        }}
      />,
    );

    expect(screen.getByLabelText("Сеть: —")).toHaveAttribute(
      "data-channel",
      "network",
    );
    expect(screen.getByLabelText("CPU: 1%")).toHaveAttribute(
      "data-channel",
      "cpu",
    );
    expect(screen.getByLabelText("RAM: 100%")).toHaveAttribute(
      "data-channel",
      "memory",
    );
  });
});

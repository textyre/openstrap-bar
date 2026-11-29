import { Icon } from "../Icon";
import type { SystemTelemetrySnapshot } from "../../systemTelemetry";
import "./SystemTelemetry.css";

type TelemetryChannel = {
  icon: "network" | "cpu" | "memory";
  label: string;
  value: string;
  tone: "link" | "nominal" | "caution";
};

type SystemTelemetryProps = {
  telemetry: SystemTelemetrySnapshot;
};

export function SystemTelemetry({ telemetry }: SystemTelemetryProps) {
  const channels: TelemetryChannel[] = [
    {
      icon: "network",
      label: "Сеть",
      value: telemetry.network ?? "—",
      tone: "link",
    },
    {
      icon: "cpu",
      label: "CPU",
      value: `${telemetry.cpuPercent}%`,
      tone: loadTone(telemetry.cpuPercent),
    },
    {
      icon: "memory",
      label: "RAM",
      value: `${telemetry.memoryPercent}%`,
      tone: loadTone(telemetry.memoryPercent),
    },
  ];

  return (
    <section
      className="telemetry-module"
      aria-label="Состояние системы"
    >
      <span className="telemetry-ident" aria-hidden="true">
        {telemetry.hostname}
      </span>
      <div className="telemetry-metrics">
        {channels.map((channel) => (
          <StatusChannel key={channel.label} {...channel} />
        ))}
      </div>
      <span className="telemetry-separator" aria-hidden="true" />
      <div className="telemetry-actions">
        <button
          className="telemetry-action"
          type="button"
          aria-label="Открыть настройки"
        >
          <Icon name="settings" />
        </button>
        <button
          className="telemetry-action telemetry-power"
          type="button"
          aria-label="Открыть меню питания"
        >
          <Icon name="power" />
        </button>
      </div>
    </section>
  );
}

function loadTone(percent: number): "nominal" | "caution" {
  return percent >= 80 ? "caution" : "nominal";
}

function StatusChannel({
  icon,
  label,
  value,
  tone,
}: TelemetryChannel) {
  return (
    <div
      className="telemetry-channel"
      data-channel={icon}
      data-tone={tone}
      aria-label={`${label}: ${value}`}
    >
      <Icon name={icon} />
      <span className="telemetry-value">{value}</span>
    </div>
  );
}

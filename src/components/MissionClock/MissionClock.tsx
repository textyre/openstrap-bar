import { useEffect, useState } from "react";
import "./MissionClock.css";

function formatMissionTime(now: Date) {
  const weekday = new Intl.DateTimeFormat("en-GB", {
    weekday: "short",
  }).format(now);
  const date = new Intl.DateTimeFormat("en-GB", {
    day: "2-digit",
    month: "short",
  })
    .format(now)
    .toUpperCase();
  const time = new Intl.DateTimeFormat("ru-RU", {
    hour: "2-digit",
    minute: "2-digit",
    second: "2-digit",
  }).format(now);

  return { weekday: weekday.toUpperCase(), date, time };
}

export function MissionClock() {
  const [now, setNow] = useState(() => new Date());

  useEffect(() => {
    const timer = window.setInterval(() => setNow(new Date()), 1_000);
    return () => window.clearInterval(timer);
  }, []);

  const { weekday, date, time } = formatMissionTime(now);

  return (
    <button
      className="clock-module"
      type="button"
      aria-label={`Календарь, ${weekday}, ${date}, ${time}`}
      title="Открыть календарь"
    >
      <span className="clock-dtg" aria-hidden="true">
        DTG
      </span>
      <span className="clock-date">
        {weekday}&nbsp; {date}
      </span>
      <span className="clock-divider" aria-hidden="true">
        /
      </span>
      <time className="clock-time" dateTime={now.toISOString()}>
        {time}
      </time>
      <span className="clock-zone" aria-hidden="true">
        MOW
      </span>
    </button>
  );
}

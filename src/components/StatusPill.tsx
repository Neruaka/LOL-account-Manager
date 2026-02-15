interface StatusPillProps {
  active: boolean;
}

export function StatusPill({ active }: StatusPillProps) {
  return (
    <span className={`status-pill ${active ? "status-live" : "status-idle"}`}>
      {active ? "In Game" : "Idle"}
    </span>
  );
}

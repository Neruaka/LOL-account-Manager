import { useEffect, useMemo, useState } from "react";
import { liveSnapshot } from "../lib/api";
import { formatDateTime } from "../lib/format";
import type { LiveSnapshotDto } from "../types/dto";
import { RankBadge } from "../components/RankBadge";

export function CompanionPage() {
  const [snapshot, setSnapshot] = useState<LiveSnapshotDto>({
    updated_at: new Date().toISOString(),
    accounts_in_game: [],
  });
  const [selectedAccountId, setSelectedAccountId] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let mounted = true;

    const loadSnapshot = async () => {
      try {
        const next = await liveSnapshot();
        if (!mounted) {
          return;
        }

        setSnapshot(next);
        setError(null);

        if (!selectedAccountId || !next.accounts_in_game.some((item) => item.account_id === selectedAccountId)) {
          setSelectedAccountId(next.accounts_in_game[0]?.account_id ?? null);
        }
      } catch (err) {
        if (!mounted) {
          return;
        }
        setError(err instanceof Error ? err.message : "Unable to load live data.");
      }
    };

    loadSnapshot().catch(() => {
      // errors are reflected in state
    });

    const timer = window.setInterval(() => {
      loadSnapshot().catch(() => {
        // errors are reflected in state
      });
    }, 6000);

    return () => {
      mounted = false;
      window.clearInterval(timer);
    };
  }, [selectedAccountId]);

  const activeAccount = useMemo(
    () => snapshot.accounts_in_game.find((account) => account.account_id === selectedAccountId) ?? null,
    [selectedAccountId, snapshot.accounts_in_game],
  );

  return (
    <section className="companion-root">
      <header className="companion-header">
        <div>
          <h2>Live Opponents</h2>
          <p className="muted">Updated: {formatDateTime(snapshot.updated_at)}</p>
        </div>
      </header>

      {error ? <div className="error-banner">{error}</div> : null}

      {snapshot.accounts_in_game.length === 0 ? (
        <div className="empty-state compact">No tracked account is currently in game.</div>
      ) : null}

      {snapshot.accounts_in_game.length > 0 ? (
        <>
          <div className="tabs-row">
            {snapshot.accounts_in_game.map((account) => (
              <button
                key={account.account_id}
                className={`tab-button ${selectedAccountId === account.account_id ? "is-active" : ""}`}
                onClick={() => setSelectedAccountId(account.account_id)}
              >
                {account.riot_id}
              </button>
            ))}
          </div>

          {activeAccount ? (
            <article className="panel companion-panel">
              <p className="muted">
                Queue: {activeAccount.queue_label} - Champion: {activeAccount.champion}
              </p>
              <p className="muted">Started: {formatDateTime(activeAccount.started_at)}</p>

              <ul className="opponents-list">
                {activeAccount.opponents.map((opponent) => (
                  <li key={opponent.puuid} className="opponent-item">
                    <div>
                      <p className="riot-id">{opponent.riot_id}</p>
                      <p className="muted">{opponent.champion}</p>
                    </div>
                    <RankBadge
                      rankIconKey={opponent.rank_icon_key}
                      rankTier={opponent.rank_tier}
                      rankDivision={opponent.rank_division}
                      rankLp={opponent.rank_lp}
                    />
                  </li>
                ))}
              </ul>
            </article>
          ) : null}
        </>
      ) : null}
    </section>
  );
}

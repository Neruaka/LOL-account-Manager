import { useCallback, useEffect, useMemo, useState } from "react";
import { useNavigate } from "react-router-dom";
import { accountsList } from "../lib/api";
import { formatDateTime } from "../lib/format";
import type { AccountCardDto } from "../types/dto";
import { RankBadge } from "../components/RankBadge";
import { StatusPill } from "../components/StatusPill";

export function AccountsPage() {
  const navigate = useNavigate();
  const [accounts, setAccounts] = useState<AccountCardDto[]>([]);
  const [loading, setLoading] = useState(true);
  const [refreshing, setRefreshing] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const loadAccounts = useCallback(async (silent = false) => {
    if (silent) {
      setRefreshing(true);
    } else {
      setLoading(true);
    }

    try {
      const next = await accountsList();
      setAccounts(next);
      setError(null);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Unable to load accounts.");
    } finally {
      setLoading(false);
      setRefreshing(false);
    }
  }, []);

  useEffect(() => {
    loadAccounts();
    const timer = window.setInterval(() => {
      loadAccounts(true).catch(() => {
        // polling errors are already reflected in state
      });
    }, 12000);

    return () => {
      window.clearInterval(timer);
    };
  }, [loadAccounts]);

  const totalInGame = useMemo(
    () => accounts.filter((account) => account.is_in_game).length,
    [accounts],
  );

  return (
    <section className="page">
      <header className="page-header">
        <div>
          <h2>Accounts</h2>
          <p className="subtitle">
            {accounts.length} tracked - {totalInGame} currently in game
          </p>
        </div>
        <div className="actions-row">
          <button className="ghost-button" onClick={() => loadAccounts(true)} disabled={refreshing}>
            {refreshing ? "Refreshing..." : "Refresh"}
          </button>
          <button className="primary-button" onClick={() => navigate("/add")}>
            Add Account
          </button>
        </div>
      </header>

      {error ? <div className="error-banner">{error}</div> : null}

      {loading ? <div className="empty-state">Loading accounts...</div> : null}

      {!loading && accounts.length === 0 ? (
        <div className="empty-state">
          <p>No accounts yet.</p>
          <button className="primary-button" onClick={() => navigate("/add")}>
            Add your first account
          </button>
        </div>
      ) : null}

      {!loading && accounts.length > 0 ? (
        <div className="cards-grid">
          {accounts.map((account) => (
            <button
              key={account.id}
              type="button"
              className="account-card"
              onClick={() => navigate(`/accounts/${account.id}`)}
            >
              <div className="card-top">
                <div>
                  <p className="riot-id">{account.riot_id}</p>
                  {account.display_name ? <p className="muted">{account.display_name}</p> : null}
                </div>
                <StatusPill active={account.is_in_game} />
              </div>
              <RankBadge
                rankIconKey={account.rank_icon_key}
                rankTier={account.rank_tier}
                rankDivision={account.rank_division}
                rankLp={account.rank_lp}
                size="medium"
              />
              <p className="muted">Last rank sync: {formatDateTime(account.last_rank_sync_at)}</p>
            </button>
          ))}
        </div>
      ) : null}
    </section>
  );
}

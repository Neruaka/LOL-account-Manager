import { useCallback, useEffect, useMemo, useState } from "react";
import { useNavigate, useParams } from "react-router-dom";
import {
  accountsDelete,
  accountsGet,
  accountsSync,
  accountsUpdate,
  historyList,
} from "../lib/api";
import { formatDateTime, normalizeRiotId } from "../lib/format";
import type { AccountDetailDto, MatchDto } from "../types/dto";
import { RankBadge } from "../components/RankBadge";
import { StatusPill } from "../components/StatusPill";

interface EditableFields {
  display_name: string;
  login_username: string;
  login_password: string;
  riot_game_name: string;
  riot_tag_line: string;
  is_live_enabled: boolean;
}

function toEditable(detail: AccountDetailDto): EditableFields {
  return {
    display_name: detail.display_name ?? "",
    login_username: detail.login_username,
    login_password: detail.login_password,
    riot_game_name: detail.riot_game_name,
    riot_tag_line: detail.riot_tag_line,
    is_live_enabled: detail.is_live_enabled,
  };
}

export function AccountDetailPage() {
  const navigate = useNavigate();
  const { accountId } = useParams<{ accountId: string }>();

  const [detail, setDetail] = useState<AccountDetailDto | null>(null);
  const [form, setForm] = useState<EditableFields | null>(null);
  const [matches, setMatches] = useState<MatchDto[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [showPassword, setShowPassword] = useState(false);
  const [saving, setSaving] = useState(false);
  const [syncing, setSyncing] = useState(false);
  const [toast, setToast] = useState<string | null>(null);

  const loadData = useCallback(async () => {
    if (!accountId) {
      return;
    }

    setLoading(true);
    try {
      const [nextDetail, nextMatches] = await Promise.all([
        accountsGet(accountId),
        historyList(accountId, 20),
      ]);
      setDetail(nextDetail);
      setForm(toEditable(nextDetail));
      setMatches(nextMatches);
      setError(null);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Unable to load account details.");
    } finally {
      setLoading(false);
    }
  }, [accountId]);

  useEffect(() => {
    loadData().catch(() => {
      // errors are handled in state
    });
  }, [loadData]);

  useEffect(() => {
    if (!toast) {
      return;
    }

    const timer = window.setTimeout(() => setToast(null), 2500);
    return () => window.clearTimeout(timer);
  }, [toast]);

  const canSave = useMemo(() => {
    if (!form) {
      return false;
    }

    return Boolean(
      form.login_username.trim() &&
        form.login_password.trim() &&
        form.riot_game_name.trim() &&
        form.riot_tag_line.trim(),
    );
  }, [form]);

  const copyToClipboard = async (value: string) => {
    try {
      await navigator.clipboard.writeText(value);
      setToast("Copied to clipboard");
    } catch {
      setToast("Clipboard copy failed");
    }
  };

  const handleSave = async () => {
    if (!accountId || !form || !canSave) {
      return;
    }

    setSaving(true);
    try {
      const updated = await accountsUpdate(accountId, {
        display_name: form.display_name.trim() || null,
        login_username: form.login_username.trim(),
        login_password: form.login_password,
        riot_game_name: form.riot_game_name.trim(),
        riot_tag_line: form.riot_tag_line.trim(),
        is_live_enabled: form.is_live_enabled,
      });

      setDetail(updated);
      setForm(toEditable(updated));
      setToast("Account updated");
      setError(null);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to update account.");
    } finally {
      setSaving(false);
    }
  };

  const handleSync = async () => {
    if (!accountId) {
      return;
    }

    setSyncing(true);
    try {
      const result = await accountsSync(accountId);
      setToast(result.message);
      await loadData();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to sync account.");
    } finally {
      setSyncing(false);
    }
  };

  const handleDelete = async () => {
    if (!accountId) {
      return;
    }

    const shouldDelete = window.confirm("Delete this account and its match history?");
    if (!shouldDelete) {
      return;
    }

    try {
      await accountsDelete(accountId);
      navigate("/");
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to delete account.");
    }
  };

  if (!accountId) {
    return <div className="empty-state">Missing account id.</div>;
  }

  if (loading || !detail || !form) {
    return <div className="empty-state">Loading account details...</div>;
  }

  return (
    <section className="page">
      <header className="page-header">
        <div>
          <h2>{normalizeRiotId(detail.riot_game_name, detail.riot_tag_line)}</h2>
          <p className="subtitle">Created: {formatDateTime(detail.created_at)}</p>
        </div>
        <div className="actions-row">
          <StatusPill active={detail.is_in_game} />
          <button className="ghost-button" onClick={handleSync} disabled={syncing}>
            {syncing ? "Syncing..." : "Sync now"}
          </button>
          <button className="danger-button" onClick={handleDelete}>
            Delete
          </button>
        </div>
      </header>

      {toast ? <div className="toast-banner">{toast}</div> : null}
      {error ? <div className="error-banner">{error}</div> : null}

      <div className="split-grid">
        <article className="panel">
          <h3>Credentials</h3>
          <div className="field-grid">
            <label className="field">
              <span>Display name</span>
              <input
                value={form.display_name}
                onChange={(event) =>
                  setForm((current) =>
                    current ? { ...current, display_name: event.target.value } : current,
                  )
                }
                placeholder="Optional"
              />
            </label>
            <label className="field">
              <span>Login username</span>
              <div className="inline-field">
                <input
                  value={form.login_username}
                  onChange={(event) =>
                    setForm((current) =>
                      current ? { ...current, login_username: event.target.value } : current,
                    )
                  }
                />
                <button
                  className="icon-button"
                  type="button"
                  onClick={() => copyToClipboard(form.login_username)}
                >
                  Copy
                </button>
              </div>
            </label>
            <label className="field">
              <span>Login password</span>
              <div className="inline-field">
                <input
                  type={showPassword ? "text" : "password"}
                  value={form.login_password}
                  onChange={(event) =>
                    setForm((current) =>
                      current ? { ...current, login_password: event.target.value } : current,
                    )
                  }
                />
                <button
                  className="icon-button"
                  type="button"
                  onClick={() => setShowPassword((current) => !current)}
                >
                  {showPassword ? "Hide" : "Show"}
                </button>
                <button
                  className="icon-button"
                  type="button"
                  onClick={() => copyToClipboard(form.login_password)}
                >
                  Copy
                </button>
              </div>
            </label>
          </div>
        </article>

        <article className="panel">
          <h3>Riot Profile</h3>
          <div className="field-grid">
            <label className="field">
              <span>Game name</span>
              <input
                value={form.riot_game_name}
                onChange={(event) =>
                  setForm((current) =>
                    current ? { ...current, riot_game_name: event.target.value } : current,
                  )
                }
              />
            </label>
            <label className="field">
              <span>Tag line</span>
              <input
                value={form.riot_tag_line}
                onChange={(event) =>
                  setForm((current) =>
                    current ? { ...current, riot_tag_line: event.target.value } : current,
                  )
                }
              />
            </label>
            <label className="checkbox-field">
              <input
                type="checkbox"
                checked={form.is_live_enabled}
                onChange={(event) =>
                  setForm((current) =>
                    current ? { ...current, is_live_enabled: event.target.checked } : current,
                  )
                }
              />
              Enable live spectator tracking
            </label>
          </div>

          <RankBadge
            rankIconKey={detail.rank_icon_key}
            rankTier={detail.rank_tier}
            rankDivision={detail.rank_division}
            rankLp={detail.rank_lp}
            size="medium"
          />

          <p className="muted">Last rank sync: {formatDateTime(detail.last_rank_sync_at)}</p>
          <p className="muted">Last history sync: {formatDateTime(detail.last_history_sync_at)}</p>

          <button className="primary-button" onClick={handleSave} disabled={!canSave || saving}>
            {saving ? "Saving..." : "Save changes"}
          </button>
        </article>
      </div>

      <article className="panel history-panel">
        <h3>Match History</h3>
        {matches.length === 0 ? <p className="muted">No matches synced yet.</p> : null}

        {matches.length > 0 ? (
          <ul className="history-list">
            {matches.map((match) => (
              <li key={match.match_id} className={`history-item ${match.win ? "win" : "loss"}`}>
                <div>
                  <p className="history-title">
                    {match.win ? "Win" : "Loss"} - {match.champion_name}
                  </p>
                  <p className="muted">
                    {match.queue_label} - {match.kills}/{match.deaths}/{match.assists} (KDA {match.kda})
                  </p>
                </div>
                <p className="muted">{formatDateTime(match.game_end_at)}</p>
              </li>
            ))}
          </ul>
        ) : null}
      </article>
    </section>
  );
}

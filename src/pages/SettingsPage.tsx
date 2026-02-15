import { useEffect, useState } from "react";
import {
  companionHide,
  companionShow,
  devtoolsOpen,
  settingsGet,
  settingsUpsert,
  settingsValidateRiotKey,
} from "../lib/api";
import { clampPollInterval, formatDateTime } from "../lib/format";
import type { KeyValidationDto, SettingsDto } from "../types/dto";

export function SettingsPage() {
  const [settings, setSettings] = useState<SettingsDto | null>(null);
  const [riotApiKey, setRiotApiKey] = useState("");
  const [showKey, setShowKey] = useState(false);
  const [livePollSeconds, setLivePollSeconds] = useState(90);
  const [autoOpenCompanion, setAutoOpenCompanion] = useState(true);
  const [saving, setSaving] = useState(false);
  const [validating, setValidating] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [validation, setValidation] = useState<KeyValidationDto | null>(null);
  const [toast, setToast] = useState<string | null>(null);

  const loadSettings = async () => {
    try {
      const response = await settingsGet();
      setSettings(response);
      setRiotApiKey(response.riot_api_key ?? "");
      setLivePollSeconds(response.live_poll_seconds);
      setAutoOpenCompanion(response.auto_open_companion);
      setError(null);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to load settings.");
    }
  };

  useEffect(() => {
    loadSettings().catch(() => {
      // error already tracked in state
    });
  }, []);

  useEffect(() => {
    if (!toast) {
      return;
    }
    const timer = window.setTimeout(() => setToast(null), 2500);
    return () => window.clearTimeout(timer);
  }, [toast]);

  const handleSave = async () => {
    setSaving(true);
    setError(null);

    try {
      const next = await settingsUpsert({
        riot_api_key: riotApiKey.trim(),
        live_poll_seconds: clampPollInterval(livePollSeconds),
        auto_open_companion: autoOpenCompanion,
        ui_language: "en",
        ui_theme: "dark-minimal",
      });
      setSettings(next);
      setLivePollSeconds(next.live_poll_seconds);
      setToast("Settings saved");
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to save settings.");
    } finally {
      setSaving(false);
    }
  };

  const handleValidate = async () => {
    setValidating(true);
    setError(null);

    try {
      const result = await settingsValidateRiotKey(riotApiKey);
      setValidation(result);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to validate key.");
    } finally {
      setValidating(false);
    }
  };

  return (
    <section className="page">
      <header className="page-header">
        <div>
          <h2>Settings</h2>
          <p className="subtitle">Riot API key and live polling preferences.</p>
        </div>
      </header>

      {error ? <div className="error-banner">{error}</div> : null}
      {toast ? <div className="toast-banner">{toast}</div> : null}

      <article className="panel">
        <h3>Riot API</h3>
        <label className="field">
          <span>Developer API Key</span>
          <div className="inline-field">
            <input
              type={showKey ? "text" : "password"}
              value={riotApiKey}
              onChange={(event) => {
                setRiotApiKey(event.target.value);
                setValidation(null);
              }}
              placeholder="RGAPI-..."
            />
            <button className="icon-button" type="button" onClick={() => setShowKey((current) => !current)}>
              {showKey ? "Hide" : "Show"}
            </button>
          </div>
        </label>

        <div className="actions-row">
          <button className="ghost-button" type="button" onClick={handleValidate} disabled={validating}>
            {validating ? "Validating..." : "Validate key"}
          </button>
          <button className="primary-button" type="button" onClick={handleSave} disabled={saving}>
            {saving ? "Saving..." : "Save settings"}
          </button>
        </div>

        {validation ? (
          <div className={`status-inline status-${validation.status}`}>
            <strong>{validation.status.toUpperCase()}</strong>: {validation.message}
          </div>
        ) : null}

        <p className="muted">Last update: {formatDateTime(settings?.updated_at ?? null)}</p>
      </article>

      <article className="panel">
        <h3>Live Tracking</h3>
        <label className="field">
          <span>Polling interval (seconds)</span>
          <input
            type="number"
            min={15}
            max={300}
            value={livePollSeconds}
            onChange={(event) => setLivePollSeconds(Number(event.target.value))}
          />
          <small className="muted">Range: 15 to 300 seconds.</small>
        </label>

        <label className="checkbox-field">
          <input
            type="checkbox"
            checked={autoOpenCompanion}
            onChange={(event) => setAutoOpenCompanion(event.target.checked)}
          />
          Auto open companion on app launch
        </label>

        <div className="actions-row">
          <button className="ghost-button" onClick={() => companionShow()}>Open companion</button>
          <button className="ghost-button" onClick={() => companionHide()}>Hide companion</button>
          <button className="ghost-button" onClick={() => devtoolsOpen("main")}>Open DevTools</button>
        </div>
      </article>

      <article className="panel subtle-panel">
        <h3>Locked Scope</h3>
        <p className="muted">Region: EUW1 / EUROPE</p>
        <p className="muted">Queue displayed on cards: Ranked Solo/Duo</p>
        <p className="muted">Storage: Local SQLite</p>
      </article>
    </section>
  );
}

import { useMemo, useState } from "react";
import { useNavigate } from "react-router-dom";
import { accountsCreate } from "../lib/api";

interface FormState {
  display_name: string;
  login_username: string;
  login_password: string;
  riot_game_name: string;
  riot_tag_line: string;
}

const initialState: FormState = {
  display_name: "",
  login_username: "",
  login_password: "",
  riot_game_name: "",
  riot_tag_line: "",
};

export function AddAccountPage() {
  const navigate = useNavigate();
  const [form, setForm] = useState<FormState>(initialState);
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const canSubmit = useMemo(
    () =>
      Boolean(
        form.login_username.trim() &&
          form.login_password.trim() &&
          form.riot_game_name.trim() &&
          form.riot_tag_line.trim(),
      ),
    [form],
  );

  const handleSubmit = async (event: React.FormEvent) => {
    event.preventDefault();

    if (!canSubmit) {
      setError("Please fill all required fields.");
      return;
    }

    setSubmitting(true);
    setError(null);

    try {
      const account = await accountsCreate({
        display_name: form.display_name.trim() || null,
        login_username: form.login_username.trim(),
        login_password: form.login_password,
        riot_game_name: form.riot_game_name.trim(),
        riot_tag_line: form.riot_tag_line.trim(),
      });
      navigate(`/accounts/${account.id}`);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to create account.");
    } finally {
      setSubmitting(false);
    }
  };

  return (
    <section className="page">
      <header className="page-header">
        <div>
          <h2>Add Account</h2>
          <p className="subtitle">Create a local account card and sync Riot data.</p>
        </div>
      </header>

      <form className="panel form-panel" onSubmit={handleSubmit}>
        {error ? <div className="error-banner">{error}</div> : null}

        <label className="field">
          <span>Display name (optional)</span>
          <input
            value={form.display_name}
            onChange={(event) => setForm((current) => ({ ...current, display_name: event.target.value }))}
            placeholder="Main Smurf"
          />
        </label>

        <label className="field">
          <span>Login username *</span>
          <input
            required
            value={form.login_username}
            onChange={(event) => setForm((current) => ({ ...current, login_username: event.target.value }))}
          />
        </label>

        <label className="field">
          <span>Login password *</span>
          <input
            required
            type="password"
            value={form.login_password}
            onChange={(event) => setForm((current) => ({ ...current, login_password: event.target.value }))}
          />
        </label>

        <div className="split-grid two-columns">
          <label className="field">
            <span>Riot game name *</span>
            <input
              required
              value={form.riot_game_name}
              onChange={(event) => setForm((current) => ({ ...current, riot_game_name: event.target.value }))}
            />
          </label>

          <label className="field">
            <span>Tag line *</span>
            <input
              required
              value={form.riot_tag_line}
              onChange={(event) => setForm((current) => ({ ...current, riot_tag_line: event.target.value }))}
            />
          </label>
        </div>

        <button className="primary-button" type="submit" disabled={!canSubmit || submitting}>
          {submitting ? "Creating..." : "Create account"}
        </button>
      </form>
    </section>
  );
}

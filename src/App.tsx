import { FormEvent, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type Message = {
  id: number;
  text: string;
  is_deleted: boolean;
};

type DpiConfig = {
  enabled: boolean;
  flags: string;
};

function formatError(err: unknown): string {
  if (err instanceof Error) return err.message;
  return String(err);
}

export default function App() {
  const [msgs, setMsgs] = useState<Message[]>([]);
  const [draft, setDraft] = useState("");
  const [loading, setLoading] = useState(true);
  const [sending, setSending] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [ghostMode, setGhostMode] = useState(false);
  const [dpiConfig, setDpiConfig] = useState<DpiConfig>({
    enabled: false,
    flags: "--ip 127.0.0.1 --port 1080 -s 1 -o 1 -r 1+s",
  });
  const [themes, setThemes] = useState<string[]>([]);
  const [activeTheme, setActiveTheme] = useState("");

  useEffect(() => {
    let cancelled = false;

    async function loadInitialState() {
      try {
        const [messages, ghost, dpi, availableThemes] = await Promise.all([
          invoke<Message[]>("get_messages"),
          invoke<boolean>("get_ghost_mode"),
          invoke<DpiConfig>("get_dpi_config"),
          invoke<string[]>("list_themes"),
        ]);

        if (cancelled) return;
        setMsgs(messages);
        setGhostMode(ghost);
        setDpiConfig(dpi);
        setThemes(availableThemes);
      } catch (err) {
        if (!cancelled) {
          setError(`Failed to load state: ${formatError(err)}`);
        }
      } finally {
        if (!cancelled) {
          setLoading(false);
        }
      }
    }

    loadInitialState();
    return () => {
      cancelled = true;
    };
  }, []);

  async function handleSend(e: FormEvent) {
    e.preventDefault();
    const text = draft.trim();
    if (!text || sending) return;

    setSending(true);
    setError(null);
    try {
      const created = await invoke<Message>("send_message", { msg: text });
      setMsgs((prev) => [...prev, created]);
      setDraft("");
    } catch (err) {
      setError(`Failed to send message: ${formatError(err)}`);
    } finally {
      setSending(false);
    }
  }

  async function handleDelete(id: number) {
    setError(null);
    try {
      const updated = await invoke<Message>("delete_message", { id });
      setMsgs((prev) => prev.map((m) => (m.id === updated.id ? updated : m)));
    } catch (err) {
      setError(`Failed to delete message: ${formatError(err)}`);
    }
  }

  async function handleToggleGhost() {
    setError(null);
    try {
      const next = await invoke<boolean>("set_ghost_mode", { mode: !ghostMode });
      setGhostMode(next);
    } catch (err) {
      setError(`Failed to toggle ghost mode: ${formatError(err)}`);
    }
  }

  async function handleToggleDpi() {
    setError(null);
    try {
      const next = await invoke<DpiConfig>("set_dpi_config", {
        config: { ...dpiConfig, enabled: !dpiConfig.enabled },
      });
      setDpiConfig(next);
    } catch (err) {
      setError(`Failed to update DPI config: ${formatError(err)}`);
    }
  }

  async function handleSaveDpiFlags() {
    setError(null);
    try {
      const next = await invoke<DpiConfig>("set_dpi_config", {
        config: dpiConfig,
      });
      setDpiConfig(next);
    } catch (err) {
      setError(`Failed to save DPI flags: ${formatError(err)}`);
    }
  }

  async function handleThemeChange(name: string) {
    setActiveTheme(name);
    setError(null);

    const existing = document.getElementById("nanogram-theme");
    if (!name) {
      existing?.remove();
      return;
    }

    try {
      const css = await invoke<string>("read_theme", { name });
      const style = existing ?? document.createElement("style");
      style.id = "nanogram-theme";
      style.textContent = css;
      if (!existing) {
        document.head.appendChild(style);
      }
    } catch (err) {
      setError(`Failed to load theme: ${formatError(err)}`);
    }
  }

  return (
    <div className="app">
      <header className="topbar">
        <div className="brand">NanoGram</div>
        <div className="controls">
          <button
            type="button"
            className={`status-btn${ghostMode ? " active" : ""}`}
            onClick={handleToggleGhost}
          >
            Ghost: {ghostMode ? "ON" : "OFF"}
          </button>
          <button
            type="button"
            className={`status-btn${dpiConfig.enabled ? " active" : ""}`}
            onClick={handleToggleDpi}
          >
            ByeDPI: {dpiConfig.enabled ? "ON" : "OFF"}
          </button>
          {themes.length > 0 && (
            <select
              className="select"
              value={activeTheme}
              onChange={(e) => handleThemeChange(e.target.value)}
            >
              <option value="">Default theme</option>
              {themes.map((name) => (
                <option key={name} value={name}>
                  {name}
                </option>
              ))}
            </select>
          )}
        </div>
      </header>

      <div className="dpi-bar">
        <input
          className="input"
          value={dpiConfig.flags}
          onChange={(e) =>
            setDpiConfig((prev) => ({ ...prev, flags: e.target.value }))
          }
          placeholder="ByeDPI flags"
        />
        <button type="button" className="btn" onClick={handleSaveDpiFlags}>
          Save DPI flags
        </button>
      </div>

      {error && (
        <div className="error-banner" role="alert">
          <span>{error}</span>
          <button
            type="button"
            className="msg-action"
            onClick={() => setError(null)}
          >
            Dismiss
          </button>
        </div>
      )}

      <main className="messages">
        {loading ? (
          <div className="muted">Loading messages...</div>
        ) : msgs.length === 0 ? (
          <div className="muted">No messages yet.</div>
        ) : (
          msgs.map((m) => (
            <div key={m.id} className={`message${m.is_deleted ? " deleted" : ""}`}>
              <div className="message-body">
                <div className="message-meta">
                  <span>#{m.id}</span>
                  {m.is_deleted && <span className="tag-deleted">deleted</span>}
                </div>
                <div className="message-text">{m.text}</div>
              </div>
              {!m.is_deleted && (
                <button
                  type="button"
                  className="msg-action"
                  onClick={() => handleDelete(m.id)}
                >
                  Delete
                </button>
              )}
            </div>
          ))
        )}
      </main>

      <form className="composer" onSubmit={handleSend}>
        <input
          className="input"
          value={draft}
          onChange={(e) => setDraft(e.target.value)}
          placeholder="Write a message..."
        />
        <button
          type="submit"
          className="btn"
          disabled={sending || !draft.trim()}
        >
          {sending ? "Sending..." : "Send"}
        </button>
      </form>
    </div>
  );
}

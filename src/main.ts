import "./styles.css";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { AppSnapshot, CommandResult, Settings } from "./types";

type View = "today" | "settings";

const root = document.querySelector("#app")!;
let view: View = "today";
let snapshot: AppSnapshot | null = null;
let statusText = "";
let statusKind: "ok" | "error" | "" = "";

async function loadSnapshot() {
  snapshot = await invoke<AppSnapshot>("get_snapshot");
  render();
}

function setStatus(message: string, kind: "ok" | "error" | "" = "") {
  statusText = message;
  statusKind = kind;
  const el = document.querySelector(".status");
  if (el) {
    el.textContent = message;
    el.className = `status ${kind}`.trim();
  }
}

function render() {
  const s = snapshot;
  root.innerHTML = `
    <div class="shell">
      <div class="topbar">
        <button data-nav="today" class="${view === "today" ? "active" : ""}">Bugün</button>
        <button data-nav="settings" class="${view === "settings" ? "active" : ""}">Ayarlar</button>
        <button data-action="hide" class="ghost">Tepsiye Gizle</button>
      </div>
      <div class="panel">
        ${view === "today" ? renderToday(s) : renderSettings(s)}
        <div class="status ${statusKind}">${statusText}</div>
      </div>
    </div>
  `;

  root.querySelectorAll("[data-nav]").forEach((btn) => {
    btn.addEventListener("click", () => {
      view = (btn.getAttribute("data-nav") as View) || "today";
      render();
    });
  });

  root.querySelector('[data-action="hide"]')?.addEventListener("click", async () => {
    await invoke("hide_to_tray");
  });

  if (view === "today") {
    root.querySelector('[data-action="refresh"]')?.addEventListener("click", onRefresh);
  }

  if (view === "settings") {
    root.querySelector("#settings-form")?.addEventListener("submit", onSaveSettings);
    root.querySelector('[data-action="refresh"]')?.addEventListener("click", onRefresh);
    root.querySelector('[data-action="open-data"]')?.addEventListener("click", async () => {
      const result = await invoke<CommandResult>("open_data_folder");
      setStatus(result.message, result.ok ? "ok" : "error");
    });
    root.querySelector('[data-action="test-notification"]')?.addEventListener("click", onTestNotification);
  }
}

function renderToday(s: AppSnapshot | null): string {
  if (!s?.today) {
    return `
      <h1 class="brand">Sakarya Ezan Hatırlatıcı</h1>
      <p class="subtitle">Bugünün ezan saatleri henüz yok.</p>
      <p class="hint">İnternet bağlantısı varsa güncellemeyi dene.</p>
      <div class="actions">
        <button class="primary" data-action="refresh">Ezan Saatlerini Güncelle</button>
      </div>
    `;
  }

  const rows = s.today.times
    .map(
      (row) => `
      <li class="${row.enabled ? "" : "disabled"}">
        <span>${row.name}</span>
        <strong>${row.time}</strong>
      </li>`
    )
    .join("");

  return `
    <h1 class="brand">Sakarya Ezan Hatırlatıcı</h1>
    <p class="subtitle">Bugünün Ezan Saatleri</p>
    <p class="meta">${s.today.date_label}</p>
    <ul class="prayer-list">${rows}</ul>
    <p class="meta">${s.today.last_update_label}</p>
    ${s.today.next_prayer_label ? `<p class="meta">${s.today.next_prayer_label}</p>` : ""}
    <div class="actions">
      <button class="primary" data-action="refresh">Ezan Saatlerini Güncelle</button>
    </div>
  `;
}

function renderSettings(s: AppSnapshot | null): string {
  const settings = s?.settings;
  if (!settings) {
    return `<p class="hint">Ayarlar yükleniyor…</p>`;
  }

  const p = settings.prayer_notifications;
  return `
    <h1 class="brand">Ayarlar</h1>
    <form id="settings-form">
      <div class="section">
        <h2>Konum</h2>
        <div class="field">
          <label>İl</label>
          <input value="${settings.city}" disabled />
        </div>
        <div class="field">
          <label>İlçe</label>
          <input value="${settings.district}" disabled />
        </div>
      </div>

      <div class="section">
        <h2>Bildirimler</h2>
        <label class="toggle-row">
          <span>Ezan bildirimleri</span>
          <input type="checkbox" name="notifications_enabled" ${settings.notifications_enabled ? "checked" : ""} />
        </label>
        <div class="field">
          <label>Kaç dakika önce</label>
          <select name="lead_minutes">
            <option value="5" ${settings.lead_minutes === 5 ? "selected" : ""}>5 dakika önce</option>
            <option value="10" ${settings.lead_minutes === 10 ? "selected" : ""}>10 dakika önce</option>
            <option value="15" ${settings.lead_minutes === 15 ? "selected" : ""}>15 dakika önce</option>
          </select>
        </div>
        ${toggle("İmsak", "imsak", p.imsak)}
        ${toggle("Güneş", "gunes", p.gunes)}
        ${toggle("Öğle", "ogle", p.ogle)}
        ${toggle("İkindi", "ikindi", p.ikindi)}
        ${toggle("Akşam", "aksam", p.aksam)}
        ${toggle("Yatsı", "yatsi", p.yatsi)}
      </div>

      <div class="section">
        <h2>Otomatik Ses Kısma</h2>
        <label class="toggle-row">
          <span>Bildirimde sistem sesini kıs</span>
          <input type="checkbox" name="volume_auto_enabled" ${settings.volume_auto_enabled ? "checked" : ""} />
        </label>
        <div class="field">
          <label>Hedef ses seviyesi (%)</label>
          <input type="number" min="0" max="100" name="volume_target_percent" value="${settings.volume_target_percent}" />
        </div>
        <div class="field">
          <label>Vakit sonrası geri yükleme (dakika)</label>
          <input type="number" min="1" max="180" name="volume_restore_minutes" value="${settings.volume_restore_minutes}" />
        </div>
        <p class="hint">Çalan şarkı dinlenmez; yalnızca sistem sesi kısılır ve sonra geri yüklenir.</p>
      </div>

      <div class="section">
        <h2>Sistem</h2>
        <label class="toggle-row">
          <span>Windows ile Başlat</span>
          <input type="checkbox" name="start_with_windows" ${settings.start_with_windows ? "checked" : ""} />
        </label>
        <p class="meta">Son güncelleme bilgisi Bugün ekranında görünür.</p>
        <p class="hint">Veri klasörü: ${s?.data_dir ?? ""}</p>
      </div>

      <div class="section">
        <h2>Geliştirici</h2>
        <p class="hint">Gerçek ezan vaktini beklemeden bildirim (ve açıksa ses kısma) dener.</p>
        <div class="actions">
          <button type="button" data-action="test-notification">Test Bildirimi Gönder</button>
        </div>
      </div>

      <div class="actions">
        <button class="primary" type="submit">Kaydet</button>
        <button type="button" data-action="refresh">Ezan Saatlerini Güncelle</button>
        <button type="button" data-action="open-data">Veri Klasörünü Aç</button>
      </div>
    </form>
  `;
}

function toggle(label: string, name: string, checked: boolean): string {
  return `
    <label class="toggle-row">
      <span>${label}</span>
      <input type="checkbox" name="${name}" ${checked ? "checked" : ""} />
    </label>
  `;
}

async function onRefresh() {
  setStatus("Güncelleniyor…");
  try {
    const result = await invoke<CommandResult>("refresh_prayer_times");
    await loadSnapshot();
    setStatus(result.message, result.ok ? "ok" : "error");
  } catch (err) {
    setStatus(String(err), "error");
  }
}

async function onTestNotification() {
  setStatus("Test bildirimi gönderiliyor…");
  try {
    const result = await invoke<CommandResult>("test_notification");
    setStatus(result.message, result.ok ? "ok" : "error");
  } catch (err) {
    setStatus(String(err), "error");
  }
}

async function onSaveSettings(event: Event) {
  event.preventDefault();
  if (!snapshot) return;
  const form = event.target as HTMLFormElement;
  const data = new FormData(form);

  const next: Settings = {
    ...snapshot.settings,
    notifications_enabled: data.get("notifications_enabled") === "on",
    lead_minutes: Number(data.get("lead_minutes") || 5),
    prayer_notifications: {
      imsak: data.get("imsak") === "on",
      gunes: data.get("gunes") === "on",
      ogle: data.get("ogle") === "on",
      ikindi: data.get("ikindi") === "on",
      aksam: data.get("aksam") === "on",
      yatsi: data.get("yatsi") === "on",
    },
    start_with_windows: data.get("start_with_windows") === "on",
    volume_auto_enabled: data.get("volume_auto_enabled") === "on",
    volume_target_percent: Number(data.get("volume_target_percent") || 20),
    volume_restore_minutes: Number(data.get("volume_restore_minutes") || 10),
    sent_notification_keys: snapshot.settings.sent_notification_keys,
  };

  try {
    const result = await invoke<CommandResult>("save_settings", { settings: next });
    await loadSnapshot();
    setStatus(result.message, result.ok ? "ok" : "error");
  } catch (err) {
    setStatus(String(err), "error");
  }
}

async function boot() {
  await loadSnapshot();
  await listen<AppSnapshot>("app://snapshot", (event) => {
    snapshot = event.payload;
    render();
  });
  await listen<string>("app://navigate", (event) => {
    view = event.payload === "settings" ? "settings" : "today";
    render();
  });
}

boot().catch((err) => {
  root.innerHTML = `<p class="status error">Arayüz yüklenemedi: ${String(err)}</p>`;
});

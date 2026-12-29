/* OpenTik Studio — painel local (JS sem dependências, sem build, com i18n). */
(() => {
  'use strict';

  // ---------------------------------------------------------------------------
  // Utilidades
  // ---------------------------------------------------------------------------
  const $ = (sel, root = document) => root.querySelector(sel);
  const $$ = (sel, root = document) => Array.from(root.querySelectorAll(sel));
  const esc = (value) => String(value ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
  const fmt = (value) => {
    const n = Number(value);
    if (!Number.isFinite(n)) return '0';
    try { return new Intl.NumberFormat(state.lang || 'en').format(n); } catch { return String(n); }
  };
  const fmtTime = (ms) => {
    const total = Math.max(0, Math.floor((Number(ms) || 0) / 1000));
    return `${Math.floor(total / 60)}:${String(total % 60).padStart(2, '0')}`;
  };
  const clock = (ts) => {
    if (!ts) return '';
    try { return new Date(ts).toLocaleTimeString(state.lang || undefined, { hour12: false }); } catch { return ''; }
  };
  const emptyHTML = (title, text) => `<div class="empty"><strong>${esc(title)}</strong>${esc(text)}</div>`;

  // ---------------------------------------------------------------------------
  // Ícones
  // ---------------------------------------------------------------------------
  const S = 'viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"';
  const F = 'viewBox="0 0 24 24" fill="currentColor"';
  const ICONS = {
    dashboard: `<svg ${S}><rect x="3" y="3" width="7" height="9" rx="1.6"/><rect x="14" y="3" width="7" height="5" rx="1.6"/><rect x="14" y="12" width="7" height="9" rx="1.6"/><rect x="3" y="16" width="7" height="5" rx="1.6"/></svg>`,
    events: `<svg ${S}><path d="M3 12h4l3-8 4 16 3-8h4"/></svg>`,
    rules: `<svg ${S}><circle cx="6" cy="6" r="2.5"/><circle cx="18" cy="18" r="2.5"/><path d="M8.3 7.5c2.3 1 3 3.3 4.6 4.7 1.4 1.2 3 .8 3.2 3.2"/></svg>`,
    simulator: `<svg ${S}><path d="M7 5.5v13l11-6.5-11-6.5Z"/></svg>`,
    gifts: `<svg ${S}><rect x="3" y="8" width="18" height="4" rx="1"/><path d="M5 12v8h14v-8M12 8v12M12 8c-1.5-4-6-4-6-1.5S9 8 12 8Zm0 0c1.5-4 6-4 6-1.5S15 8 12 8Z"/></svg>`,
    viewers: `<svg ${S}><circle cx="9" cy="8" r="3.2"/><path d="M3 20c0-3.3 2.7-5.5 6-5.5s6 2.2 6 5.5"/><path d="M16 5.2a3 3 0 0 1 0 5.6M18 14.8c2 .8 3.3 2.6 3.3 5.2"/></svg>`,
    music: `<svg ${S}><path d="M9 18V5l11-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="17" cy="16" r="3"/></svg>`,
    settings: `<svg ${S}><path d="M4 7h10M18 7h2M4 17h2M10 17h10"/><circle cx="16" cy="7" r="2"/><circle cx="8" cy="17" r="2"/></svg>`,
    copy: `<svg ${S}><rect x="9" y="9" width="11" height="11" rx="2"/><path d="M5 15V6a2 2 0 0 1 2-2h9"/></svg>`,
    plus: `<svg ${S}><path d="M12 5v14M5 12h14"/></svg>`,
    trash: `<svg ${S}><path d="M4 7h16M10 11v6M14 11v6M6 7l1 13h10l1-13M9 7V4h6v3"/></svg>`,
    edit: `<svg ${S}><path d="M4 20h4l10.5-10.5a2.1 2.1 0 0 0-3-3L5 17v3Z"/><path d="M13.5 7.5l3 3"/></svg>`,
    x: `<svg ${S}><path d="M6 6l12 12M18 6L6 18"/></svg>`,
    check: `<svg ${S}><path d="M5 12.5l4.5 4.5L19 7"/></svg>`,
    search: `<svg ${S}><circle cx="11" cy="11" r="6.5"/><path d="M20 20l-4.2-4.2"/></svg>`,
    play: `<svg ${F}><path d="M8 5.5v13l11-6.5-11-6.5Z"/></svg>`,
    pause: `<svg ${F}><rect x="6" y="5" width="4" height="14" rx="1"/><rect x="14" y="5" width="4" height="14" rx="1"/></svg>`,
    prev: `<svg ${F}><path d="M6 5h2v14H6zM19 5.5v13L9 12l10-6.5Z"/></svg>`,
    next: `<svg ${F}><path d="M16 5h2v14h-2zM5 5.5v13L15 12 5 5.5Z"/></svg>`,
    stop: `<svg ${F}><rect x="6" y="6" width="12" height="12" rx="2"/></svg>`,
    volume: `<svg ${S}><path d="M4 10v4h4l5 4V6l-5 4H4Z"/><path d="M16 9.5a4 4 0 0 1 0 5M18.5 7a7.5 7.5 0 0 1 0 10"/></svg>`,
    upload: `<svg ${S}><path d="M12 16V4M7.5 8.5L12 4l4.5 4.5M4 16v3a1 1 0 0 0 1 1h14a1 1 0 0 0 1-1v-3"/></svg>`,
    plug: `<svg ${S}><path d="M9 3v5M15 3v5M6 8h12v3a6 6 0 0 1-12 0V8ZM12 17v4"/></svg>`,
    gift: `<svg ${S}><rect x="3" y="8" width="18" height="4" rx="1"/><path d="M5 12v8h14v-8M12 8v12"/></svg>`,
    refresh: `<svg ${S}><path d="M20 11a8 8 0 1 0-2.3 6.3"/><path d="M20 4v7h-7"/></svg>`,
  };
  const icon = (name) => ICONS[name] || '';

  // ---------------------------------------------------------------------------
  // Metadados
  // ---------------------------------------------------------------------------
  const PAGES = [
    { id: 'dashboard', icon: 'dashboard' },
    { id: 'events', icon: 'events' },
    { id: 'rules', icon: 'rules' },
    { id: 'simulator', icon: 'simulator' },
    { id: 'gifts', icon: 'gifts' },
    { id: 'viewers', icon: 'viewers' },
    { id: 'music', icon: 'music' },
    { id: 'settings', icon: 'settings' },
  ];
  const PROVIDER_IDS = ['tiktok', 'simulator', 'relay'];
  const TRIGGER_ICONS = { gift: '🎁', chat: '💬', like: '❤️', follow: '👤', share: '↗', subscribe: '⭐', join: '👋' };
  const ACTION_IDS = ['spawn', 'damage', 'heal', 'give_coins', 'command', 'overlay', 'sound', 'chat_reply', 'custom'];
  const EVENT_FILTERS = ['all', 'gift', 'chat', 'like', 'follow', 'share', 'subscribe', 'join', 'viewer_count', 'action', 'system'];
  const GIFT_EMOJI = {
    rose: '🌹', doughnut: '🍩', donut: '🍩', lion: '🦁', galaxy: '🌌', "galaxy's bestest": '✨',
    'galaxy globe': '🌍', tiktok: '🎵', 'ice cream cone': '🍦', confetti: '🎉', hearts: '💖',
    'my first rose': '🌹', 'rosa nebula': '🌺', diamond: '💎', 'party laser': '🔦', 'custom star': '⭐',
  };
  const giftEmoji = (name) => GIFT_EMOJI[String(name || '').toLowerCase().trim()] || '🎁';
  const pickSimUser = () => ['DragonSlayer', 'Nova99', 'ShadowKnight', 'Hela', 'LunaDev', 'PixelFox'][Math.floor(Math.random() * 6)];
  const currentSimUser = () => ($('#sim-user')?.value.trim()) || 'sim_player';
  const GIFT_CHOICES = [['Rose', '🌹'], ['Doughnut', '🍩'], ['Lion', '🦁'], ['Galaxy', '🌌']];

  // ---------------------------------------------------------------------------
  // Estado
  // ---------------------------------------------------------------------------
  const state = {
    page: 'dashboard',
    status: null, rules: [], events: [], gifts: [], viewers: [], music: null, config: null,
    locale: {}, lang: 'en', languages: [], localeReady: false,
    ws: null, wsConnected: false, wsRetry: 0,
    uiProvider: 'tiktok', uiChannel: '', uiRoom: '', uiSimUser: 'sim_player',
    initialApplied: false,
    eventsPaused: false, newWhilePaused: 0, eventFilter: 'all', eventSearch: '',
    editingRuleId: null, ruleDraft: null,
    viewState: { giftsQuery: '', viewersQuery: '' },
  };
  let tickCount = 0;

  // ---------------------------------------------------------------------------
  // i18n
  // ---------------------------------------------------------------------------
  function t(key, vars, fallback) {
    let template = state.locale[key];
    if (template == null) return fallback != null ? fallback : key;
    if (vars) {
      template = String(template).replace(/\{(\w+)\}/g, (match, name) => (Object.prototype.hasOwnProperty.call(vars, name) ? String(vars[name]) : match));
    }
    return String(template);
  }

  function plural(prefix, n) {
    return t(`${prefix}_${n === 1 ? 'one' : 'other'}`, { n: fmt(n) });
  }

  const brandName = () => (state.config && state.config.brand_name && state.config.brand_name.trim()) || 'OpenTik';

  function applyStaticI18n() {
    $$('[data-i18n]').forEach((el) => { el.textContent = t(el.dataset.i18n); });
    $$('[data-i18n-title]').forEach((el) => { el.title = t(el.dataset.i18nTitle); });
    $$('[data-i18n-placeholder]').forEach((el) => { el.placeholder = t(el.dataset.i18nPlaceholder); });
    document.documentElement.lang = state.lang || 'en';
    document.documentElement.dir = state.locale['_meta.dir'] === 'rtl' ? 'rtl' : 'ltr';
    const langSel = $('#lang-select');
    if (langSel) {
      langSel.setAttribute('aria-label', t('top.language'));
      langSel.title = t('top.language');
    }
  }

  function applyBranding() {
    const name = brandName();
    const tagline = (state.config && state.config.brand_tagline && state.config.brand_tagline.trim()) || 'Live Interaction Engine';
    const brand = $('#brand-name'); if (brand) brand.textContent = name;
    const tag = $('#brand-tagline'); if (tag) tag.textContent = tagline;
    const brandLink = $('.brand'); if (brandLink) brandLink.setAttribute('aria-label', `${name} Studio`);
    if (state.localeReady) updatePageTitle();
  }

  function populateLanguageSelect() {
    const sel = $('#lang-select');
    if (!sel) return;
    const langs = state.languages.length ? state.languages : [{ code: state.lang, label: state.lang, builtin: true }];
    sel.innerHTML = langs.map((l) => `<option value="${esc(l.code)}" ${l.code === state.lang ? 'selected' : ''}>${esc(l.label)}${l.builtin ? '' : ' ✦'}</option>`).join('');
    sel.hidden = false;
  }

  async function loadLocale(code, opts = {}) {
    const render = opts.render !== false;
    let merged, list;
    try {
      [merged, list] = await Promise.all([api(`/i18n/${encodeURIComponent(code)}`), api('/i18n')]);
    } catch (err) {
      if (code !== 'en') return loadLocale('en', opts);
      throw err;
    }
    const languages = (list && list.languages) || [];
    const exists = languages.some((l) => l.code === code);
    state.locale = merged || {};
    state.lang = exists ? code : 'en';
    state.languages = languages;
    state.localeReady = true;
    applyStaticI18n();
    applyBranding();
    populateLanguageSelect();
    if (render) {
      closeModal();
      renderNav();
      renderPage();
    }
    return state.lang;
  }

  async function changeLanguage(code) {
    if (!state.config || code === state.lang) return;
    const sel = $('#lang-select');
    try {
      const saved = await api('/config', { method: 'PUT', body: JSON.stringify({ ...state.config, language: code }) });
      state.config = saved;
      await loadLocale(saved.language, { render: true });
      updateSidebar();
      updateConnPill();
      toast(t('settings.language_saved'), 'success');
    } catch (err) {
      toast(err.message, 'error');
      if (sel) sel.value = state.lang;
    }
  }

  // ---------------------------------------------------------------------------
  // API / WebSocket
  // ---------------------------------------------------------------------------
  async function api(path, options = {}) {
    const headers = { ...(options.headers || {}) };
    if (options.body && !(options.body instanceof FormData) && !headers['Content-Type']) headers['Content-Type'] = 'application/json';
    const res = await fetch(`/api/v1${path}`, { ...options, headers });
    let data = null;
    try { data = await res.json(); } catch { /* resposta vazia */ }
    if (!res.ok) throw new Error((data && data.error) || `HTTP ${res.status}`);
    return data;
  }

  function connectWS() {
    if (state.ws && (state.ws.readyState === 0 || state.ws.readyState === 1)) return;
    const proto = location.protocol === 'https:' ? 'wss' : 'ws';
    let ws;
    try { ws = new WebSocket(`${proto}://${location.host}/ws`); } catch { return; }
    state.ws = ws;
    ws.onopen = () => { state.wsConnected = true; state.wsRetry = 0; if (state.localeReady) renderWsIndicator(); };
    ws.onmessage = (ev) => {
      let msg; try { msg = JSON.parse(ev.data); } catch { return; }
      handleServerMessage(msg);
    };
    ws.onclose = () => {
      state.wsConnected = false;
      if (state.localeReady) renderWsIndicator();
      if (state.ws === ws) {
        state.ws = null;
        const delay = Math.min(800 * Math.pow(1.6, state.wsRetry++), 8000);
        setTimeout(connectWS, delay);
      }
    };
    ws.onerror = () => { /* onclose cuida da reconexão */ };
  }

  function handleServerMessage(msg) {
    if (!msg || !msg.type) return;
    const data = msg.data;
    switch (msg.type) {
      case 'hello':
        if (data.status) applyStatus(data.status);
        if (Array.isArray(data.rules)) {
          state.rules = data.rules;
          if (state.localeReady && state.page === 'rules' && !state.editingRuleId) renderRulesList();
        }
        if (data.music) {
          state.music = data.music;
          if (state.localeReady && state.page === 'music') updateMusicUI();
        }
        applyInitialConnection();
        break;
      case 'event': handleIncomingEvent(data); break;
      case 'status': applyStatus(data); break;
      case 'rules':
        if (Array.isArray(data)) {
          state.rules = data;
          if (state.localeReady && state.page === 'rules' && !state.editingRuleId) renderRulesList();
        }
        break;
      case 'music':
        state.music = data;
        if (state.localeReady && state.page === 'music') updateMusicUI();
        break;
      case 'ack':
        if (data && data.ok === false && data.command !== 'lagged') toast(t('ws.sim_error', { command: data.command || 'error', error: data.error || 'failed' }), 'error');
        break;
      case 'pong': break;
      default: break;
    }
  }

  function applyStatus(st) {
    if (!st) return;
    state.status = st;
    if (!state.localeReady) return;
    updateSidebar();
    updateConnUI();
    updateStatCards();
    updateConnPill();
  }

  function applyInitialConnection() {
    if (state.initialApplied) return;
    const c = state.status && state.status.connection;
    if (c && c.provider) {
      state.uiProvider = PROVIDER_IDS.includes(c.provider) ? c.provider : 'tiktok';
      if (c.state !== 'disconnected' && c.channel && c.provider !== 'simulator') state.uiChannel = c.channel;
    }
    state.initialApplied = true;
  }

  // ---------------------------------------------------------------------------
  // Chrome (sidebar, topbar)
  // ---------------------------------------------------------------------------
  function currentPageMeta() {
    return PAGES.find((p) => p.id === state.page) || PAGES[0];
  }

  function updatePageTitle() {
    if (!state.localeReady) return;
    const meta = currentPageMeta();
    const label = t(`nav.${meta.id}`);
    const title = $('#page-title'); if (title) title.textContent = label;
    const sub = $('#page-subtitle'); if (sub) sub.textContent = t(`page.${meta.id}.sub`);
    document.title = `${label} · ${brandName()}`;
  }

  function renderNav() {
    if (!state.localeReady) return;
    $('#nav').innerHTML = PAGES.map((p) => `<a class="nav-item ${p.id === state.page ? 'active' : ''}" href="#/${p.id}" data-page="${p.id}">${icon(p.icon)}<span>${esc(t(`nav.${p.id}`))}</span></a>`).join('');
    updatePageTitle();
  }

  function updateSidebar() {
    if (!state.localeReady) return;
    const srv = state.status && state.status.server;
    if (srv) {
      const ws = $('#side-ws'); if (ws) ws.textContent = srv.ws_url;
      const ver = $('#side-version'); if (ver) ver.textContent = t('side.version', { version: srv.version });
    }
    renderWsIndicator();
  }

  function renderWsIndicator() {
    if (!state.localeReady) return;
    const dot = $('#ws-dot'), label = $('#ws-label'), led = $('#side-led');
    if (dot) dot.className = `dot ${state.wsConnected ? 'on' : 'off'}`;
    if (label) label.textContent = state.wsConnected ? t('side.live') : t('side.connecting');
    if (led) led.className = `mini-led ${state.wsConnected ? 'on' : ''}`;
  }

  function connStateLabel(c) {
    const key = c && c.state ? c.state : 'disconnected';
    return t(`conn.state.${key}`, null, t('conn.state.disconnected'));
  }

  function connInfo(c) {
    if (!c || c.state === 'disconnected') return { cls: '', label: connStateLabel(c) };
    if (c.state === 'connected') return { cls: 'on', label: connStateLabel(c) };
    if (c.state === 'connecting' || c.state === 'reconnecting') return { cls: 'warn', label: connStateLabel(c) };
    if (c.state === 'error') return { cls: 'err', label: connStateLabel(c) };
    return { cls: '', label: connStateLabel(c) };
  }

  function updateConnPill() {
    if (!state.localeReady) return;
    const pill = $('#conn-pill'), text = $('#conn-pill-text');
    if (!pill || !text) return;
    const c = state.status && state.status.connection;
    const info = connInfo(c);
    pill.className = `conn-pill ${info.cls}`;
    const p = c && PROVIDER_IDS.includes(c.provider) ? t(`provider.${c.provider}.label`) : '';
    text.textContent = c && c.provider && c.state !== 'disconnected' ? `${info.label}${p ? ` · ${p}` : ''}` : info.label;
  }

  function updateConnUI() {
    if (!state.localeReady) return;
    const c = (state.status && state.status.connection) || { state: 'disconnected', provider: '', channel: '', room_id: '', reconnects: 0, error: null };
    const info = connInfo(c);
    const active = ['connecting', 'connected', 'reconnecting'].includes(c.state);

    const badge = $('#conn-badge');
    if (badge) {
      badge.className = `conn-badge ${info.cls}`;
      const dot = badge.querySelector('.dot');
      if (dot) dot.className = `dot ${info.cls === 'on' ? 'on' : ''}`;
      const txt = $('#conn-badge-text'); if (txt) txt.textContent = info.label;
    }
    const btn = $('#conn-btn'), btnText = $('#conn-btn-text');
    if (btn && btnText) {
      btnText.textContent = active ? (c.state === 'connecting' ? t('conn.cancel') : t('conn.disconnect')) : t('conn.connect');
      btn.className = `btn ${active ? 'danger' : 'primary'}`;
      const svg = btn.querySelector('svg');
      if (svg) svg.outerHTML = icon(active ? 'x' : 'plug');
    }
    const err = $('#conn-error');
    if (err) {
      if (c.error) { err.hidden = false; err.textContent = c.error; } else { err.hidden = true; err.textContent = ''; }
    }
    const meta = $('#conn-meta');
    if (meta) {
      if (!c.provider || c.state === 'disconnected') {
        meta.innerHTML = `<div class="meta-item"><span class="meta-label">${esc(t('conn.meta_status'))}</span><span class="meta-value">${esc(t('conn.meta_waiting'))}</span></div><div class="meta-item"><span class="meta-label">${esc(t('conn.meta_tip'))}</span><span class="meta-value">${esc(t('conn.meta_tip_value'))}</span></div>`;
      } else {
        const since = c.since ? clock(c.since) : '—';
        const providerLabel = PROVIDER_IDS.includes(c.provider) ? t(`provider.${c.provider}.label`) : c.provider;
        meta.innerHTML = `
          <div class="meta-item"><span class="meta-label">${esc(t('conn.meta_provider'))}</span><span class="meta-value">${esc(providerLabel)}</span></div>
          <div class="meta-item"><span class="meta-label">${esc(t('conn.meta_channel'))}</span><span class="meta-value">${esc(c.channel || '—')}</span></div>
          <div class="meta-item"><span class="meta-label">${esc(t('conn.meta_room'))}</span><span class="meta-value">${esc(c.room_id || '—')}</span></div>
          <div class="meta-item"><span class="meta-label">${esc(t('conn.meta_since'))}</span><span class="meta-value">${esc(since)}</span></div>
          <div class="meta-item"><span class="meta-label">${esc(t('conn.meta_reconnects'))}</span><span class="meta-value">${fmt(c.reconnects || 0)}</span></div>`;
      }
    }
    updateConnNote();
  }

  function updateConnNote() {
    const note = $('#conn-provider-note');
    if (!note || !state.localeReady) return;
    note.textContent = t(`provider.note.${state.uiProvider}`, null, '');
  }

  function selectProvider(provider) {
    if (!PROVIDER_IDS.includes(provider)) return;
    state.uiProvider = provider;
    $$('.seg-btn').forEach((b) => b.classList.toggle('active', b.dataset.provider === provider));
    const label = $('#conn-channel-label'), input = $('#conn-channel'), roomWrap = $('#conn-room-wrap');
    if (label) label.textContent = t(`provider.${provider}.channel_label`);
    if (input) input.placeholder = t(`provider.${provider}.placeholder`);
    if (roomWrap) roomWrap.hidden = provider !== 'tiktok';
    updateConnNote();
  }

  async function connectOrDisconnect() {
    const c = state.status && state.status.connection;
    const active = c && ['connecting', 'connected', 'reconnecting'].includes(c.state);
    if (active) {
      try {
        await api('/disconnect', { method: 'POST' });
        toast(t('conn.toast_disconnected'), 'success');
      } catch (err) { toast(err.message, 'error'); }
      return;
    }
    const provider = state.uiProvider;
    let channel = (state.uiChannel || '').trim();
    if (provider === 'simulator') channel = 'simulator';
    if (!channel) { toast(provider === 'relay' ? t('conn.err_relay_url') : t('conn.err_channel'), 'error'); return; }
    const payload = { provider, channel };
    if (provider === 'tiktok' && state.uiRoom.trim()) payload.room_id = state.uiRoom.trim();
    try {
      const res = await api('/connect', { method: 'POST', body: JSON.stringify(payload) });
      if (state.status) state.status.connection = res;
      updateConnUI(); updateConnPill();
      toast(provider === 'simulator' ? t('conn.toast_sim_enabled') : t('conn.toast_connect_started'), 'success');
    } catch (err) {
      const errEl = $('#conn-error');
      if (errEl) { errEl.hidden = false; errEl.textContent = err.message; }
      toast(err.message, 'error');
    }
  }

  // ---------------------------------------------------------------------------
  // Eventos
  // ---------------------------------------------------------------------------
  const actionLabel = (id) => t(`rules.action.${id}`, null, id);

  function eventInfo(e) {
    const rawUser = e.display_name || e.username || t('evt.no_user');
    const user = `<b>${esc(rawUser)}</b>`;
    const handle = esc(e.username ? `@${e.username}` : t('evt.no_user'));
    const source = e.source ? esc(t('evt.source_suffix', { source: e.source })) : '';
    switch (e.type) {
      case 'gift': {
        const qty = e.quantity ?? e.repeat_count ?? 1;
        const d = e.diamonds ?? 0;
        const completed = e.combo_completed !== false;
        const gift = `${giftEmoji(e.gift_name)} <b>${esc(e.gift_name || 'Gift')}</b>`;
        const title = t('evt.gift.title', { user, gift, qty: `<span class="qty">×${fmt(qty)}</span>` })
          + (completed ? '' : ` <span class="event-sub">${esc(t('evt.gift.combo'))}</span>`);
        return { cls: 'gift', icon: giftEmoji(e.gift_name), title, sub: t('evt.gift.sub', { handle, diamonds: fmt(d), total: fmt(d * qty), source }) };
      }
      case 'chat':
        return { cls: 'chat', icon: '💬', title: t('evt.chat.title', { user, message: `<span class="cmd">${esc(e.message || '')}</span>` }), sub: t('evt.chat.sub', { handle, source }) };
      case 'like':
        return { cls: 'like', icon: '❤️', title: t('evt.like.title', { user, count: `<span class="qty">+${fmt(e.count ?? 1)}</span>` }), sub: t('evt.like.sub', { handle, total: fmt(e.total_likes ?? 0), source }) };
      case 'follow':
        return { cls: 'follow', icon: '👤', title: t('evt.follow.title', { user }), sub: t('evt.follow.sub', { handle, source }) };
      case 'share':
        return { cls: 'share', icon: '↗', title: t('evt.share.title', { user }), sub: t('evt.share.sub', { handle, source }) };
      case 'subscribe':
        return { cls: 'subscribe', icon: '⭐', title: t('evt.subscribe.title', { user }), sub: t('evt.subscribe.sub', { handle, month: fmt(e.sub_month ?? 1), source }) };
      case 'join':
        return { cls: 'join', icon: '👋', title: t('evt.join.title', { user }), sub: t('evt.join.sub', { handle, source }) };
      case 'viewer_count':
        return { cls: 'viewer_count', icon: '👁', title: t('evt.viewer_count.title', { viewers: fmt(e.viewers ?? 0) }), sub: t('evt.viewer_count.sub', { total: fmt(e.total_viewers ?? e.viewers ?? 0), source }) };
      case 'action': {
        const label = `<b>${esc(actionLabel(e.action || 'custom'))}</b>`;
        const target = e.target ? ` <span class="cmd">${esc(e.target)}</span>` : '';
        const amount = e.amount != null && e.amount !== 0 ? ` <span class="qty">×${fmt(e.amount)}</span>` : '';
        const userPart = e.username ? esc(t('evt.by_user', { handle: `@${e.username}` })) : '';
        const textPart = e.text ? esc(` · ${e.text}`) : '';
        return {
          cls: 'action', icon: '⚡',
          title: t('evt.action.title', { label, target, amount }),
          sub: t('evt.action.sub', { rule: esc(e.rule_name || '—'), user: userPart, text: textPart }),
        };
      }
      case 'system':
        return { cls: 'system', icon: '🛰', title: t('evt.system.title', { detail: esc(e.detail || '') }), sub: t('evt.system.sub', { source: esc(e.source || 'api') }) };
      default:
        return { cls: 'system', icon: '•', title: `<b>${esc(e.type || 'event')}</b>`, sub: `${handle}${source}` };
    }
  }

  function eventRowHTML(e) {
    const info = eventInfo(e);
    return `<div class="event-row ${info.cls}" data-kind="${esc(e.type)}" data-event-id="${esc(e.id)}">
      <span class="event-ico">${info.icon}</span>
      <div class="event-main"><div class="event-line">${info.title}</div><div class="event-sub">${info.sub}</div></div>
      <time class="event-time">${esc(clock(e.timestamp))}</time>
    </div>`;
  }

  function handleIncomingEvent(e) {
    if (!e || !e.type) return;
    state.events.push(e);
    if (state.events.length > 500) state.events.splice(0, state.events.length - 500);
    if (!state.localeReady) return;

    if (state.page === 'dashboard') {
      if (!state.eventsPaused) {
        const feed = $('#dash-feed');
        if (feed) {
          const empty = feed.querySelector('.empty'); if (empty) empty.remove();
          feed.insertAdjacentHTML('afterbegin', eventRowHTML(e));
          while (feed.querySelectorAll('.event-row').length > 10) feed.lastElementChild.remove();
        }
      }
    } else if (state.page === 'events') {
      if (state.eventsPaused) {
        state.newWhilePaused++;
        updatePauseUI();
      } else if (eventMatchesFilter(e)) {
        const list = $('#events-list');
        if (list) {
          const empty = list.querySelector('.empty'); if (empty) empty.remove();
          list.insertAdjacentHTML('afterbegin', eventRowHTML(e));
          while (list.querySelectorAll('.event-row').length > 150) list.lastElementChild.remove();
        }
      }
    } else if (state.page === 'simulator') {
      if (e.source === 'simulator' || e.type === 'action' || e.type === 'system') {
        const log = $('#sim-log');
        if (log) {
          const empty = log.querySelector('.empty'); if (empty) empty.remove();
          log.insertAdjacentHTML('afterbegin', eventRowHTML(e));
          while (log.querySelectorAll('.event-row').length > 40) log.lastElementChild.remove();
        }
      }
    }
  }

  function eventMatchesFilter(e) {
    if (state.eventFilter !== 'all' && e.type !== state.eventFilter) return false;
    const q = state.eventSearch.trim().toLowerCase();
    if (!q) return true;
    const hay = [e.username, e.display_name, e.user_id, e.gift_name, e.message, e.target, e.rule_name, e.text, e.detail, e.action, e.type, e.source].filter(Boolean).join(' ').toLowerCase();
    return hay.includes(q);
  }

  // ---------------------------------------------------------------------------
  // Dashboard
  // ---------------------------------------------------------------------------
  function statCard(key, tone, ico) {
    const labelKey = key === 'actions_fired' ? 'actions' : key;
    return `<div class="stat-card tone-${tone}">
      <div class="stat-ico">${ico}</div>
      <div class="stat-label">${esc(t(`stats.${labelKey}`))}</div>
      <div class="stat-value" data-stat="${key}">0</div>
      <div class="stat-sub" data-stat-sub="${key}"></div>
    </div>`;
  }

  function renderDashboard() {
    const activeProv = state.uiProvider;
    const channelLabel = t(`provider.${activeProv}.channel_label`);
    const placeholder = t(`provider.${activeProv}.placeholder`);
    $('#view').innerHTML = `
      <div class="dash-grid">
        <section class="card conn-card">
          <div class="conn-head">
            <div>
              <span class="eyebrow">${esc(t('conn.kicker'))}</span>
              <h2>${esc(t('conn.title'))}</h2>
              <p>${esc(t('conn.desc'))}</p>
            </div>
            <span class="conn-badge" id="conn-badge"><span class="dot"></span><span id="conn-badge-text">${esc(t('conn.state.disconnected'))}</span></span>
          </div>
          <div class="seg" role="group" aria-label="${esc(t('conn.meta_provider'))}">
            ${PROVIDER_IDS.map((id) => `<button type="button" class="seg-btn ${activeProv === id ? 'active' : ''}" data-action="provider" data-provider="${id}"><span class="seg-dot"></span>${esc(t(`provider.${id}.label`))}</button>`).join('')}
          </div>
          <div class="conn-form">
            <div class="field full">
              <label for="conn-channel" id="conn-channel-label">${esc(channelLabel)}</label>
              <input class="input" id="conn-channel" value="${esc(state.uiChannel)}" placeholder="${esc(placeholder)}" autocomplete="off" spellcheck="false">
            </div>
            <div class="field ${activeProv === 'tiktok' ? '' : 'full'}" id="conn-room-wrap" ${activeProv === 'tiktok' ? '' : 'hidden'}>
              <label for="conn-room">${esc(t('conn.room_label'))}</label>
              <input class="input" id="conn-room" value="${esc(state.uiRoom)}" placeholder="${esc(t('conn.room_placeholder'))}" autocomplete="off" spellcheck="false">
            </div>
          </div>
          <div class="conn-actions">
            <button type="button" class="btn primary" id="conn-btn" data-action="connect">${icon('plug')} <span id="conn-btn-text">${esc(t('conn.connect'))}</span></button>
            <span class="conn-note" id="conn-provider-note" style="margin:0"></span>
          </div>
          <div class="conn-error" id="conn-error" hidden></div>
          <div class="conn-meta" id="conn-meta"></div>
        </section>

        <section class="card">
          <div class="card-head">
            <div><span class="eyebrow">${esc(t('api.kicker'))}</span><h3 class="card-title" style="margin-top:4px">${esc(t('api.title'))}</h3><p class="card-desc">${esc(t('api.desc'))}</p></div>
          </div>
          ${apiEndpointsHTML()}
          <p class="api-foot">${t('api.foot')}</p>
        </section>

        <section class="stats-grid">
          ${statCard('viewers', 'mint', '👥')}
          ${statCard('events_per_minute', 'pink', '⚡')}
          ${statCard('gifts', 'amber', '🎁')}
          ${statCard('diamonds', 'violet', '💎')}
          ${statCard('likes', 'pink', '❤️')}
          ${statCard('follows', 'blue', '＋')}
          ${statCard('actions_fired', 'green', '✦')}
        </section>

        <section class="card feed-card">
          <div class="card-head">
            <div><h3 class="card-title">${esc(t('feed.title'))}</h3><p class="card-desc">${esc(t('feed.desc'))}</p></div>
            <a class="link-more" href="#/events">${esc(t('feed.view_all'))}</a>
          </div>
          <div class="feed-wrap"><div id="dash-feed" class="event-list compact"></div></div>
        </section>

        <section class="card quick-card">
          <div class="card-head">
            <div><h3 class="card-title">${esc(t('quick.title'))}</h3><p class="card-desc">${esc(t('quick.desc'))}</p></div>
            <a class="link-more" href="#/simulator">${esc(t('quick.open'))}</a>
          </div>
          <div class="preset-grid">
            ${['Rose', 'Doughnut', 'Lion', 'Galaxy'].map((g) => `<button type="button" class="preset-btn" data-action="sim-gift" data-gift="${g}" data-qty="1"><span class="pe">${giftEmoji(g)}</span><span class="pn"><b>${g}</b><small>${esc(t(`quick.${g.toLowerCase()}_sub`))}</small></span></button>`).join('')}
          </div>
          <div class="quick-sep"></div>
          <form class="inline-form" data-form="quick-chat">
            <input class="input" id="quick-chat-input" placeholder="${esc(t('quick.chat_placeholder'))}" maxlength="500" autocomplete="off">
            <button class="btn primary small" type="submit">${esc(t('quick.send'))}</button>
          </form>
          <div class="sim-actions-row">
            <button type="button" class="btn ghost small" data-action="sim-quick" data-kind="follow">${esc(t('quick.follow'))}</button>
            <button type="button" class="btn ghost small" data-action="sim-quick" data-kind="share">${esc(t('quick.share'))}</button>
            <button type="button" class="btn ghost small" data-action="sim-quick" data-kind="like" data-count="100">${esc(t('quick.likes100'))}</button>
          </div>
        </section>
      </div>`;
    renderDashFeed();
    updateConnUI();
    updateStatCards();
    updateConnPill();
  }

  function apiEndpointsHTML() {
    const srv = (state.status && state.status.server) || {};
    const host = location.host || '127.0.0.1:21213';
    const apiBase = srv.api_base || `${location.protocol}//${host}`;
    const wsUrl = srv.ws_url || `${location.protocol === 'https:' ? 'wss' : 'ws'}://${host}/ws`;
    const sseUrl = srv.sse_url || `${apiBase}/api/v1/stream`;
    const copyTitle = t('api.copy_title');
    const row = (cls, tag, url) => `<div class="endpoint ${cls}"><span class="tag">${tag}</span><code>${esc(url)}</code><button type="button" class="icon-btn" data-action="copy" data-copy="${esc(url)}" title="${esc(copyTitle)} ${tag}">${icon('copy')}</button></div>`;
    return `<div class="api-list">${row('', 'REST', `${apiBase}/api/v1`)}${row('ws', 'WS', wsUrl)}${row('sse', 'SSE', sseUrl)}</div>`;
  }

  function renderDashFeed() {
    const feed = $('#dash-feed');
    if (!feed) return;
    const items = state.events.slice(-10).reverse();
    feed.innerHTML = items.length ? items.map(eventRowHTML).join('') : emptyHTML(t('feed.empty_title'), t('feed.empty_text'));
  }

  function updateStatCards() {
    if (!state.localeReady) return;
    const s = state.status && state.status.stats;
    if (!s) return;
    const set = (key, value, sub) => {
      const el = $(`[data-stat="${key}"]`); if (el) el.textContent = fmt(value);
      const sb = $(`[data-stat-sub="${key}"]`); if (sb && sub != null) sb.textContent = sub;
    };
    const viewers = s.viewers_online > 0 ? s.viewers_online : s.unique_viewers;
    set('viewers', viewers, t('stats.viewers_sub', { unique: fmt(s.unique_viewers), total: fmt(s.total_viewers) }));
    set('events_per_minute', s.events_per_minute, t('stats.events_sub', { n: fmt(s.events_total) }));
    set('gifts', s.gifts, t('stats.gifts_sub'));
    set('diamonds', s.diamonds, t('stats.diamonds_sub'));
    set('likes', s.likes, t('stats.likes_sub'));
    set('follows', s.follows, t('stats.follows_sub'));
    set('actions_fired', s.actions_fired, t('stats.actions_sub'));
  }

  // ---------------------------------------------------------------------------
  // Página: Eventos
  // ---------------------------------------------------------------------------
  function renderEventsPage() {
    $('#view').innerHTML = `
      <div class="page-head">
        <div><h2>${esc(t('events.heading'))}</h2><p>${esc(t('events.desc'))}</p></div>
        <div class="page-actions">
          <button type="button" class="btn ghost small" id="events-pause" data-action="events-pause">${icon('pause')} <span id="events-pause-text">${esc(t('events.pause'))}</span></button>
          <button type="button" class="btn danger small" data-action="events-clear">${icon('trash')} ${esc(t('events.clear'))}</button>
        </div>
      </div>
      <div class="toolbar">
        <div class="chips" id="event-chips">
          ${EVENT_FILTERS.map((id) => `<button type="button" class="chip ${state.eventFilter === id ? 'active' : ''}" data-action="event-filter" data-filter="${id}">${esc(t(`events.filters.${id}`))}</button>`).join('')}
        </div>
        <span class="spacer"></span>
        <div class="input-wrap">${icon('search')}<input class="input" id="events-search" placeholder="${esc(t('events.search_placeholder'))}" value="${esc(state.eventSearch)}" autocomplete="off"></div>
      </div>
      <div class="card events-card"><div class="event-list" id="events-list"></div></div>`;
    renderEventsList();
  }

  function renderEventsList() {
    const list = $('#events-list');
    if (!list) return;
    state.newWhilePaused = 0;
    const items = state.events.filter(eventMatchesFilter).slice(-150).reverse();
    list.innerHTML = items.length
      ? items.map(eventRowHTML).join('')
      : emptyHTML(t('events.empty_title'), state.events.length ? t('events.empty_filtered') : t('events.empty_text'));
    updatePauseUI();
  }

  function updatePauseUI() {
    const text = $('#events-pause-text');
    if (!text) return;
    text.textContent = state.eventsPaused
      ? (state.newWhilePaused > 0 ? t('events.resume_n', { n: state.newWhilePaused }) : t('events.resume'))
      : t('events.pause');
    const btn = $('#events-pause');
    if (btn) { const svg = btn.querySelector('svg'); if (svg) svg.outerHTML = icon(state.eventsPaused ? 'play' : 'pause'); }
  }

  function toggleEventsPause() {
    state.eventsPaused = !state.eventsPaused;
    if (!state.eventsPaused) renderEventsList();
    else updatePauseUI();
  }

  async function clearEvents() {
    if (!confirm(t('events.confirm_clear'))) return;
    try {
      await api('/events', { method: 'DELETE' });
      state.events = []; state.newWhilePaused = 0;
      renderEventsList();
      toast(t('events.cleared'), 'success');
    } catch (err) { toast(err.message, 'error'); }
  }

  // ---------------------------------------------------------------------------
  // Página: Regras
  // ---------------------------------------------------------------------------
  function renderRulesPage() {
    $('#view').innerHTML = `
      <div class="page-head">
        <div><h2>${esc(t('rules.heading'))}</h2><p>${t('rules.desc')}</p></div>
        <div class="page-actions">
          <span class="badge system" id="rules-count"></span>
          <button type="button" class="btn primary" data-action="rule-new">${icon('plus')} ${esc(t('rules.new'))}</button>
        </div>
      </div>
      <div class="rules-grid" id="rules-list"></div>`;
    renderRulesList();
  }

  function filterDescription(r) {
    const f = (r.filter || '').trim();
    if (r.trigger === 'gift') {
      const parts = [f ? t('rules.gift_filter', { value: esc(f) }) : t('rules.any_gift')];
      if ((r.min_quantity || 0) > 1) parts.push(t('rules.min_n', { n: fmt(r.min_quantity) }));
      if (r.combo_each) parts.push(t('rules.combo_each'));
      return parts.join(' · ');
    }
    if (r.trigger === 'chat') return f ? t('rules.chat_filter', { value: esc(f) }) : t('rules.any_chat');
    if (r.trigger === 'like') return t('rules.every_likes', { n: fmt(r.min_quantity || 100) });
    return t('rules.any_viewer');
  }

  function ruleCardHTML(r) {
    const triggerLabel = t(`rules.trigger.${r.trigger}`, null, r.trigger);
    const ico = TRIGGER_ICONS[r.trigger] || '•';
    const pills = (r.actions || []).map((a) => {
      const label = actionLabel(a.action);
      const target = a.target ? ` <code>${esc(a.target)}</code>` : '';
      const amount = a.amount ? ` <span class="amt">×${fmt(a.amount)}</span>` : '';
      return `<span class="action-pill" title="${esc(a.text || '')}">${esc(label)}${target}${amount}</span>`;
    }).join('');
    const foot = [`<span>${esc(t('rules.foot_trigger'))} <b style="color:var(--muted)">${esc(triggerLabel)}</b></span>`];
    if (r.cooldown_ms > 0) foot.push(`<span>${esc(t('rules.foot_cooldown', { n: fmt(r.cooldown_ms) }))}</span>`);
    foot.push(`<span>${esc(plural('rules.foot_actions', (r.actions || []).length))}</span>`);
    return `<article class="rule-card ${r.enabled ? '' : 'disabled'}" data-rule-id="${esc(r.id)}">
      <div class="rule-top">
        <span class="badge ${esc(r.trigger)}">${ico} ${esc(triggerLabel)}</span>
        <div class="rule-tools">
          <label class="switch" title="${esc(t(r.enabled ? 'rules.toggle_off' : 'rules.toggle_on'))}"><input type="checkbox" data-rule-toggle="${esc(r.id)}" ${r.enabled ? 'checked' : ''} aria-label="${esc(t(r.enabled ? 'rules.toggle_off' : 'rules.toggle_on'))}"><span></span></label>
          <button type="button" class="icon-btn" data-action="rule-edit" data-id="${esc(r.id)}" title="${esc(t('rules.edit_title'))}">${icon('edit')}</button>
          <button type="button" class="icon-btn danger" data-action="rule-delete" data-id="${esc(r.id)}" title="${esc(t('rules.delete_confirm', { name: r.name }))}">${icon('trash')}</button>
        </div>
      </div>
      <h3 class="rule-name">${esc(r.name)}</h3>
      <div class="rule-filter">${filterDescription(r)}</div>
      <div class="rule-flow">${pills}</div>
      <div class="rule-foot">${foot.join('<span class="dot-sep"></span>')}</div>
    </article>`;
  }

  function renderRulesList() {
    if (!state.localeReady) return;
    const wrap = $('#rules-list');
    if (!wrap) return;
    const count = $('#rules-count');
    if (count) count.textContent = plural('rules.count', state.rules.length);
    if (!state.rules.length) {
      wrap.innerHTML = `<div class="empty" style="grid-column:1/-1"><strong>${esc(t('rules.empty_title'))}</strong>${esc(t('rules.empty_text'))}</div>`;
      return;
    }
    wrap.innerHTML = state.rules.map(ruleCardHTML).join('');
  }

  function openRuleModal(rule) {
    state.editingRuleId = rule ? rule.id : null;
    state.ruleDraft = rule
      ? { name: rule.name, enabled: rule.enabled !== false, trigger: rule.trigger, filter: rule.filter || '', min_quantity: rule.min_quantity || 0, combo_each: !!rule.combo_each, cooldown_ms: rule.cooldown_ms || 0, actions: (rule.actions || []).map((a) => ({ ...a })) }
      : { name: '', enabled: true, trigger: 'gift', filter: '', min_quantity: 1, combo_each: false, cooldown_ms: 0, actions: [{ action: 'spawn', target: 'slime', amount: 1, text: '' }] };
    const d = state.ruleDraft;
    $('#modal-root').innerHTML = `
      <div class="modal-backdrop" data-action="modal-close">
        <div class="modal" role="dialog" aria-modal="true" aria-labelledby="rule-modal-title">
          <div class="modal-head">
            <div><span class="eyebrow">${esc(t('rules.editor.kicker'))}</span><h2 id="rule-modal-title">${esc(t(rule ? 'rules.edit_title' : 'rules.editor.new_title'))}</h2></div>
            <button type="button" class="icon-btn" data-action="modal-close" aria-label="${esc(t('common.close'))}">${icon('x')}</button>
          </div>
          <div class="modal-body">
            <form id="rule-form" novalidate>
              <div class="form-grid">
                <div class="field form-row">
                  <label for="rule-name">${esc(t('rules.editor.name'))}</label>
                  <input class="input" id="rule-name" data-rfield="name" maxlength="80" required value="${esc(d.name)}" placeholder="${esc(t('rules.editor.name_placeholder'))}" autocomplete="off">
                </div>
                <div class="field">
                  <label for="rule-trigger">${esc(t('rules.editor.trigger'))}</label>
                  <select class="input" id="rule-trigger" data-rfield="trigger">
                    ${Object.keys(TRIGGER_ICONS).map((id) => `<option value="${id}" ${d.trigger === id ? 'selected' : ''}>${TRIGGER_ICONS[id]} ${esc(t(`rules.trigger.${id}`))}</option>`).join('')}
                  </select>
                </div>
                <div class="field">
                  <label for="rule-filter" id="rule-filter-label">${esc(t('rules.editor.filter'))}</label>
                  <input class="input" id="rule-filter" data-rfield="filter" maxlength="120" value="${esc(d.filter)}" autocomplete="off" spellcheck="false">
                  <span class="hint" id="rule-filter-hint"></span>
                </div>
                <div class="field">
                  <label for="rule-min" id="rule-min-label">${esc(t('rules.editor.min'))}</label>
                  <input class="input" id="rule-min" data-rfield="min_quantity" type="number" min="0" max="1000000000" step="1" value="${Number(d.min_quantity) || 0}">
                </div>
                <div class="field">
                  <label for="rule-cooldown">${esc(t('rules.editor.cooldown'))}</label>
                  <input class="input" id="rule-cooldown" data-rfield="cooldown_ms" type="number" min="0" max="3600000" step="50" value="${Number(d.cooldown_ms) || 0}">
                </div>
                <div class="field form-row">
                  <label class="check-line"><input type="checkbox" data-rfield="combo_each" ${d.combo_each ? 'checked' : ''}> ${esc(t('rules.editor.combo_each'))}</label>
                </div>
              </div>
              <div class="actions-editor">
                <div class="section-head">
                  <h3>${esc(t('rules.editor.actions_title'))}</h3>
                  <button type="button" class="btn ghost small" data-action="rule-add-action">${icon('plus')} ${esc(t('rules.editor.add_action'))}</button>
                </div>
                <div class="action-row-head"><span>${esc(t('rules.editor.col_action'))}</span><span>${esc(t('rules.editor.col_target'))}</span><span>${esc(t('rules.editor.col_amount'))}</span><span>${esc(t('rules.editor.col_text'))}</span><span></span></div>
                <div class="actions-list" id="rule-actions"></div>
              </div>
              <div class="form-error" id="rule-form-error" hidden></div>
              <div class="modal-foot">
                <button type="button" class="btn ghost" data-action="modal-close">${esc(t('common.cancel'))}</button>
                <button type="submit" class="btn primary" id="rule-save-btn">${icon('check')} ${esc(t('rules.editor.save'))}</button>
              </div>
            </form>
          </div>
        </div>
      </div>`;
    document.body.classList.add('modal-open');
    renderActionRows();
    updateRuleFormHints();
    $('#rule-name')?.focus();
  }

  function renderActionRows() {
    const wrap = $('#rule-actions');
    if (!wrap || !state.ruleDraft) return;
    wrap.innerHTML = state.ruleDraft.actions.map((a, i) => `
      <div class="action-row" data-action-row data-index="${i}">
        <select class="input" data-afield="action" aria-label="${esc(t('rules.editor.col_action'))} ${i + 1}">
          ${ACTION_IDS.map((id) => `<option value="${id}" ${a.action === id ? 'selected' : ''}>${esc(t(`rules.action.${id}`))}</option>`).join('')}
        </select>
        <input class="input" data-afield="target" maxlength="120" value="${esc(a.target || '')}" placeholder="${esc(t('rules.editor.target_placeholder'))}" autocomplete="off">
        <input class="input" data-afield="amount" type="number" step="1" value="${Number(a.amount) || 0}" aria-label="${esc(t('rules.editor.col_amount'))}">
        <input class="input" data-afield="text" maxlength="280" value="${esc(a.text || '')}" placeholder="${esc(t('common.optional_text'))}" autocomplete="off">
        <button type="button" class="icon-btn danger" data-action="rule-remove-action" title="${esc(t('common.delete'))}">${icon('x')}</button>
      </div>`).join('');
  }

  function syncRuleDraftFromForm() {
    const d = state.ruleDraft;
    if (!d) return;
    $$('#rule-form [data-rfield]').forEach((el) => {
      const key = el.dataset.rfield;
      if (el.type === 'checkbox') d[key] = el.checked;
      else if (el.type === 'number') d[key] = Number(el.value) || 0;
      else d[key] = el.value;
    });
    const rows = $$('#rule-actions .action-row');
    if (rows.length) {
      d.actions = rows.map((row) => {
        const get = (field) => row.querySelector(`[data-afield="${field}"]`)?.value ?? '';
        return { action: get('action'), target: get('target').trim(), amount: Number(get('amount')) || 0, text: get('text').trim() };
      });
    }
  }

  function updateRuleFormHints() {
    const trigger = $('#rule-trigger')?.value || 'gift';
    const filter = $('#rule-filter'), filterLabel = $('#rule-filter-label'), filterHint = $('#rule-filter-hint');
    const min = $('#rule-min'), minLabel = $('#rule-min-label');
    if (!filter || !min || !filterLabel || !filterHint || !minLabel) return;
    const kind = trigger === 'gift' ? 'gift' : trigger === 'chat' ? 'chat' : trigger === 'like' ? 'like' : 'none';
    const filterKind = kind === 'gift' || kind === 'chat' ? kind : 'none';
    filterLabel.textContent = t(`rules.editor.filter_label_${filterKind}`);
    filter.placeholder = t(`rules.editor.filter_placeholder_${filterKind}`);
    filterHint.textContent = t(`rules.editor.hint_${kind}`);
    minLabel.textContent = t(`rules.editor.min_label_${kind}`);
    filter.disabled = kind === 'like' || kind === 'none';
    min.disabled = kind === 'chat' || kind === 'none';
  }

  function closeModal() {
    $('#modal-root').innerHTML = '';
    document.body.classList.remove('modal-open');
    state.ruleDraft = null;
    state.editingRuleId = null;
  }

  async function submitRuleForm() {
    syncRuleDraftFromForm();
    const d = state.ruleDraft;
    if (!d) return;
    const errEl = $('#rule-form-error');
    const fail = (msg) => { if (errEl) { errEl.hidden = false; errEl.textContent = msg; } };
    if (!d.name.trim()) { fail(t('rules.editor.err_name')); return; }
    if (!d.actions.length) { fail(t('rules.editor.err_actions')); return; }
    const payload = {
      id: state.editingRuleId || '',
      name: d.name.trim(),
      enabled: d.enabled !== false,
      trigger: d.trigger,
      filter: (d.filter || '').trim(),
      min_quantity: Number(d.min_quantity) || 0,
      combo_each: !!d.combo_each,
      cooldown_ms: Number(d.cooldown_ms) || 0,
      actions: d.actions,
    };
    const btn = $('#rule-save-btn');
    if (btn) btn.disabled = true;
    try {
      const saved = state.editingRuleId
        ? await api(`/rules/${encodeURIComponent(state.editingRuleId)}`, { method: 'PUT', body: JSON.stringify(payload) })
        : await api('/rules', { method: 'POST', body: JSON.stringify(payload) });
      const idx = state.rules.findIndex((r) => r.id === saved.id);
      if (idx >= 0) state.rules[idx] = saved; else state.rules.push(saved);
      closeModal();
      renderRulesList();
      toast(t('rules.saved'), 'success');
    } catch (err) {
      if (btn) btn.disabled = false;
      fail(err.message);
    }
  }

  async function toggleRule(id, enabled) {
    const rule = state.rules.find((r) => r.id === id);
    if (!rule) return;
    try {
      const saved = await api(`/rules/${encodeURIComponent(id)}`, { method: 'PUT', body: JSON.stringify({ ...rule, enabled }) });
      state.rules = state.rules.map((r) => (r.id === id ? saved : r));
      renderRulesList();
      toast(t(enabled ? 'rules.enabled_toast' : 'rules.disabled_toast'));
    } catch (err) {
      toast(err.message, 'error');
      renderRulesList();
    }
  }

  async function deleteRule(id) {
    const rule = state.rules.find((r) => r.id === id);
    if (!rule) return;
    if (!confirm(t('rules.delete_confirm', { name: rule.name }))) return;
    try {
      await api(`/rules/${encodeURIComponent(id)}`, { method: 'DELETE' });
      state.rules = state.rules.filter((r) => r.id !== id);
      renderRulesList();
      toast(t('rules.deleted_toast'), 'success');
    } catch (err) { toast(err.message, 'error'); }
  }

  // ---------------------------------------------------------------------------
  // Página: Simulador
  // ---------------------------------------------------------------------------
  function renderSimulatorPage() {
    $('#view').innerHTML = `
      <div class="sim-user-bar">
        <label for="sim-user">${esc(t('sim.user_label'))}</label>
        <input class="input" id="sim-user" value="${esc(state.uiSimUser)}" maxlength="64" autocomplete="off" spellcheck="false">
        <span class="hint">${esc(t('sim.user_hint'))}</span>
      </div>
      <div class="sim-grid">
        <div class="sim-stack">
          <section class="card">
            <div class="card-head">
              <div><h3 class="card-title">${esc(t('sim.gift_title'))}</h3><p class="card-desc">${esc(t('sim.gift_desc'))}</p></div>
              <span class="badge gift">gift</span>
            </div>
            <div class="gift-picker">
              ${GIFT_CHOICES.map(([name, emoji]) => `<button type="button" class="gift-choice ${name === 'Rose' ? 'active' : ''}" data-action="sim-gift-pick" data-gift="${name}"><span class="g-emoji">${emoji}</span>${name}</button>`).join('')}
            </div>
            <form data-sim-form="gift" class="sim-form-grid">
              <div class="field"><label for="sim-gift-name">${esc(t('sim.gift_label'))}</label><input class="input" id="sim-gift-name" value="Rose" autocomplete="off"></div>
              <div class="field"><label for="sim-gift-qty">${esc(t('sim.qty_label'))}</label><input class="input" id="sim-gift-qty" type="number" min="1" max="100000" value="1"></div>
              <div class="field full"><label class="check-line"><input type="checkbox" id="sim-combo" checked> ${esc(t('sim.combo_label'))}</label></div>
              <div class="full"><button type="submit" class="btn primary block">${icon('gift')} ${esc(t('sim.send_gift'))}</button></div>
            </form>
          </section>

          <section class="card">
            <div class="card-head">
              <div><h3 class="card-title">${esc(t('sim.interactions_title'))}</h3><p class="card-desc">${esc(t('sim.interactions_desc'))}</p></div>
              <span class="badge chat">events</span>
            </div>
            <form data-sim-form="chat" class="inline-form" style="margin-bottom:12px">
              <input class="input" id="sim-chat-input" placeholder="${esc(t('sim.chat_placeholder'))}" maxlength="500" autocomplete="off">
              <button type="submit" class="btn primary small">${esc(t('sim.send_chat'))}</button>
            </form>
            <form data-sim-form="like" class="like-row" style="margin-bottom:12px">
              <div class="field"><label for="sim-like-count">${esc(t('sim.likes_label'))}</label><input class="input" id="sim-like-count" type="number" min="1" max="1000000" value="100"></div>
              <button type="submit" class="btn ghost">${esc(t('sim.simulate_likes'))}</button>
            </form>
            <div class="sim-actions-row" style="margin-top:0;margin-bottom:12px">
              <button type="button" class="btn ghost small" data-action="sim-quick" data-kind="follow">${esc(t('sim.follow'))}</button>
              <button type="button" class="btn ghost small" data-action="sim-quick" data-kind="share">${esc(t('sim.share'))}</button>
              <button type="button" class="btn ghost small" data-action="sim-quick" data-kind="subscribe">${esc(t('sim.subscribe'))}</button>
              <button type="button" class="btn ghost small" data-action="sim-quick" data-kind="join">${esc(t('sim.join'))}</button>
            </div>
            <form data-sim-form="viewers" class="like-row">
              <div class="field"><label for="sim-viewers">${esc(t('sim.viewers_online'))}</label><input class="input" id="sim-viewers" type="number" min="0" value="1284"></div>
              <div class="field"><label for="sim-total-viewers">${esc(t('sim.total_optional'))}</label><input class="input" id="sim-total-viewers" type="number" min="0" placeholder="5000"></div>
              <button type="submit" class="btn ghost">${esc(t('sim.update_audience'))}</button>
            </form>
          </section>
        </div>

        <section class="card sim-log-card">
          <div class="card-head">
            <div><h3 class="card-title">${esc(t('sim.log_title'))}</h3><p class="card-desc">${esc(t('sim.log_desc'))}</p></div>
            <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="var(--amber)" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M13 2L4 14h7l-1 8 9-12h-7l1-8Z"/></svg>
          </div>
          <div class="sim-log-scroll"><div id="sim-log" class="event-list"></div></div>
        </section>
      </div>`;
    renderSimLog();
  }

  function simLogEvents() {
    return state.events.filter((e) => e.source === 'simulator' || e.type === 'action' || e.type === 'system').slice(-40).reverse();
  }

  function renderSimLog() {
    const log = $('#sim-log');
    if (!log) return;
    const items = simLogEvents();
    log.innerHTML = items.length ? items.map(eventRowHTML).join('') : emptyHTML(t('sim.log_empty_title'), t('sim.log_empty_text'));
  }

  function selectGiftChoice(name) {
    const input = $('#sim-gift-name');
    if (input) input.value = name;
    highlightGiftChoice(name);
  }

  function highlightGiftChoice(name) {
    $$('.gift-choice').forEach((b) => b.classList.toggle('active', b.dataset.gift.toLowerCase() === String(name || '').toLowerCase()));
  }

  async function simulateEvent(payload) {
    try {
      await api('/events/simulate', { method: 'POST', body: JSON.stringify(payload) });
      return true;
    } catch (err) {
      toast(err.message, 'error');
      return false;
    }
  }

  // ---------------------------------------------------------------------------
  // Página: Presentes
  // ---------------------------------------------------------------------------
  function renderGiftsPage() {
    const units = state.gifts.reduce((a, g) => a + (g.count || 0), 0);
    const diamonds = state.gifts.reduce((a, g) => a + (g.diamonds || 0) * (g.count || 0), 0);
    $('#view').innerHTML = `
      <div class="page-head">
        <div><h2>${esc(t('gifts.heading'))}</h2><p>${esc(t('gifts.desc'))}</p></div>
        <div class="input-wrap">${icon('search')}<input class="input" id="gifts-search" placeholder="${esc(t('gifts.search_placeholder'))}" value="${esc(state.viewState.giftsQuery)}" autocomplete="off"></div>
      </div>
      <div class="summary-row">
        <div class="mini-stat"><span class="mi">🎁</span><div><div class="ml">${esc(t('gifts.catalog_count'))}</div><div class="mv">${fmt(state.gifts.length)}</div></div></div>
        <div class="mini-stat"><span class="mi" style="background:var(--amber-soft)">💎</span><div><div class="ml">${esc(t('gifts.received_units'))}</div><div class="mv">${fmt(units)}</div></div></div>
        <div class="mini-stat"><span class="mi" style="background:var(--mint-soft)">✨</span><div><div class="ml">${esc(t('gifts.estimated_diamonds'))}</div><div class="mv">${fmt(diamonds)}</div></div></div>
      </div>
      <div class="gifts-grid" id="gifts-grid"></div>`;
    renderGiftsList();
  }

  function renderGiftsList() {
    const grid = $('#gifts-grid');
    if (!grid) return;
    const q = state.viewState.giftsQuery.trim().toLowerCase();
    const items = state.gifts.filter((g) => !q || String(g.name || '').toLowerCase().includes(q) || String(g.id || '').includes(q));
    grid.innerHTML = items.length
      ? items.map((g) => `<div class="gift-card">
          <div class="gift-emoji">${giftEmoji(g.name)}</div>
          <div class="gift-info"><div class="gift-name">${esc(g.name)}</div><div class="gift-meta">#${esc(g.id || '—')} · ${fmt(g.diamonds || 0)} 💎</div></div>
          <div class="gift-count"><b>${fmt(g.count || 0)}</b><small>${esc(t('gifts.received'))}</small></div>
        </div>`).join('')
      : `<div class="empty" style="grid-column:1/-1"><strong>${esc(t('gifts.empty_title'))}</strong>${esc(t('gifts.empty_text'))}</div>`;
  }

  // ---------------------------------------------------------------------------
  // Página: Espectadores
  // ---------------------------------------------------------------------------
  function renderViewersPage() {
    const totalPoints = state.viewers.reduce((a, v) => a + (v.points || 0), 0);
    const top = state.viewers[0];
    $('#view').innerHTML = `
      <div class="page-head">
        <div><h2>${esc(t('viewers.heading'))}</h2><p>${esc(t('viewers.desc'))}</p></div>
        <div class="input-wrap">${icon('search')}<input class="input" id="viewers-search" placeholder="${esc(t('viewers.search_placeholder'))}" value="${esc(state.viewState.viewersQuery)}" autocomplete="off"></div>
      </div>
      <div class="summary-row">
        <div class="mini-stat"><span class="mi" style="background:var(--mint-soft)">👥</span><div><div class="ml">${esc(t('viewers.unique'))}</div><div class="mv">${fmt(state.viewers.length)}</div></div></div>
        <div class="mini-stat"><span class="mi" style="background:var(--amber-soft)">👑</span><div><div class="ml">${esc(t('viewers.top_fan'))}</div><div class="mv" style="font-size:15px">${esc(top ? (top.display_name || top.username) : '—')}</div></div></div>
        <div class="mini-stat"><span class="mi" style="background:var(--violet-soft)">✦</span><div><div class="ml">${esc(t('viewers.points_total'))}</div><div class="mv">${fmt(totalPoints)}</div></div></div>
      </div>
      <div class="card table-card" id="viewers-table"></div>`;
    renderViewersTable();
  }

  function renderViewersTable() {
    const wrap = $('#viewers-table');
    if (!wrap) return;
    const q = state.viewState.viewersQuery.trim().toLowerCase();
    const list = state.viewers
      .map((v, i) => ({ v, rank: i + 1 }))
      .filter(({ v }) => !q || `${v.username || ''} ${v.display_name || ''}`.toLowerCase().includes(q))
      .slice(0, 100);
    if (!list.length) {
      wrap.innerHTML = emptyHTML(t('viewers.empty_title'), t('viewers.empty_text'));
      return;
    }
    const maxPoints = Math.max(1, ...list.map(({ v }) => v.points || 0));
    wrap.innerHTML = `<div class="table-scroll"><table class="data">
      <thead><tr><th>${esc(t('viewers.col_rank'))}</th><th>${esc(t('viewers.col_viewer'))}</th><th>${esc(t('viewers.col_points'))}</th><th class="num">${esc(t('viewers.col_gifts'))}</th><th class="num">${esc(t('viewers.col_diamonds'))}</th><th class="num">${esc(t('viewers.col_likes'))}</th><th class="num">${esc(t('viewers.col_chat'))}</th><th class="num">${esc(t('viewers.col_follows'))}</th></tr></thead>
      <tbody>${list.map(({ v, rank }) => {
        const name = v.display_name || v.username || 'Viewer';
        const initial = name.trim().charAt(0) || '?';
        const rankCls = rank <= 3 ? ` top${rank}` : '';
        const pct = Math.max(2, Math.round(((v.points || 0) / maxPoints) * 100));
        return `<tr>
          <td><span class="rank${rankCls}">${rank}</span></td>
          <td><div class="viewer-cell"><span class="avatar">${esc(initial)}</span><div><div class="vc-name">${esc(name)}</div><div class="vc-handle">@${esc(v.username || '—')}</div></div></div></td>
          <td><div class="points-bar"><div class="pb-track"><div class="pb-fill" style="width:${pct}%"></div></div><b>${fmt(v.points || 0)}</b></div></td>
          <td class="num">${fmt(v.gifts_sent || 0)}</td>
          <td class="num">${fmt(v.diamonds_gifted || 0)}</td>
          <td class="num">${fmt(v.likes || 0)}</td>
          <td class="num">${fmt(v.comments || 0)}</td>
          <td class="num">${fmt(v.follows || 0)}</td>
        </tr>`;
      }).join('')}</tbody></table></div>`;
  }

  // ---------------------------------------------------------------------------
  // Página: Música
  // ---------------------------------------------------------------------------
  function renderMusicPage() {
    $('#view').innerHTML = `
      <div class="music-grid">
        <section class="card now-card">
          <div class="now-playing">
            <div class="cover" id="music-cover">
              <span class="cover-note">♪</span>
              <div class="eq" aria-hidden="true"><i></i><i></i><i></i><i></i><i></i></div>
            </div>
            <div class="now-info">
              <div class="now-kicker"><span class="dot" id="music-audio-dot"></span><span id="music-audio-flag">${esc(t('music.checking'))}</span></div>
              <div class="now-title" id="music-now-title">${esc(t('music.no_track'))}</div>
              <div class="now-sub" id="music-now-sub">${esc(t('music.add_track_hint'))}</div>
              <div class="progress"><i id="music-progress-fill"></i></div>
              <div class="now-times"><span id="music-time-cur">0:00</span><span id="music-time-dur">0:00</span></div>
            </div>
          </div>
          <div class="player-row">
            <div class="controls">
              <button type="button" class="ctrl" data-action="music-prev" title="${esc(t('music.prev'))}" aria-label="${esc(t('music.prev'))}">${icon('prev')}</button>
              <button type="button" class="ctrl primary" id="music-play-btn" data-action="music-toggle" title="${esc(t('music.play'))}" aria-label="${esc(t('music.play'))}">${icon('play')}</button>
              <button type="button" class="ctrl" data-action="music-next" title="${esc(t('music.next'))}" aria-label="${esc(t('music.next'))}">${icon('next')}</button>
              <button type="button" class="ctrl" data-action="music-stop" title="${esc(t('music.stop'))}" aria-label="${esc(t('music.stop'))}">${icon('stop')}</button>
            </div>
            <div class="volume-box">
              ${icon('volume')}
              <input type="range" class="range" id="music-volume" min="0" max="100" step="1" value="70" aria-label="Volume">
            </div>
          </div>
          <div class="player-flag">
            <label class="switch" title="${esc(t('music.enable_player'))}"><input type="checkbox" id="music-enabled" checked aria-label="${esc(t('music.enable_player'))}"><span></span></label>
            <span id="music-enabled-label">${esc(t('music.player_enabled'))}</span>
          </div>
          <div class="player-error" id="music-error" hidden></div>
        </section>

        <section class="card">
          <div class="card-head">
            <div><h3 class="card-title">${esc(t('music.adding'))}</h3><p class="card-desc">${t('music.formats')}</p></div>
            <button type="button" class="icon-btn" data-action="music-refresh" title="${esc(t('music.refresh_title'))}">${icon('refresh')}</button>
          </div>
          <div class="upload-box">
            <button type="button" class="drop-zone" data-action="music-upload-btn">
              ${icon('upload')}
              <b>${esc(t('music.upload_title'))}</b>
              <span>${esc(t('music.upload_sub'))}</span>
              <small>${esc(t('music.upload_hint'))}</small>
            </button>
            <input type="file" id="music-file" accept=".mp3,.wav,.flac,.ogg,audio/mpeg,audio/wav,audio/flac,audio/ogg" multiple hidden>
            <div class="section-head" style="margin:6px 0 0"><h3>${esc(t('music.or_path'))}</h3></div>
            <form class="path-form" data-form="music-add-path">
              <input class="input" id="music-path-input" placeholder="${esc(t('music.path_placeholder'))}" autocomplete="off" spellcheck="false">
              <button type="submit" class="btn ghost small">${esc(t('music.add'))}</button>
            </form>
          </div>
          <div class="music-note">${t('music.invisible_note')}</div>
        </section>

        <section class="card playlist-card" style="grid-column:1/-1">
          <div class="card-head">
            <div><h3 class="card-title">${esc(t('music.playlist'))}</h3><p class="card-desc">${esc(t('music.playlist_desc'))}</p></div>
            <span class="badge system" id="music-count"></span>
          </div>
          <div class="playlist" id="music-playlist"></div>
        </section>
      </div>`;
    updateMusicUI();
  }

  function updateMusicUI() {
    const m = state.music;
    if (!m || !state.localeReady) return;
    const titleEl = $('#music-now-title');
    if (!titleEl) return;
    const list = m.playlist || [];
    const idx = m.current_index;
    const track = idx != null && list[idx] ? list[idx] : null;

    titleEl.textContent = track ? track.title : t('music.no_track');
    const sub = $('#music-now-sub');
    if (sub) sub.textContent = track ? track.path : t('music.add_track_hint');

    const playing = !!m.playing && !m.paused;
    const cover = $('#music-cover'); if (cover) cover.classList.toggle('playing', playing);
    const playBtn = $('#music-play-btn');
    if (playBtn) { playBtn.innerHTML = icon(playing ? 'pause' : 'play'); playBtn.title = playing ? t('music.pause') : t('music.play'); playBtn.setAttribute('aria-label', playBtn.title); }

    const dur = m.duration_ms || 0, pos = m.position_ms || 0;
    const fill = $('#music-progress-fill'); if (fill) fill.style.width = `${dur > 0 ? Math.min(100, (pos / dur) * 100) : 0}%`;
    const cur = $('#music-time-cur'); if (cur) cur.textContent = fmtTime(pos);
    const durEl = $('#music-time-dur'); if (durEl) durEl.textContent = fmtTime(dur);

    const vol = $('#music-volume');
    if (vol && document.activeElement !== vol) {
      const pct = Math.round((m.volume ?? 0.7) * 100);
      vol.value = pct; vol.style.setProperty('--fill', `${pct}%`);
    }
    const en = $('#music-enabled'); if (en) en.checked = !!m.enabled;
    const enLabel = $('#music-enabled-label'); if (enLabel) enLabel.textContent = m.enabled ? t('music.player_enabled') : t('music.player_disabled');
    const audioFlag = $('#music-audio-flag');
    if (audioFlag) audioFlag.textContent = m.audio_available ? t('music.ready') : t('music.no_device');
    const audioDot = $('#music-audio-dot'); if (audioDot) audioDot.className = `dot ${m.audio_available ? 'on' : ''}`;
    const err = $('#music-error');
    if (err) { if (m.error) { err.hidden = false; err.textContent = m.error; } else { err.hidden = true; err.textContent = ''; } }
    const count = $('#music-count'); if (count) count.textContent = plural('music.count', list.length);

    const pl = $('#music-playlist');
    if (pl) {
      pl.innerHTML = list.length
        ? list.map((tr, i) => `<div class="track-row ${i === idx ? 'active' : ''}" data-track-id="${esc(tr.id)}">
            <div class="track-index">${i === idx && playing ? '▶' : String(i + 1).padStart(2, '0')}</div>
            <div class="track-meta"><div class="track-title">${esc(tr.title)}</div><div class="track-path" title="${esc(tr.path)}">${esc(tr.path)}</div></div>
            <span class="track-badge">${esc(tr.source || 'local')}</span>
            <div class="track-actions">
              <button type="button" class="icon-btn" data-action="music-play-index" data-index="${i}" title="${esc(t('music.play_track'))}">${icon('play')}</button>
              <button type="button" class="icon-btn danger" data-action="music-remove" data-id="${esc(tr.id)}" title="${esc(t('music.remove_track'))}">${icon('trash')}</button>
            </div>
          </div>`).join('')
        : `<div class="empty small"><strong>${esc(t('music.empty_title'))}</strong>${esc(t('music.empty_text'))}</div>`;
    }
  }

  async function musicAction(action, index) {
    try {
      const payload = { action };
      if (index != null) payload.index = index;
      state.music = await api('/music/action', { method: 'POST', body: JSON.stringify(payload) });
      updateMusicUI();
    } catch (err) { toast(err.message, 'error'); }
  }

  async function removeTrack(id) {
    const m = state.music;
    const track = m && (m.playlist || []).find((tr) => tr.id === id);
    if (!confirm(t('music.remove_confirm', { title: track ? track.title : 'track' }))) return;
    try {
      state.music = await api(`/music/tracks/${encodeURIComponent(id)}`, { method: 'DELETE' });
      updateMusicUI();
      toast(t('music.removed'), 'success');
    } catch (err) { toast(err.message, 'error'); }
  }

  async function uploadMusicFiles(files) {
    if (!files || !files.length) return;
    for (const file of files) {
      const fd = new FormData();
      fd.append('file', file, file.name);
      try {
        const res = await fetch('/api/v1/music/upload', { method: 'POST', body: fd });
        let body = null; try { body = await res.json(); } catch { /* vazio */ }
        if (!res.ok) throw new Error((body && body.error) || `HTTP ${res.status}`);
        state.music = body;
        updateMusicUI();
        toast(t('music.uploaded', { name: file.name }), 'success');
      } catch (err) { toast(err.message, 'error'); }
    }
  }

  // ---------------------------------------------------------------------------
  // Página: Configurações
  // ---------------------------------------------------------------------------
  function languageOptions(selected) {
    const langs = state.languages.length ? state.languages : [{ code: 'en', label: 'English', builtin: true }];
    return langs.map((l) => `<option value="${esc(l.code)}" ${l.code === selected ? 'selected' : ''}>${esc(l.label)}${l.builtin ? '' : ' ✦'}</option>`).join('');
  }

  function renderSettingsPage() {
    const c = state.config || {};
    const auto = c.auto_connect_provider || '';
    const apiBase = (state.status && state.status.server && state.status.server.api_base) || location.origin;
    $('#view').innerHTML = `
      <div class="settings-grid">
        <form data-form="settings" class="settings-stack">
          <section class="card">
            <div class="card-head">
              <div><h3 class="card-title">${esc(t('settings.branding_title'))}</h3><p class="card-desc">${t('settings.branding_desc')}</p></div>
            </div>
            <div class="form-grid">
              <div class="field">
                <label for="cfg-language">${esc(t('settings.language'))}</label>
                <select class="input" id="cfg-language" name="language">${languageOptions(c.language || state.lang)}</select>
                <span class="hint">${t('settings.language_hint')}</span>
              </div>
              <div class="field">
                <label for="cfg-brand-name">${esc(t('settings.brand_name'))}</label>
                <input class="input" id="cfg-brand-name" name="brand_name" maxlength="40" value="${esc(c.brand_name || '')}" autocomplete="off">
                <span class="hint">${esc(t('settings.brand_name_hint'))}</span>
              </div>
              <div class="field form-row">
                <label for="cfg-brand-tagline">${esc(t('settings.brand_tagline'))}</label>
                <input class="input" id="cfg-brand-tagline" name="brand_tagline" maxlength="80" value="${esc(c.brand_tagline || '')}" autocomplete="off">
                <span class="hint">${esc(t('settings.brand_tagline_hint'))}</span>
              </div>
            </div>
          </section>

          <section class="card">
            <div class="card-head">
              <div><h3 class="card-title">${esc(t('settings.tiktok_section'))}</h3><p class="card-desc">${esc(t('settings.tiktok_desc'))}</p></div>
            </div>
            <div class="form-grid">
              <div class="field form-row">
                <label for="cfg-signer">${esc(t('settings.signer'))}</label>
                <input class="input" id="cfg-signer" name="tiktok_signer_url" value="${esc(c.tiktok_signer_url || '')}" placeholder="${esc(t('settings.signer_placeholder'))}" autocomplete="off" spellcheck="false">
                <span class="hint">${t('settings.signer_hint')}</span>
              </div>
              <div class="field form-row">
                <label for="cfg-ua">${esc(t('settings.ua'))}</label>
                <input class="input" id="cfg-ua" name="tiktok_user_agent" value="${esc(c.tiktok_user_agent || '')}" autocomplete="off" spellcheck="false">
              </div>
              <div class="field">
                <label for="cfg-auto-provider">${esc(t('settings.auto_provider'))}</label>
                <select class="input" id="cfg-auto-provider" name="auto_connect_provider">
                  <option value="" ${auto === '' ? 'selected' : ''}>${esc(t('settings.auto_disabled'))}</option>
                  <option value="tiktok" ${auto === 'tiktok' ? 'selected' : ''}>${esc(t('provider.tiktok.label'))}</option>
                  <option value="relay" ${auto === 'relay' ? 'selected' : ''}>${esc(t('provider.relay.label'))}</option>
                  <option value="simulator" ${auto === 'simulator' ? 'selected' : ''}>${esc(t('provider.simulator.label'))}</option>
                </select>
              </div>
              <div class="field">
                <label for="cfg-auto-channel">${esc(t('settings.auto_channel'))}</label>
                <input class="input" id="cfg-auto-channel" name="auto_connect_channel" value="${esc(c.auto_connect_channel || '')}" placeholder="${esc(t('provider.tiktok.placeholder'))}" autocomplete="off" spellcheck="false">
              </div>
              <div class="form-row form-actions">
                <button type="submit" class="btn primary">${icon('check')} ${esc(t('settings.save_config'))}</button>
                <span class="save-state" id="cfg-saved"></span>
              </div>
            </div>
          </section>
        </form>

        <div class="settings-stack">
          <section class="card">
            <div class="card-head"><div><h3 class="card-title">${esc(t('settings.tiktok_card_title'))}</h3><p class="card-desc">${esc(t('settings.tiktok_card_desc'))}</p></div></div>
            <ol class="step-list">
              <li><span class="step-num">1</span><div><b>${esc(t('settings.step1_title'))}</b> ${esc(t('settings.step1_text'))}</div></li>
              <li><span class="step-num">2</span><div><b>${esc(t('settings.step2_title'))}</b> ${t('settings.step2_text')}</div></li>
              <li><span class="step-num">3</span><div><b>${esc(t('settings.step3_title'))}</b> ${t('settings.step3_text')}</div></li>
            </ol>
            <p class="settings-note" style="margin-top:12px">${t('settings.tiktok_note')}</p>
          </section>

          <section class="card">
            <div class="card-head"><div><h3 class="card-title">${esc(t('settings.endpoints_title'))}</h3><p class="card-desc">${t('settings.endpoints_desc')}</p></div></div>
            ${apiEndpointsHTML()}
            <pre class="code-block" style="margin-top:12px">curl -X POST ${esc(apiBase)}/api/v1/events/simulate \\
  -H "Content-Type: application/json" \\
  -d '{"type":"gift","username":"player123","gift_name":"Rose","quantity":5}'</pre>
          </section>

          <section class="card">
            <div class="card-head"><div><h3 class="card-title">${esc(t('settings.custom_title'))}</h3><p class="card-desc">${esc(t('settings.custom_desc'))}</p></div></div>
            <ol class="step-list">
              <li><span class="step-num">1</span><div>${t('settings.custom_1')}</div></li>
              <li><span class="step-num">2</span><div>${t('settings.custom_2')}</div></li>
              <li><span class="step-num">3</span><div>${t('settings.custom_3')}</div></li>
              <li><span class="step-num">4</span><div>${t('settings.custom_4')}</div></li>
              <li><span class="step-num">5</span><div>${t('settings.custom_5')}</div></li>
            </ol>
          </section>

          <section class="card">
            <div class="card-head"><div><h3 class="card-title">${esc(t('settings.security_title'))}</h3></div><span class="badge system">${esc(t('settings.security_badge'))}</span></div>
            <p class="settings-note">${t('settings.security_text')}</p>
            <p class="settings-note" style="margin-top:8px">${t('settings.data_text')}</p>
            <p class="settings-note" style="margin-top:8px">${t('settings.license_text')}</p>
          </section>
        </div>
      </div>`;
  }

  // ---------------------------------------------------------------------------
  // Roteamento / render
  // ---------------------------------------------------------------------------
  function currentPageFromHash() {
    const id = location.hash.replace(/^#\/?/, '') || 'dashboard';
    return PAGES.some((p) => p.id === id) ? id : 'dashboard';
  }

  function renderPage() {
    if (!state.localeReady) return;
    renderNav();
    updateSidebar();
    updateConnPill();
    switch (state.page) {
      case 'dashboard': renderDashboard(); break;
      case 'events': renderEventsPage(); break;
      case 'rules': renderRulesPage(); break;
      case 'simulator': renderSimulatorPage(); break;
      case 'gifts': renderGiftsPage(); break;
      case 'viewers': renderViewersPage(); break;
      case 'music': renderMusicPage(); break;
      case 'settings': renderSettingsPage(); break;
      default: renderDashboard();
    }
  }

  async function loadPageData(page) {
    try {
      if (page === 'rules') {
        state.rules = await api('/rules');
        if (state.page === 'rules') renderRulesList();
      } else if (page === 'events') {
        state.events = await api('/events?limit=500');
        if (state.page === 'events') renderEventsList();
      } else if (page === 'gifts') {
        state.gifts = await api('/gifts');
        if (state.page === 'gifts') renderGiftsPage();
      } else if (page === 'viewers') {
        state.viewers = await api('/viewers');
        if (state.page === 'viewers') renderViewersPage();
      } else if (page === 'music') {
        state.music = await api('/music');
        if (state.page === 'music') updateMusicUI();
      } else if (page === 'settings') {
        state.config = await api('/config');
        if (state.page === 'settings') renderSettingsPage();
      }
    } catch (err) { toast(err.message, 'error'); }
  }

  function onRoute() {
    const page = currentPageFromHash();
    if (!state.localeReady || page === state.page) return;
    closeModal();
    state.page = page;
    renderPage();
    loadPageData(page);
    window.scrollTo(0, 0);
  }

  // ---------------------------------------------------------------------------
  // Ações
  // ---------------------------------------------------------------------------
  async function onClick(ev) {
    const el = ev.target.closest('[data-action]');
    if (!el) return;
    const action = el.dataset.action;
    switch (action) {
      case 'copy':
        ev.preventDefault();
        await copyText(el.dataset.copy || '', el);
        break;
      case 'provider': selectProvider(el.dataset.provider); break;
      case 'connect': await connectOrDisconnect(); break;
      case 'sim-gift':
        await simulateEvent({ type: 'gift', username: pickSimUser(), gift_name: el.dataset.gift, quantity: Number(el.dataset.qty || 1) });
        break;
      case 'sim-quick': {
        const kind = el.dataset.kind;
        const user = $('#sim-user') ? currentSimUser() : pickSimUser();
        const payload = { type: kind, username: user };
        if (kind === 'like') payload.count = Number(el.dataset.count || 1);
        await simulateEvent(payload);
        break;
      }
      case 'event-filter':
        state.eventFilter = el.dataset.filter;
        $$('#event-chips .chip').forEach((c) => c.classList.toggle('active', c.dataset.filter === state.eventFilter));
        renderEventsList();
        break;
      case 'events-pause': toggleEventsPause(); break;
      case 'events-clear': await clearEvents(); break;
      case 'rule-new': openRuleModal(null); break;
      case 'rule-edit': {
        const rule = state.rules.find((r) => r.id === el.dataset.id);
        if (rule) openRuleModal(rule);
        break;
      }
      case 'rule-delete': await deleteRule(el.dataset.id); break;
      case 'rule-add-action':
        syncRuleDraftFromForm();
        if (!state.ruleDraft) break;
        if (state.ruleDraft.actions.length >= 8) { toast(t('toast.max_actions'), 'error'); break; }
        state.ruleDraft.actions.push({ action: 'spawn', target: '', amount: 1, text: '' });
        renderActionRows();
        break;
      case 'rule-remove-action': {
        syncRuleDraftFromForm();
        const row = el.closest('[data-action-row]');
        const index = Number(row?.dataset.index);
        if (!state.ruleDraft) break;
        if (state.ruleDraft.actions.length <= 1) { toast(t('toast.min_actions'), 'error'); break; }
        if (Number.isInteger(index)) {
          state.ruleDraft.actions.splice(index, 1);
          renderActionRows();
        }
        break;
      }
      case 'modal-close':
        if (el.classList.contains('modal-backdrop') && ev.target !== el) break;
        closeModal();
        break;
      case 'sim-gift-pick': selectGiftChoice(el.dataset.gift); break;
      case 'music-prev': await musicAction('prev'); break;
      case 'music-toggle': await musicAction('toggle'); break;
      case 'music-next': await musicAction('next'); break;
      case 'music-stop': await musicAction('stop'); break;
      case 'music-play-index': await musicAction('play', Number(el.dataset.index)); break;
      case 'music-remove': await removeTrack(el.dataset.id); break;
      case 'music-upload-btn': $('#music-file')?.click(); break;
      case 'music-refresh':
        try { state.music = await api('/music'); updateMusicUI(); toast(t('music.updated')); } catch (err) { toast(err.message, 'error'); }
        break;
      default: break;
    }
  }

  async function onSubmit(ev) {
    const form = ev.target.closest('form');
    if (!form) return;
    ev.preventDefault();

    if (form.id === 'rule-form') { await submitRuleForm(); return; }

    if (form.dataset.form === 'quick-chat') {
      const input = $('#quick-chat-input');
      const message = (input?.value || '').trim();
      if (!message) return;
      await simulateEvent({ type: 'chat', username: pickSimUser(), message });
      if (input) input.value = '';
      return;
    }

    if (form.dataset.simForm) {
      const kind = form.dataset.simForm;
      const user = currentSimUser();
      if (kind === 'gift') {
        const name = ($('#sim-gift-name')?.value || '').trim();
        const qty = Number($('#sim-gift-qty')?.value) || 1;
        if (!name) { toast(t('sim.err_gift'), 'error'); return; }
        if (qty < 1) { toast(t('sim.err_qty'), 'error'); return; }
        await simulateEvent({ type: 'gift', username: user, gift_name: name, quantity: qty, combo_completed: !!$('#sim-combo')?.checked });
      } else if (kind === 'chat') {
        const input = $('#sim-chat-input');
        const message = (input?.value || '').trim();
        if (!message) { toast(t('sim.err_chat'), 'error'); return; }
        await simulateEvent({ type: 'chat', username: user, message });
        if (input) input.value = '';
      } else if (kind === 'like') {
        const count = Number($('#sim-like-count')?.value) || 1;
        if (count < 1) { toast(t('sim.err_likes'), 'error'); return; }
        await simulateEvent({ type: 'like', username: user, count });
      } else if (kind === 'viewers') {
        const viewers = Number($('#sim-viewers')?.value) || 0;
        const totalRaw = $('#sim-total-viewers')?.value;
        const payload = { type: 'viewer_count', viewers };
        if (totalRaw !== '' && totalRaw != null) payload.total_viewers = Number(totalRaw) || viewers;
        await simulateEvent(payload);
      }
      return;
    }

    if (form.dataset.form === 'music-add-path') {
      const input = $('#music-path-input');
      const path = (input?.value || '').trim();
      if (!path) { toast(t('music.need_path'), 'error'); return; }
      try {
        state.music = await api('/music/tracks', { method: 'POST', body: JSON.stringify({ path }) });
        if (input) input.value = '';
        updateMusicUI();
        toast(t('music.added'), 'success');
      } catch (err) { toast(err.message, 'error'); }
      return;
    }

    if (form.dataset.form === 'settings') {
      const fd = new FormData(form);
      const cfg = {
        ...state.config,
        language: String(fd.get('language') || state.lang),
        brand_name: String(fd.get('brand_name') || '').trim(),
        brand_tagline: String(fd.get('brand_tagline') || '').trim(),
        tiktok_signer_url: String(fd.get('tiktok_signer_url') || '').trim(),
        tiktok_user_agent: String(fd.get('tiktok_user_agent') || '').trim(),
        auto_connect_provider: String(fd.get('auto_connect_provider') || ''),
        auto_connect_channel: String(fd.get('auto_connect_channel') || '').trim(),
      };
      try {
        const saved = await api('/config', { method: 'PUT', body: JSON.stringify(cfg) });
        const langChanged = saved.language !== state.lang;
        state.config = saved;
        if (langChanged) {
          await loadLocale(saved.language, { render: false });
          closeModal();
          renderPage();
        } else {
          applyBranding();
        }
        toast(t('settings.saved_toast'), 'success');
        const savedEl = $('#cfg-saved');
        if (savedEl) { savedEl.textContent = t('settings.saved_now'); setTimeout(() => { const el = $('#cfg-saved'); if (el) el.textContent = ''; }, 2500); }
      } catch (err) { toast(err.message, 'error'); }
      return;
    }
  }

  function onChange(ev) {
    const el = ev.target;
    if (el.id === 'lang-select') { changeLanguage(el.value); return; }
    if (el.matches('[data-rule-toggle]')) { toggleRule(el.dataset.ruleToggle, el.checked); return; }
    if (el.id === 'rule-trigger') { syncRuleDraftFromForm(); updateRuleFormHints(); return; }
    if (el.id === 'music-enabled') { musicAction(el.checked ? 'enable' : 'disable'); return; }
    if (el.id === 'music-volume') {
      const pct = Number(el.value) || 0;
      el.style.setProperty('--fill', `${pct}%`);
      api('/music/volume', { method: 'PUT', body: JSON.stringify({ volume: pct / 100 }) })
        .then((m) => { state.music = m; updateMusicUI(); })
        .catch((err) => toast(err.message, 'error'));
      return;
    }
    if (el.id === 'music-file') { uploadMusicFiles(el.files); el.value = ''; return; }
  }

  function onInput(ev) {
    const el = ev.target;
    if (el.id === 'conn-channel') { state.uiChannel = el.value; return; }
    if (el.id === 'conn-room') { state.uiRoom = el.value; return; }
    if (el.id === 'sim-user') { state.uiSimUser = el.value; return; }
    if (el.id === 'sim-gift-name') { highlightGiftChoice(el.value.trim()); return; }
    if (el.id === 'events-search') { state.eventSearch = el.value; renderEventsList(); return; }
    if (el.id === 'gifts-search') { state.viewState.giftsQuery = el.value; renderGiftsList(); return; }
    if (el.id === 'viewers-search') { state.viewState.viewersQuery = el.value; renderViewersTable(); return; }
    if (el.id === 'music-volume') { el.style.setProperty('--fill', `${Number(el.value) || 0}%`); return; }
  }

  function onKeyDown(ev) {
    if (ev.key === 'Escape' && $('#modal-root').innerHTML) closeModal();
  }

  async function copyText(text, el) {
    try {
      await navigator.clipboard.writeText(text);
    } catch {
      const ta = document.createElement('textarea');
      ta.value = text; ta.style.position = 'fixed'; ta.style.opacity = '0';
      document.body.appendChild(ta); ta.select();
      try { document.execCommand('copy'); } catch { /* clipboard bloqueado */ }
      ta.remove();
    }
    el.classList.add('copied');
    setTimeout(() => el.classList.remove('copied'), 1200);
    toast(t('common.copied'), 'success');
  }

  function toast(message, kind = 'info') {
    const root = $('#toast-root');
    if (!root) return;
    const el = document.createElement('div');
    el.className = `toast ${kind}`;
    const ico = kind === 'error' ? '⚠️' : kind === 'success' ? '✓' : 'ℹ️';
    el.innerHTML = `<span class="t-ico">${ico}</span><span>${esc(message)}</span>`;
    root.appendChild(el);
    setTimeout(() => { el.classList.add('leaving'); setTimeout(() => el.remove(), 220); }, 3400);
  }

  // ---------------------------------------------------------------------------
  // Tick periódico
  // ---------------------------------------------------------------------------
  async function tick() {
    if (document.hidden || !state.localeReady) return;
    tickCount++;
    if (tickCount % 2 === 0) {
      try { applyStatus(await api('/status')); } catch { /* servidor momentaneamente indisponível */ }
    }
    if (state.page === 'music') {
      try { state.music = await api('/music'); updateMusicUI(); } catch { /* ignora */ }
    }
    if (state.page === 'gifts' && tickCount % 4 === 0) {
      try { state.gifts = await api('/gifts'); if (document.activeElement?.id !== 'gifts-search') renderGiftsList(); } catch { /* ignora */ }
    }
    if (state.page === 'viewers' && tickCount % 4 === 0) {
      try { state.viewers = await api('/viewers'); if (document.activeElement?.id !== 'viewers-search') renderViewersTable(); } catch { /* ignora */ }
    }
  }

  // ---------------------------------------------------------------------------
  // Boot
  // ---------------------------------------------------------------------------
  async function boot() {
    state.page = currentPageFromHash();
    document.addEventListener('click', onClick);
    document.addEventListener('submit', onSubmit);
    document.addEventListener('change', onChange);
    document.addEventListener('input', onInput);
    document.addEventListener('keydown', onKeyDown);
    window.addEventListener('hashchange', onRoute);
    connectWS();

    try {
      const config = await api('/config');
      state.config = config;
      await loadLocale(config.language || 'en', { render: false });
      const [status, rules, events, music, gifts, viewers] = await Promise.all([
        api('/status'), api('/rules'), api('/events?limit=500'), api('/music'), api('/gifts'), api('/viewers'),
      ]);
      state.status = status;
      state.rules = rules || [];
      state.events = events || [];
      state.music = music;
      state.gifts = gifts || [];
      state.viewers = viewers || [];
      applyInitialConnection();
    } catch (err) {
      if (!state.localeReady) {
        try { await loadLocale('en', { render: false }); } catch { /* sem servidor */ }
      }
      toast(t('toast.initial_error', { error: err.message }), 'error');
    }
    applyBranding();
    renderPage();
    updateSidebar();
    if (state.status) { applyStatus(state.status); }
    setInterval(tick, 1000);
  }

  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', boot);
  else boot();
})();

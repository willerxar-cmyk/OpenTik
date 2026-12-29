/* OpenTik Studio — painel local (JS sem dependências, sem build). */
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
    return n.toLocaleString('pt-BR');
  };
  const fmtTime = (ms) => {
    const total = Math.max(0, Math.floor((Number(ms) || 0) / 1000));
    const minutes = Math.floor(total / 60);
    const seconds = total % 60;
    return `${minutes}:${String(seconds).padStart(2, '0')}`;
  };
  const clock = (ts) => {
    if (!ts) return '';
    try { return new Date(ts).toLocaleTimeString('pt-BR', { hour12: false }); } catch { return ''; }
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
    { id: 'dashboard', label: 'Dashboard', sub: 'Visão geral da live em tempo real', icon: 'dashboard' },
    { id: 'events', label: 'Eventos', sub: 'Monitor do fluxo normalizado de interações', icon: 'events' },
    { id: 'rules', label: 'Regras', sub: 'Automações: gatilho → condições → ações', icon: 'rules' },
    { id: 'simulator', label: 'Simulador', sub: 'Teste presentes, chat e curtidas sem transmitir', icon: 'simulator' },
    { id: 'gifts', label: 'Presentes', sub: 'Catálogo dinâmico e contagem recebida', icon: 'gifts' },
    { id: 'viewers', label: 'Espectadores', sub: 'Ranking, pontos e contribuições da plateia', icon: 'viewers' },
    { id: 'music', label: 'Música', sub: 'Player local do streamer — fora da live', icon: 'music' },
    { id: 'settings', label: 'Configurações', sub: 'Provedores, API local e segurança', icon: 'settings' },
  ];

  const PROVIDERS = {
    tiktok: { label: 'TikTok LIVE', pill: 'TikTok', placeholder: '@seucanal ou link da live', channelLabel: 'Canal do TikTok' },
    simulator: { label: 'Simulador', pill: 'Simulador', placeholder: 'simulador local (sem live real)', channelLabel: 'Rótulo do simulador (opcional)' },
    relay: { label: 'Relay WS', pill: 'Relay', placeholder: 'ws://localhost:9000', channelLabel: 'URL do WebSocket relay' },
  };

  const TRIGGERS = {
    gift: { label: 'Presente', ico: '🎁' },
    chat: { label: 'Comentário', ico: '💬' },
    like: { label: 'Curtidas', ico: '❤️' },
    follow: { label: 'Novo seguidor', ico: '👤' },
    share: { label: 'Compartilhamento', ico: '↗' },
    subscribe: { label: 'Inscrição', ico: '⭐' },
    join: { label: 'Entrada na live', ico: '👋' },
  };

  const ACTIONS = {
    spawn: 'Invocar',
    damage: 'Dano',
    heal: 'Curar',
    give_coins: 'Dar moedas',
    command: 'Comando',
    overlay: 'Overlay',
    sound: 'Som',
    chat_reply: 'Responder no chat',
    custom: 'Custom',
  };

  const GIFT_EMOJI = {
    rose: '🌹', doughnut: '🍩', donut: '🍩', lion: '🦁', galaxy: '🌌', "galaxy's bestest": '✨',
    'galaxy globe': '🌍', tiktok: '🎵', 'ice cream cone': '🍦', confetti: '🎉', hearts: '💖',
    'my first rose': '🌹', 'rosa nebula': '🌺', diamond: '💎', 'party laser': '🔦',
  };
  const giftEmoji = (name) => GIFT_EMOJI[String(name || '').toLowerCase().trim()] || '🎁';
  const pickSimUser = () => ['DragonSlayer', 'Nova99', 'ShadowKnight', 'Hela', 'LunaDev', 'PixelFox'][Math.floor(Math.random() * 6)];
  const currentSimUser = () => ($('#sim-user')?.value.trim()) || 'sim_player';

  // ---------------------------------------------------------------------------
  // Estado
  // ---------------------------------------------------------------------------
  const state = {
    page: 'dashboard',
    status: null, rules: [], events: [], gifts: [], viewers: [], music: null, config: null,
    ws: null, wsConnected: false, wsRetry: 0,
    uiProvider: 'tiktok', uiChannel: '', uiRoom: '', uiSimUser: 'sim_player',
    initialApplied: false,
    eventsPaused: false, newWhilePaused: 0, eventFilter: 'all', eventSearch: '',
    editingRuleId: null, ruleDraft: null,
    viewState: { giftsQuery: '', viewersQuery: '' },
  };
  let tickCount = 0;

  // ---------------------------------------------------------------------------
  // API / WebSocket
  // ---------------------------------------------------------------------------
  async function api(path, options = {}) {
    const headers = { ...(options.headers || {}) };
    if (options.body && !(options.body instanceof FormData) && !headers['Content-Type']) headers['Content-Type'] = 'application/json';
    const res = await fetch(`/api/v1${path}`, { ...options, headers });
    let data = null;
    try { data = await res.json(); } catch { /* resposta vazia */ }
    if (!res.ok) throw new Error((data && data.error) || `Erro HTTP ${res.status}`);
    return data;
  }

  function connectWS() {
    if (state.ws && (state.ws.readyState === 0 || state.ws.readyState === 1)) return;
    const proto = location.protocol === 'https:' ? 'wss' : 'ws';
    let ws;
    try { ws = new WebSocket(`${proto}://${location.host}/ws`); } catch { return; }
    state.ws = ws;
    ws.onopen = () => { state.wsConnected = true; state.wsRetry = 0; renderWsIndicator(); };
    ws.onmessage = (ev) => {
      let msg; try { msg = JSON.parse(ev.data); } catch { return; }
      handleServerMessage(msg);
    };
    ws.onclose = () => {
      state.wsConnected = false; renderWsIndicator();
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
        if (Array.isArray(data.rules)) { state.rules = data.rules; if (state.page === 'rules') renderRulesList(); }
        if (data.music) { state.music = data.music; if (state.page === 'music') updateMusicUI(); }
        applyInitialConnection();
        break;
      case 'event': handleIncomingEvent(data); break;
      case 'status': applyStatus(data); break;
      case 'rules':
        if (Array.isArray(data)) { state.rules = data; if (state.page === 'rules') renderRulesList(); }
        break;
      case 'music':
        state.music = data; if (state.page === 'music') updateMusicUI();
        break;
      case 'ack':
        if (data && data.ok === false && data.command !== 'lagged') toast(`${data.command}: ${data.error || 'falhou'}`, 'error');
        break;
      case 'pong': break;
      default: break;
    }
  }

  function applyStatus(st) {
    if (!st) return;
    state.status = st;
    updateSidebar();
    updateConnUI();
    updateStatCards();
    updateConnPill();
  }

  function applyInitialConnection() {
    if (state.initialApplied) return;
    const c = state.status && state.status.connection;
    if (c && c.provider) {
      state.uiProvider = PROVIDERS[c.provider] ? c.provider : 'tiktok';
      if (c.state !== 'disconnected' && c.channel && c.provider !== 'simulator') state.uiChannel = c.channel;
    }
    state.initialApplied = true;
  }

  // ---------------------------------------------------------------------------
  // Chrome (sidebar, topbar)
  // ---------------------------------------------------------------------------
  function updatePageTitle() {
    const meta = PAGES.find((p) => p.id === state.page) || PAGES[0];
    $('#page-title').textContent = meta.label;
    $('#page-subtitle').textContent = meta.sub;
  }

  function renderNav() {
    $('#nav').innerHTML = PAGES.map((p) => `<a class="nav-item ${p.id === state.page ? 'active' : ''}" href="#/${p.id}" data-page="${p.id}">${icon(p.icon)}<span>${p.label}</span></a>`).join('');
    updatePageTitle();
    document.title = `${PAGES.find((p) => p.id === state.page)?.label || 'Studio'} · OpenTik`;
  }

  function updateSidebar() {
    const srv = state.status && state.status.server;
    if (srv) {
      const ws = $('#side-ws'); if (ws) ws.textContent = srv.ws_url;
      const ver = $('#side-version'); if (ver) ver.textContent = `v${srv.version}`;
    }
    renderWsIndicator();
  }

  function renderWsIndicator() {
    const dot = $('#ws-dot'), label = $('#ws-label'), led = $('#side-led');
    if (dot) dot.className = `dot ${state.wsConnected ? 'on' : 'off'}`;
    if (label) label.textContent = state.wsConnected ? 'transporte em tempo real ativo' : 'reconectando…';
    if (led) led.className = `mini-led ${state.wsConnected ? 'on' : ''}`;
  }

  function connClasses(c) {
    if (!c) return { cls: '', label: 'Desconectado' };
    if (c.state === 'connected') return { cls: 'on', label: 'Conectado' };
    if (c.state === 'connecting') return { cls: 'warn', label: 'Conectando…' };
    if (c.state === 'reconnecting') return { cls: 'warn', label: 'Reconectando…' };
    if (c.state === 'error') return { cls: 'err', label: 'Erro' };
    return { cls: '', label: 'Desconectado' };
  }

  function updateConnPill() {
    const pill = $('#conn-pill'), text = $('#conn-pill-text');
    if (!pill || !text) return;
    const c = state.status && state.status.connection;
    const info = connClasses(c);
    pill.className = `conn-pill ${info.cls}`;
    const p = c && PROVIDERS[c.provider] ? PROVIDERS[c.provider].pill : '';
    text.textContent = c && c.provider && c.state !== 'disconnected' ? `${info.label}${p ? ` · ${p}` : ''}` : info.label;
  }

  function updateConnUI() {
    const c = (state.status && state.status.connection) || { state: 'disconnected', provider: '', channel: '', room_id: '', reconnects: 0, error: null };
    const info = connClasses(c);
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
      btnText.textContent = active ? (c.state === 'connecting' ? 'Cancelar' : 'Desconectar') : 'Conectar';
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
        meta.innerHTML = '<div class="meta-item"><span class="meta-label">Status</span><span class="meta-value">Aguardando conexão</span></div><div class="meta-item"><span class="meta-label">Dica</span><span class="meta-value">Use o simulador para testar</span></div>';
      } else {
        const since = c.since ? clock(c.since) : '—';
        meta.innerHTML = `
          <div class="meta-item"><span class="meta-label">Provedor</span><span class="meta-value">${esc(PROVIDERS[c.provider]?.label || c.provider)}</span></div>
          <div class="meta-item"><span class="meta-label">Canal</span><span class="meta-value">${esc(c.channel || '—')}</span></div>
          <div class="meta-item"><span class="meta-label">Sala</span><span class="meta-value">${esc(c.room_id || '—')}</span></div>
          <div class="meta-item"><span class="meta-label">Conectado desde</span><span class="meta-value">${esc(since)}</span></div>
          <div class="meta-item"><span class="meta-label">Reconexões</span><span class="meta-value">${fmt(c.reconnects || 0)}</span></div>`;
      }
    }
    updateConnNote();
  }

  function updateConnNote() {
    const note = $('#conn-provider-note');
    if (!note) return;
    const p = state.uiProvider;
    if (p === 'tiktok') note.textContent = 'O Webcast do TikTok costuma exigir assinatura anti-bot; configure um assinante em Configurações se o handshake falhar.';
    else if (p === 'simulator') note.textContent = 'Eventos 100% locais: ideal para testar regras e plugins sem abrir uma live.';
    else note.textContent = 'Conecta a qualquer WebSocket que envie JSON no formato OpenTik ou compatível com TikFinity.';
  }

  function updateConnButtonForProvider() {
    const btnText = $('#conn-btn-text');
    if (!btnText) return;
    const c = state.status && state.status.connection;
    const active = c && ['connecting', 'connected', 'reconnecting'].includes(c.state);
    if (!active) btnText.textContent = 'Conectar';
  }

  function selectProvider(provider) {
    if (!PROVIDERS[provider]) return;
    state.uiProvider = provider;
    $$('.seg-btn').forEach((b) => b.classList.toggle('active', b.dataset.provider === provider));
    const label = $('#conn-channel-label'), input = $('#conn-channel'), roomWrap = $('#conn-room-wrap');
    if (label) label.textContent = PROVIDERS[provider].channelLabel;
    if (input) input.placeholder = PROVIDERS[provider].placeholder;
    if (roomWrap) roomWrap.hidden = provider !== 'tiktok';
    updateConnNote();
    updateConnButtonForProvider();
  }

  async function connectOrDisconnect() {
    const c = state.status && state.status.connection;
    const active = c && ['connecting', 'connected', 'reconnecting'].includes(c.state);
    if (active) {
      try {
        await api('/disconnect', { method: 'POST' });
        toast('Conexão encerrada.', 'success');
      } catch (err) { toast(err.message, 'error'); }
      return;
    }
    const provider = state.uiProvider;
    let channel = (state.uiChannel || '').trim();
    if (provider === 'simulator') channel = 'simulator';
    if (!channel) { toast(provider === 'relay' ? 'Informe a URL ws:// ou wss:// do relay.' : 'Informe o canal (ex.: @seucanal).', 'error'); return; }
    const payload = { provider, channel };
    if (provider === 'tiktok' && state.uiRoom.trim()) payload.room_id = state.uiRoom.trim();
    try {
      const res = await api('/connect', { method: 'POST', body: JSON.stringify(payload) });
      if (state.status) state.status.connection = res;
      updateConnUI(); updateConnPill();
      toast(provider === 'simulator' ? 'Modo simulador ativado.' : 'Conexão iniciada…', 'success');
    } catch (err) {
      const errEl = $('#conn-error');
      if (errEl) { errEl.hidden = false; errEl.textContent = err.message; }
      toast(err.message, 'error');
    }
  }

  // ---------------------------------------------------------------------------
  // Eventos
  // ---------------------------------------------------------------------------
  function eventInfo(e) {
    const user = e.display_name || e.username || 'Espectador';
    const handle = e.username ? `@${e.username}` : '';
    const source = e.source ? ` · ${e.source}` : '';
    switch (e.type) {
      case 'gift': {
        const qty = e.quantity ?? e.repeat_count ?? 1;
        const d = e.diamonds ?? 0;
        const completed = e.combo_completed !== false;
        return {
          cls: 'gift', icon: giftEmoji(e.gift_name),
          title: `<b>${esc(user)}</b> enviou ${giftEmoji(e.gift_name)} <b>${esc(e.gift_name || 'Presente')}</b> <span class="qty">×${fmt(qty)}</span>${completed ? '' : ' <span class="event-sub">combo em andamento</span>'}`,
          sub: `${esc(handle || 'sem usuário')} · ${fmt(d)} 💎 por unidade · +${fmt(d * qty)} diamantes${source}`,
        };
      }
      case 'chat':
        return { cls: 'chat', icon: '💬', title: `<b>${esc(user)}</b>: <span class="cmd">${esc(e.message || '')}</span>`, sub: `${esc(handle || 'chat')}${source}` };
      case 'like':
        return { cls: 'like', icon: '❤️', title: `<b>${esc(user)}</b> curtiu <span class="qty">+${fmt(e.count ?? 1)}</span>`, sub: `${esc(handle || 'curtidas')} · total ${fmt(e.total_likes ?? 0)} curtidas${source}` };
      case 'follow':
        return { cls: 'follow', icon: '👤', title: `<b>${esc(user)}</b> seguiu o canal`, sub: `${esc(handle || 'novo seguidor')}${source}` };
      case 'share':
        return { cls: 'share', icon: '↗', title: `<b>${esc(user)}</b> compartilhou a live`, sub: `${esc(handle || 'compartilhamento')}${source}` };
      case 'subscribe':
        return { cls: 'subscribe', icon: '⭐', title: `<b>${esc(user)}</b> fez uma inscrição`, sub: `${esc(handle || 'inscrição')} · mês ${fmt(e.sub_month ?? 1)}${source}` };
      case 'join':
        return { cls: 'join', icon: '👋', title: `<b>${esc(user)}</b> entrou na live`, sub: `${esc(handle || 'entrada')}${source}` };
      case 'viewer_count':
        return { cls: 'viewer_count', icon: '👁', title: `Plateia agora: <b>${fmt(e.viewers ?? 0)}</b>`, sub: `Total de espectadores: ${fmt(e.total_viewers ?? e.viewers ?? 0)}${source}` };
      case 'action': {
        const label = ACTIONS[e.action] || e.action || 'Ação';
        const target = e.target ? ` <span class="cmd">${esc(e.target)}</span>` : '';
        const amount = e.amount != null && e.amount !== 0 ? ` <span class="qty">×${fmt(e.amount)}</span>` : '';
        return {
          cls: 'action', icon: '⚡',
          title: `<b>${esc(label)}</b>${target}${amount}`,
          sub: `Regra “${esc(e.rule_name || '—')}”${e.username ? ` · por ${esc(handle)}` : ''}${e.text ? ` · ${esc(e.text)}` : ''}`,
        };
      }
      case 'system':
        return { cls: 'system', icon: '🛰', title: `<b>Sistema</b> ${esc(e.detail || 'Evento interno')}`, sub: `origem: ${esc(e.source || 'api')}` };
      default:
        return { cls: 'system', icon: '•', title: `<b>${esc(e.type || 'evento')}</b>`, sub: `${esc(handle)}${source}` };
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
  function statCard(key, label, tone, ico, initialSub) {
    return `<div class="stat-card tone-${tone}">
      <div class="stat-ico">${ico}</div>
      <div class="stat-label">${label}</div>
      <div class="stat-value" data-stat="${key}">0</div>
      <div class="stat-sub" data-stat-sub="${key}">${esc(initialSub)}</div>
    </div>`;
  }

  function renderDashboard() {
    const activeProv = state.uiProvider;
    const meta = PROVIDERS[activeProv] || PROVIDERS.tiktok;
    $('#view').innerHTML = `
      <div class="dash-grid">
        <section class="card conn-card">
          <div class="conn-head">
            <div>
              <span class="eyebrow">Conexão ao vivo</span>
              <h2>Conecte sua live</h2>
              <p>Transforme presentes, chat, curtidas e seguidores em eventos e ações no jogo — direto do TikTok LIVE para o seu engine.</p>
            </div>
            <span class="conn-badge" id="conn-badge"><span class="dot"></span><span id="conn-badge-text">Desconectado</span></span>
          </div>
          <div class="seg" role="group" aria-label="Provedor de eventos">
            ${Object.entries(PROVIDERS).map(([id, p]) => `<button type="button" class="seg-btn ${activeProv === id ? 'active' : ''}" data-action="provider" data-provider="${id}"><span class="seg-dot"></span>${esc(p.label)}</button>`).join('')}
          </div>
          <div class="conn-form">
            <div class="field full">
              <label for="conn-channel" id="conn-channel-label">${esc(meta.channelLabel)}</label>
              <input class="input" id="conn-channel" value="${esc(state.uiChannel)}" placeholder="${esc(meta.placeholder)}" autocomplete="off" spellcheck="false">
            </div>
            <div class="field ${activeProv === 'tiktok' ? '' : 'full'}" id="conn-room-wrap" ${activeProv === 'tiktok' ? '' : 'hidden'}>
              <label for="conn-room">room_id (opcional)</label>
              <input class="input" id="conn-room" value="${esc(state.uiRoom)}" placeholder="detectado automaticamente" autocomplete="off" spellcheck="false">
            </div>
          </div>
          <div class="conn-actions">
            <button type="button" class="btn primary" id="conn-btn" data-action="connect">${icon('plug')} <span id="conn-btn-text">Conectar</span></button>
            <span class="conn-note" id="conn-provider-note" style="margin:0"></span>
          </div>
          <div class="conn-error" id="conn-error" hidden></div>
          <div class="conn-meta" id="conn-meta"></div>
        </section>

        <section class="card">
          <div class="card-head">
            <div><span class="eyebrow">Integração</span><h3 class="card-title" style="margin-top:4px">API local em tempo real</h3><p class="card-desc">Aberto automaticamente ao iniciar o servidor.</p></div>
          </div>
          ${apiEndpointsHTML()}
          <p class="api-foot">Plugins <b>Godot</b>, <b>Unity</b> e <b>Unreal</b> conectam direto nesse WebSocket. Eventos chegam normalizados e as ações das regras saem como <code>type: "action"</code>.</p>
        </section>

        <section class="stats-grid">
          ${statCard('viewers', 'Espectadores', 'mint', '👥', '0 únicos')}
          ${statCard('events_per_minute', 'Eventos / min', 'pink', '⚡', '0 no total')}
          ${statCard('gifts', 'Presentes', 'amber', '🎁', 'combo concluído')}
          ${statCard('diamonds', 'Diamantes', 'violet', '💎', 'recebidos')}
          ${statCard('likes', 'Curtidas', 'pink', '❤️', 'contabilizadas')}
          ${statCard('follows', 'Seguidores', 'blue', '＋', 'novos seguidores')}
          ${statCard('actions_fired', 'Ações', 'green', '✦', 'ações disparadas')}
        </section>

        <section class="card feed-card">
          <div class="card-head">
            <div><h3 class="card-title">Monitor de eventos</h3><p class="card-desc">Últimos eventos normalizados recebidos pelo motor.</p></div>
            <a class="link-more" href="#/events">Ver todos →</a>
          </div>
          <div class="feed-wrap"><div id="dash-feed" class="event-list compact"></div></div>
        </section>

        <section class="card quick-card">
          <div class="card-head">
            <div><h3 class="card-title">Simulador rápido</h3><p class="card-desc">Dispare interações de teste sem abrir uma live.</p></div>
            <a class="link-more" href="#/simulator">Abrir simulador →</a>
          </div>
          <div class="preset-grid">
            <button type="button" class="preset-btn" data-action="sim-gift" data-gift="Rose" data-qty="1"><span class="pe">🌹</span><span class="pn"><b>Rose</b><small>1 💎 · invocar slime</small></span></button>
            <button type="button" class="preset-btn" data-action="sim-gift" data-gift="Doughnut" data-qty="1"><span class="pe">🍩</span><span class="pn"><b>Doughnut</b><small>30 💎 · curar 20 HP</small></span></button>
            <button type="button" class="preset-btn" data-action="sim-gift" data-gift="Lion" data-qty="1"><span class="pe">🦁</span><span class="pn"><b>Lion</b><small>29.999 💎 · invocar chefe</small></span></button>
            <button type="button" class="preset-btn" data-action="sim-gift" data-gift="Galaxy" data-qty="1"><span class="pe">🌌</span><span class="pn"><b>Galaxy</b><small>1.000 💎 · presente especial</small></span></button>
          </div>
          <div class="quick-sep"></div>
          <form class="inline-form" data-form="quick-chat">
            <input class="input" id="quick-chat-input" placeholder="Comentário: !fire" maxlength="500" autocomplete="off">
            <button class="btn primary small" type="submit">Enviar</button>
          </form>
          <div class="sim-actions-row">
            <button type="button" class="btn ghost small" data-action="sim-quick" data-kind="follow">＋ Seguir</button>
            <button type="button" class="btn ghost small" data-action="sim-quick" data-kind="share">↗ Compartilhar</button>
            <button type="button" class="btn ghost small" data-action="sim-quick" data-kind="like" data-count="100">❤️ +100 curtidas</button>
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
    const row = (cls, tag, url) => `<div class="endpoint ${cls}"><span class="tag">${tag}</span><code>${esc(url)}</code><button type="button" class="icon-btn" data-action="copy" data-copy="${esc(url)}" title="Copiar ${tag}">${icon('copy')}</button></div>`;
    return `<div class="api-list">${row('', 'REST', `${apiBase}/api/v1`)}${row('ws', 'WS', wsUrl)}${row('sse', 'SSE', sseUrl)}</div>`;
  }

  function renderDashFeed() {
    const feed = $('#dash-feed');
    if (!feed) return;
    const items = state.events.slice(-10).reverse();
    feed.innerHTML = items.length ? items.map(eventRowHTML).join('') : emptyHTML('Nenhum evento ainda', 'Use o simulador ao lado ou conecte uma live para começar.');
  }

  function updateStatCards() {
    const s = state.status && state.status.stats;
    if (!s) return;
    const set = (key, value, sub) => {
      const el = $(`[data-stat="${key}"]`); if (el) el.textContent = fmt(value);
      const sb = $(`[data-stat-sub="${key}"]`); if (sb && sub != null) sb.textContent = sub;
    };
    const viewers = s.viewers_online > 0 ? s.viewers_online : s.unique_viewers;
    set('viewers', viewers, `${fmt(s.unique_viewers)} únicos · ${fmt(s.total_viewers)} total`);
    set('events_per_minute', s.events_per_minute, `${fmt(s.events_total)} eventos no total`);
    set('gifts', s.gifts, 'presentes completados');
    set('diamonds', s.diamonds, 'diamantes recebidos');
    set('likes', s.likes, 'curtidas contabilizadas');
    set('follows', s.follows, 'novos seguidores');
    set('actions_fired', s.actions_fired, 'ações disparadas');
  }

  // ---------------------------------------------------------------------------
  // Página: Eventos
  // ---------------------------------------------------------------------------
  const EVENT_FILTERS = [
    ['all', 'Todos'], ['gift', 'Presentes'], ['chat', 'Chat'], ['like', 'Curtidas'], ['follow', 'Seguidores'],
    ['share', 'Compartilhamentos'], ['subscribe', 'Inscrições'], ['join', 'Entradas'], ['viewer_count', 'Plateia'], ['action', 'Ações'], ['system', 'Sistema'],
  ];

  function renderEventsPage() {
    $('#view').innerHTML = `
      <div class="page-head">
        <div><h2>Monitor de eventos</h2><p>Fluxo normalizado em tempo real. Histórico em memória: até 500 eventos (chat não é gravado em disco).</p></div>
        <div class="page-actions">
          <button type="button" class="btn ghost small" id="events-pause" data-action="events-pause">${icon('pause')} <span id="events-pause-text">Pausar</span></button>
          <button type="button" class="btn danger small" data-action="events-clear">${icon('trash')} Limpar</button>
        </div>
      </div>
      <div class="toolbar">
        <div class="chips" id="event-chips">
          ${EVENT_FILTERS.map(([id, label]) => `<button type="button" class="chip ${state.eventFilter === id ? 'active' : ''}" data-action="event-filter" data-filter="${id}">${label}</button>`).join('')}
        </div>
        <span class="spacer"></span>
        <div class="input-wrap">${icon('search')}<input class="input" id="events-search" placeholder="Buscar usuário, presente, texto…" value="${esc(state.eventSearch)}" autocomplete="off"></div>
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
      : emptyHTML('Nenhum evento para mostrar', state.events.length ? 'Nenhum evento corresponde ao filtro ou à busca.' : 'Conecte uma live ou use o simulador para gerar eventos.');
    updatePauseUI();
  }

  function updatePauseUI() {
    const text = $('#events-pause-text');
    if (!text) return;
    if (state.eventsPaused) text.textContent = state.newWhilePaused > 0 ? `Retomar (${state.newWhilePaused} novos)` : 'Retomar';
    else text.textContent = 'Pausar';
    const btn = $('#events-pause');
    if (btn) { const svg = btn.querySelector('svg'); if (svg) svg.outerHTML = icon(state.eventsPaused ? 'play' : 'pause'); }
  }

  function toggleEventsPause() {
    state.eventsPaused = !state.eventsPaused;
    if (!state.eventsPaused) renderEventsList();
    else updatePauseUI();
  }

  async function clearEvents() {
    if (!confirm('Limpar o histórico de eventos em memória?')) return;
    try {
      await api('/events', { method: 'DELETE' });
      state.events = []; state.newWhilePaused = 0;
      renderEventsList();
      toast('Histórico limpo.', 'success');
    } catch (err) { toast(err.message, 'error'); }
  }

  // ---------------------------------------------------------------------------
  // Página: Regras
  // ---------------------------------------------------------------------------
  function renderRulesPage() {
    $('#view').innerHTML = `
      <div class="page-head">
        <div><h2>Regras de automação</h2><p>Cada regra combina um gatilho, um filtro opcional e uma ou mais ações. Salvas em <code>opentik-data/rules.json</code>.</p></div>
        <div class="page-actions">
          <span class="badge system" id="rules-count">0 regras</span>
          <button type="button" class="btn primary" data-action="rule-new">${icon('plus')} Nova regra</button>
        </div>
      </div>
      <div class="rules-grid" id="rules-list"></div>`;
    renderRulesList();
  }

  function filterDescription(r) {
    const f = (r.filter || '').trim();
    if (r.trigger === 'gift') {
      const parts = [f ? `presente <code>${esc(f)}</code>` : 'qualquer presente'];
      if ((r.min_quantity || 0) > 1) parts.push(`mínimo <code>${fmt(r.min_quantity)}</code>`);
      if (r.combo_each) parts.push('a cada tick do combo');
      return parts.join(' · ');
    }
    if (r.trigger === 'chat') return f ? `comentário <code>${esc(f)}</code>` : 'qualquer comentário';
    if (r.trigger === 'like') return `a cada <code>${fmt(r.min_quantity || 100)}</code> curtidas`;
    return 'qualquer espectador';
  }

  function ruleCardHTML(r) {
    const t = TRIGGERS[r.trigger] || { label: r.trigger, ico: '•' };
    const pills = (r.actions || []).map((a) => {
      const label = ACTIONS[a.action] || a.action;
      const target = a.target ? ` <code>${esc(a.target)}</code>` : '';
      const amount = a.amount ? ` <span class="amt">×${fmt(a.amount)}</span>` : '';
      return `<span class="action-pill" title="${esc(a.text || '')}">${esc(label)}${target}${amount}</span>`;
    }).join('');
    const foot = [];
    foot.push(`<span>Gatilho <b style="color:var(--muted)">${esc(t.label)}</b></span>`);
    if (r.cooldown_ms > 0) foot.push(`<span>Cooldown ${fmt(r.cooldown_ms)} ms</span>`);
    foot.push(`<span>${(r.actions || []).length} ${(r.actions || []).length === 1 ? 'ação' : 'ações'}</span>`);
    return `<article class="rule-card ${r.enabled ? '' : 'disabled'}" data-rule-id="${esc(r.id)}">
      <div class="rule-top">
        <span class="badge ${esc(r.trigger)}">${t.ico} ${esc(t.label)}</span>
        <div class="rule-tools">
          <label class="switch" title="${r.enabled ? 'Desativar regra' : 'Ativar regra'}"><input type="checkbox" data-rule-toggle="${esc(r.id)}" ${r.enabled ? 'checked' : ''} aria-label="Ativar regra ${esc(r.name)}"><span></span></label>
          <button type="button" class="icon-btn" data-action="rule-edit" data-id="${esc(r.id)}" title="Editar regra">${icon('edit')}</button>
          <button type="button" class="icon-btn danger" data-action="rule-delete" data-id="${esc(r.id)}" title="Excluir regra">${icon('trash')}</button>
        </div>
      </div>
      <h3 class="rule-name">${esc(r.name)}</h3>
      <div class="rule-filter">${filterDescription(r)}</div>
      <div class="rule-flow">${pills}</div>
      <div class="rule-foot">${foot.join('<span class="dot-sep"></span>')}</div>
    </article>`;
  }

  function renderRulesList() {
    const wrap = $('#rules-list');
    if (!wrap) return;
    const count = $('#rules-count');
    if (count) count.textContent = `${state.rules.length} ${state.rules.length === 1 ? 'regra' : 'regras'}`;
    if (!state.rules.length) {
      wrap.innerHTML = `<div class="empty" style="grid-column:1/-1"><strong>Nenhuma regra configurada</strong>Clique em “Nova regra” para transformar interações da live em ações no jogo.</div>`;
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
            <div><span class="eyebrow">Editor de automação</span><h2 id="rule-modal-title">${rule ? 'Editar regra' : 'Nova regra'}</h2></div>
            <button type="button" class="icon-btn" data-action="modal-close" aria-label="Fechar">${icon('x')}</button>
          </div>
          <div class="modal-body">
            <form id="rule-form" novalidate>
              <div class="form-grid">
                <div class="field form-row">
                  <label for="rule-name">Nome da regra</label>
                  <input class="input" id="rule-name" data-rfield="name" maxlength="80" required value="${esc(d.name)}" placeholder="Ex.: Rosa → invocar slime" autocomplete="off">
                </div>
                <div class="field">
                  <label for="rule-trigger">Gatilho</label>
                  <select class="input" id="rule-trigger" data-rfield="trigger">
                    ${Object.entries(TRIGGERS).map(([id, t]) => `<option value="${id}" ${d.trigger === id ? 'selected' : ''}>${t.ico} ${esc(t.label)}</option>`).join('')}
                  </select>
                </div>
                <div class="field">
                  <label for="rule-filter" id="rule-filter-label">Filtro</label>
                  <input class="input" id="rule-filter" data-rfield="filter" maxlength="120" value="${esc(d.filter)}" autocomplete="off" spellcheck="false">
                  <span class="hint" id="rule-filter-hint"></span>
                </div>
                <div class="field">
                  <label for="rule-min" id="rule-min-label">Quantidade mínima</label>
                  <input class="input" id="rule-min" data-rfield="min_quantity" type="number" min="0" max="1000000000" step="1" value="${Number(d.min_quantity) || 0}">
                </div>
                <div class="field">
                  <label for="rule-cooldown">Cooldown (ms)</label>
                  <input class="input" id="rule-cooldown" data-rfield="cooldown_ms" type="number" min="0" max="3600000" step="50" value="${Number(d.cooldown_ms) || 0}">
                </div>
                <div class="field form-row">
                  <label class="check-line"><input type="checkbox" data-rfield="combo_each" ${d.combo_each ? 'checked' : ''}> Disparar a cada tick do combo (presentes), em vez de apenas ao completar</label>
                </div>
              </div>
              <div class="actions-editor">
                <div class="section-head">
                  <h3>Ações executadas</h3>
                  <button type="button" class="btn ghost small" data-action="rule-add-action">${icon('plus')} Adicionar ação</button>
                </div>
                <div class="action-row-head"><span>Ação</span><span>Alvo / comando</span><span>Valor</span><span>Texto (opcional)</span><span></span></div>
                <div class="actions-list" id="rule-actions"></div>
              </div>
              <div class="form-error" id="rule-form-error" hidden></div>
              <div class="modal-foot">
                <button type="button" class="btn ghost" data-action="modal-close">Cancelar</button>
                <button type="submit" class="btn primary" id="rule-save-btn">${icon('check')} Salvar regra</button>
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
        <select class="input" data-afield="action" aria-label="Tipo da ação ${i + 1}">
          ${Object.entries(ACTIONS).map(([id, label]) => `<option value="${id}" ${a.action === id ? 'selected' : ''}>${esc(label)}</option>`).join('')}
        </select>
        <input class="input" data-afield="target" maxlength="120" value="${esc(a.target || '')}" placeholder="slime, npc, fireball…" autocomplete="off">
        <input class="input" data-afield="amount" type="number" step="1" value="${Number(a.amount) || 0}" aria-label="Valor">
        <input class="input" data-afield="text" maxlength="280" value="${esc(a.text || '')}" placeholder="Opcional" autocomplete="off">
        <button type="button" class="icon-btn danger" data-action="rule-remove-action" title="Remover ação">${icon('x')}</button>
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
    if (!filter || !min || !filterLabel || !filterHint || !minLabel) return; // modal fechado
    const set = (disabled, placeholder, hint) => { filter.disabled = disabled; filter.placeholder = placeholder; filterHint.textContent = hint; };
    if (trigger === 'gift') {
      min.disabled = false; minLabel.textContent = 'Quantidade mínima do presente';
      set(false, 'Rose | Doughnut (vazio = qualquer)', 'Nome exato do presente, sem diferenciar maiúsculas. Use | para alternativas. Vazio = qualquer presente.');
    } else if (trigger === 'chat') {
      min.disabled = true; minLabel.textContent = 'Não usado neste gatilho';
      set(false, '!fire', 'Palavra-chave do comentário. Use * no final para prefixo (!fire*) e | para alternativas.');
    } else if (trigger === 'like') {
      min.disabled = false; minLabel.textContent = 'Marco de curtidas (ex.: 100)';
      set(true, '—', 'Curtidas não usam filtro de texto; o marco define a cada quantas curtidas a regra dispara.');
    } else {
      min.disabled = true; minLabel.textContent = 'Não usado neste gatilho';
      set(true, '—', 'Este gatilho não usa filtro: qualquer evento do tipo dispara a regra.');
    }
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
    if (!d.name.trim()) { fail('Dê um nome para a regra.'); return; }
    if (!d.actions.length) { fail('Adicione pelo menos uma ação.'); return; }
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
      toast('Regra salva.', 'success');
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
      toast(enabled ? 'Regra ativada.' : 'Regra desativada.');
    } catch (err) {
      toast(err.message, 'error');
      renderRulesList();
    }
  }

  async function deleteRule(id) {
    const rule = state.rules.find((r) => r.id === id);
    if (!rule) return;
    if (!confirm(`Excluir a regra “${rule.name}”?`)) return;
    try {
      await api(`/rules/${encodeURIComponent(id)}`, { method: 'DELETE' });
      state.rules = state.rules.filter((r) => r.id !== id);
      renderRulesList();
      toast('Regra excluída.', 'success');
    } catch (err) { toast(err.message, 'error'); }
  }

  // ---------------------------------------------------------------------------
  // Página: Simulador
  // ---------------------------------------------------------------------------
  const GIFT_CHOICES = [['Rose', '🌹'], ['Doughnut', '🍩'], ['Lion', '🦁'], ['Galaxy', '🌌']];

  function renderSimulatorPage() {
    $('#view').innerHTML = `
      <div class="sim-user-bar">
        <label for="sim-user">Espectador de teste</label>
        <input class="input" id="sim-user" value="${esc(state.uiSimUser)}" maxlength="64" autocomplete="off" spellcheck="false">
        <span class="hint">Usado em todos os eventos abaixo. Também alimenta o ranking de espectadores.</span>
      </div>
      <div class="sim-grid">
        <div class="sim-stack">
          <section class="card">
            <div class="card-head">
              <div><h3 class="card-title">Presente</h3><p class="card-desc">Regras de combo disparam ao completar — ou a cada tick, se a regra pedir.</p></div>
              <span class="badge gift">gift</span>
            </div>
            <div class="gift-picker">
              ${GIFT_CHOICES.map(([name, emoji]) => `<button type="button" class="gift-choice ${name === 'Rose' ? 'active' : ''}" data-action="sim-gift-pick" data-gift="${name}"><span class="g-emoji">${emoji}</span>${name}</button>`).join('')}
            </div>
            <form data-sim-form="gift" class="sim-form-grid">
              <div class="field"><label for="sim-gift-name">Presente</label><input class="input" id="sim-gift-name" value="Rose" autocomplete="off"></div>
              <div class="field"><label for="sim-gift-qty">Quantidade</label><input class="input" id="sim-gift-qty" type="number" min="1" max="100000" value="1"></div>
              <div class="field full"><label class="check-line"><input type="checkbox" id="sim-combo" checked> Combo concluído (repeatEnd = true)</label></div>
              <div class="full"><button type="submit" class="btn primary block">${icon('gift')} Simular presente</button></div>
            </form>
          </section>

          <section class="card">
            <div class="card-head">
              <div><h3 class="card-title">Interações</h3><p class="card-desc">Chat, curtidas, seguidores, compartilhamentos, inscrições e plateia.</p></div>
              <span class="badge chat">eventos</span>
            </div>
            <form data-sim-form="chat" class="inline-form" style="margin-bottom:12px">
              <input class="input" id="sim-chat-input" placeholder="Comentário: !fire" maxlength="500" autocomplete="off">
              <button type="submit" class="btn primary small">Enviar chat</button>
            </form>
            <form data-sim-form="like" class="like-row" style="margin-bottom:12px">
              <div class="field"><label for="sim-like-count">Curtidas de uma vez</label><input class="input" id="sim-like-count" type="number" min="1" max="1000000" value="100"></div>
              <button type="submit" class="btn ghost">❤️ Simular curtidas</button>
            </form>
            <div class="sim-actions-row" style="margin-top:0;margin-bottom:12px">
              <button type="button" class="btn ghost small" data-action="sim-quick" data-kind="follow">＋ Seguir</button>
              <button type="button" class="btn ghost small" data-action="sim-quick" data-kind="share">↗ Compartilhar</button>
              <button type="button" class="btn ghost small" data-action="sim-quick" data-kind="subscribe">⭐ Inscrever-se</button>
              <button type="button" class="btn ghost small" data-action="sim-quick" data-kind="join">👋 Entrar na live</button>
            </div>
            <form data-sim-form="viewers" class="like-row">
              <div class="field"><label for="sim-viewers">Espectadores online</label><input class="input" id="sim-viewers" type="number" min="0" value="1284"></div>
              <div class="field"><label for="sim-total-viewers">Total (opcional)</label><input class="input" id="sim-total-viewers" type="number" min="0" placeholder="5000"></div>
              <button type="submit" class="btn ghost">👁 Atualizar plateia</button>
            </form>
          </section>
        </div>

        <section class="card sim-log-card">
          <div class="card-head">
            <div><h3 class="card-title">Log da simulação</h3><p class="card-desc">Eventos enviados e ações disparadas pelas regras.</p></div>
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
    log.innerHTML = items.length ? items.map(eventRowHTML).join('') : emptyHTML('Aguardando eventos…', 'Dispare um presente ou interação ao lado. O resultado das regras aparece aqui.');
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
        <div><h2>Catálogo de presentes</h2><p>Presets conhecidos + presentes descobertos em tempo real. Valores em diamantes podem variar por região.</p></div>
        <div class="input-wrap">${icon('search')}<input class="input" id="gifts-search" placeholder="Buscar presente…" value="${esc(state.viewState.giftsQuery)}" autocomplete="off"></div>
      </div>
      <div class="summary-row">
        <div class="mini-stat"><span class="mi">🎁</span><div><div class="ml">Presentes no catálogo</div><div class="mv">${fmt(state.gifts.length)}</div></div></div>
        <div class="mini-stat"><span class="mi" style="background:var(--amber-soft)">💎</span><div><div class="ml">Unidades recebidas</div><div class="mv">${fmt(units)}</div></div></div>
        <div class="mini-stat"><span class="mi" style="background:var(--mint-soft)">✨</span><div><div class="ml">Diamantes estimados</div><div class="mv">${fmt(diamonds)}</div></div></div>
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
          <div class="gift-count"><b>${fmt(g.count || 0)}</b><small>recebidos</small></div>
        </div>`).join('')
      : `<div class="empty" style="grid-column:1/-1"><strong>Nenhum presente encontrado</strong>Ajuste a busca ou envie presentes pelo simulador.</div>`;
  }

  // ---------------------------------------------------------------------------
  // Página: Espectadores
  // ---------------------------------------------------------------------------
  function renderViewersPage() {
    const totalPoints = state.viewers.reduce((a, v) => a + (v.points || 0), 0);
    const top = state.viewers[0];
    $('#view').innerHTML = `
      <div class="page-head">
        <div><h2>Espectadores</h2><p>Ranking em memória com pontos virtuais (LivePoints): presentes, curtidas, chat, follows e shares somam pontos.</p></div>
        <div class="input-wrap">${icon('search')}<input class="input" id="viewers-search" placeholder="Buscar espectador…" value="${esc(state.viewState.viewersQuery)}" autocomplete="off"></div>
      </div>
      <div class="summary-row">
        <div class="mini-stat"><span class="mi" style="background:var(--mint-soft)">👥</span><div><div class="ml">Espectadores únicos</div><div class="mv">${fmt(state.viewers.length)}</div></div></div>
        <div class="mini-stat"><span class="mi" style="background:var(--amber-soft)">👑</span><div><div class="ml">Top fã</div><div class="mv" style="font-size:15px">${esc(top ? (top.display_name || top.username) : '—')}</div></div></div>
        <div class="mini-stat"><span class="mi" style="background:var(--violet-soft)">✦</span><div><div class="ml">Pontos distribuídos</div><div class="mv">${fmt(totalPoints)}</div></div></div>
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
      wrap.innerHTML = emptyHTML('Nenhum espectador ainda', 'Use o simulador ou conecte uma live: cada interação cria ou atualiza o perfil do espectador.');
      return;
    }
    const maxPoints = Math.max(1, ...list.map(({ v }) => v.points || 0));
    wrap.innerHTML = `<div class="table-scroll"><table class="data">
      <thead><tr><th>#</th><th>Espectador</th><th>Pontos</th><th class="num">Presentes</th><th class="num">Diamantes</th><th class="num">Curtidas</th><th class="num">Chat</th><th class="num">Seguiu</th></tr></thead>
      <tbody>${list.map(({ v, rank }) => {
        const name = v.display_name || v.username || 'Espectador';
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
              <div class="now-kicker"><span class="dot" id="music-audio-dot"></span><span id="music-audio-flag">Verificando dispositivo de áudio…</span></div>
              <div class="now-title" id="music-now-title">Nenhuma faixa selecionada</div>
              <div class="now-sub" id="music-now-sub">Adicione uma faixa na playlist para começar.</div>
              <div class="progress"><i id="music-progress-fill"></i></div>
              <div class="now-times"><span id="music-time-cur">0:00</span><span id="music-time-dur">0:00</span></div>
            </div>
          </div>
          <div class="player-row">
            <div class="controls">
              <button type="button" class="ctrl" data-action="music-prev" title="Anterior" aria-label="Faixa anterior">${icon('prev')}</button>
              <button type="button" class="ctrl primary" id="music-play-btn" data-action="music-toggle" title="Tocar" aria-label="Tocar ou pausar">${icon('play')}</button>
              <button type="button" class="ctrl" data-action="music-next" title="Próxima" aria-label="Próxima faixa">${icon('next')}</button>
              <button type="button" class="ctrl" data-action="music-stop" title="Parar" aria-label="Parar">${icon('stop')}</button>
            </div>
            <div class="volume-box">
              ${icon('volume')}
              <input type="range" class="range" id="music-volume" min="0" max="100" step="1" value="70" aria-label="Volume">
            </div>
          </div>
          <div class="player-flag">
            <label class="switch" title="Ligar/desligar player"><input type="checkbox" id="music-enabled" checked aria-label="Ativar player"><span></span></label>
            <span id="music-enabled-label">Player ativo</span>
          </div>
          <div class="player-error" id="music-error" hidden></div>
        </section>

        <section class="card">
          <div class="card-head">
            <div><h3 class="card-title">Adicionar faixas</h3><p class="card-desc">MP3, WAV, FLAC ou OGG. Tudo fica em <code>opentik-data/music</code>.</p></div>
            <button type="button" class="icon-btn" data-action="music-refresh" title="Atualizar estado">${icon('refresh')}</button>
          </div>
          <div class="upload-box">
            <button type="button" class="drop-zone" data-action="music-upload-btn">
              ${icon('upload')}
              <b>Enviar arquivo de música</b>
              <span>Clique para escolher do computador (até 200 MB)</span>
              <small>O arquivo é copiado para a pasta local do OpenTik</small>
            </button>
            <input type="file" id="music-file" accept=".mp3,.wav,.flac,.ogg,audio/mpeg,audio/wav,audio/flac,audio/ogg" multiple hidden>
            <div class="section-head" style="margin:6px 0 0"><h3>Ou use um caminho local</h3></div>
            <form class="path-form" data-form="music-add-path">
              <input class="input" id="music-path-input" placeholder="C:\\Músicas\\faixa.mp3" autocomplete="off" spellcheck="false">
              <button type="submit" class="btn ghost small">Adicionar</button>
            </form>
          </div>
          <div class="music-note">
            <b>Visível para o streamer, invisível no TikTok.</b> O player toca no seu computador (saída de áudio padrão) e não envia nada para a live. Mantenha esta janela fora da captura do OBS; para a música tocar só no seu fone, use headphones ou um dispositivo de saída separado.
          </div>
        </section>

        <section class="card playlist-card" style="grid-column:1/-1">
          <div class="card-head">
            <div><h3 class="card-title">Playlist</h3><p class="card-desc">A reprodução avança automaticamente para a próxima faixa.</p></div>
            <span class="badge system" id="music-count">0 faixas</span>
          </div>
          <div class="playlist" id="music-playlist"></div>
        </section>
      </div>`;
    updateMusicUI();
  }

  function updateMusicUI() {
    const m = state.music;
    if (!m) return;
    const titleEl = $('#music-now-title');
    if (!titleEl) return; // não está na página de música
    const list = m.playlist || [];
    const idx = m.current_index;
    const track = idx != null && list[idx] ? list[idx] : null;

    titleEl.textContent = track ? track.title : 'Nenhuma faixa selecionada';
    const sub = $('#music-now-sub');
    if (sub) sub.textContent = track ? track.path : 'Adicione uma faixa na playlist para começar.';

    const playing = !!m.playing && !m.paused;
    const cover = $('#music-cover'); if (cover) cover.classList.toggle('playing', playing);
    const playBtn = $('#music-play-btn');
    if (playBtn) { playBtn.innerHTML = icon(playing ? 'pause' : 'play'); playBtn.title = playing ? 'Pausar' : 'Tocar'; }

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
    const enLabel = $('#music-enabled-label'); if (enLabel) enLabel.textContent = m.enabled ? 'Player ativo' : 'Player desativado';
    const audioFlag = $('#music-audio-flag');
    if (audioFlag) audioFlag.textContent = m.audio_available ? 'Dispositivo de áudio pronto' : 'Sem dispositivo de áudio (playlist salva mesmo assim)';
    const audioDot = $('#music-audio-dot'); if (audioDot) audioDot.className = `dot ${m.audio_available ? 'on' : ''}`;
    const err = $('#music-error');
    if (err) { if (m.error) { err.hidden = false; err.textContent = m.error; } else { err.hidden = true; err.textContent = ''; } }
    const count = $('#music-count'); if (count) count.textContent = `${list.length} ${list.length === 1 ? 'faixa' : 'faixas'}`;

    const pl = $('#music-playlist');
    if (pl) {
      pl.innerHTML = list.length
        ? list.map((t, i) => `<div class="track-row ${i === idx ? 'active' : ''}" data-track-id="${esc(t.id)}">
            <div class="track-index">${i === idx && playing ? '▶' : String(i + 1).padStart(2, '0')}</div>
            <div class="track-meta"><div class="track-title">${esc(t.title)}</div><div class="track-path" title="${esc(t.path)}">${esc(t.path)}</div></div>
            <span class="track-badge">${esc(t.source || 'local')}</span>
            <div class="track-actions">
              <button type="button" class="icon-btn" data-action="music-play-index" data-index="${i}" title="Tocar faixa">${icon('play')}</button>
              <button type="button" class="icon-btn danger" data-action="music-remove" data-id="${esc(t.id)}" title="Remover faixa">${icon('trash')}</button>
            </div>
          </div>`).join('')
        : `<div class="empty small"><strong>Playlist vazia</strong>Envie um arquivo de áudio ou adicione um caminho local para começar.</div>`;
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
    const track = m && (m.playlist || []).find((t) => t.id === id);
    if (!confirm(`Remover “${track ? track.title : 'faixa'}” da playlist?`)) return;
    try {
      state.music = await api(`/music/tracks/${encodeURIComponent(id)}`, { method: 'DELETE' });
      updateMusicUI();
      toast('Faixa removida.', 'success');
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
        if (!res.ok) throw new Error((body && body.error) || `Erro HTTP ${res.status}`);
        state.music = body;
        updateMusicUI();
        toast(`“${file.name}” adicionada à playlist.`, 'success');
      } catch (err) { toast(err.message, 'error'); }
    }
  }

  // ---------------------------------------------------------------------------
  // Página: Configurações
  // ---------------------------------------------------------------------------
  function renderSettingsPage() {
    const c = state.config || {};
    const auto = c.auto_connect_provider || '';
    $('#view').innerHTML = `
      <div class="settings-grid">
        <section class="card">
          <div class="card-head">
            <div><h3 class="card-title">Configurações gerais</h3><p class="card-desc">Salvas em <code>opentik-data/config.json</code> e aplicadas na próxima conexão.</p></div>
          </div>
          <form data-form="settings" class="form-grid">
            <div class="field form-row">
              <label for="cfg-signer">URL do assinante TikTok (opcional)</label>
              <input class="input" id="cfg-signer" name="tiktok_signer_url" value="${esc(c.tiktok_signer_url || '')}" placeholder="https://seu-assinante.local/webcast/fetch" autocomplete="off" spellcheck="false">
              <span class="hint">Endpoint que devolve <code>{ "ws_url": "wss://...", "cookies": "..." }</code>. Sem assinante, o OpenTik tenta o handshake direto do Webcast — que o TikTok costuma recusar.</span>
            </div>
            <div class="field form-row">
              <label for="cfg-ua">User-Agent do TikTok</label>
              <input class="input" id="cfg-ua" name="tiktok_user_agent" value="${esc(c.tiktok_user_agent || '')}" autocomplete="off" spellcheck="false">
            </div>
            <div class="field">
              <label for="cfg-auto-provider">Auto-conexão ao iniciar</label>
              <select class="input" id="cfg-auto-provider" name="auto_connect_provider">
                <option value="" ${auto === '' ? 'selected' : ''}>Desativada</option>
                <option value="tiktok" ${auto === 'tiktok' ? 'selected' : ''}>TikTok LIVE</option>
                <option value="relay" ${auto === 'relay' ? 'selected' : ''}>Relay WebSocket</option>
                <option value="simulator" ${auto === 'simulator' ? 'selected' : ''}>Simulador</option>
              </select>
            </div>
            <div class="field">
              <label for="cfg-auto-channel">Canal da auto-conexão</label>
              <input class="input" id="cfg-auto-channel" name="auto_connect_channel" value="${esc(c.auto_connect_channel || '')}" placeholder="@seucanal ou ws://..." autocomplete="off" spellcheck="false">
            </div>
            <div class="form-row form-actions">
              <button type="submit" class="btn primary">${icon('check')} Salvar configurações</button>
              <span class="save-state" id="cfg-saved"></span>
            </div>
          </form>
        </section>

        <div class="settings-stack">
          <section class="card">
            <div class="card-head"><div><h3 class="card-title">Conectar ao TikTok LIVE</h3><p class="card-desc">O protocolo Webcast não é público e muda com o tempo.</p></div></div>
            <ol class="step-list">
              <li><span class="step-num">1</span><div><b>Teste primeiro no simulador.</b> Nenhuma credencial é necessária para validar regras, plugins e o player de música.</div></li>
              <li><span class="step-num">2</span><div><b>Para uma live real</b>, aponte a URL do assinante para um serviço compatível com OpenTik (devolve <code>ws_url</code> e cookies assinados) ou use o provedor <b>Relay WS</b> com um WebSocket que envie eventos em JSON.</div></li>
              <li><span class="step-num">3</span><div><b>Informe @seucanal</b> (ou o link da live) no Dashboard e clique em Conectar. O OpenTik resolve o <code>room_id</code>, abre o WebSocket, envia heartbeat e reconecta com backoff exponencial.</div></li>
            </ol>
            <p class="settings-note" style="margin-top:12px">A disponibilidade do acesso ao TikTok e o uso de assinantes de terceiros são responsabilidade do operador. Veja <code>docs/tiktok-provider.md</code>.</p>
          </section>

          <section class="card">
            <div class="card-head"><div><h3 class="card-title">Endpoints locais</h3><p class="card-desc">Documentação completa em <code>docs/API.md</code>.</p></div></div>
            ${apiEndpointsHTML()}
            <pre class="code-block" style="margin-top:12px">curl -X POST ${esc((state.status?.server?.api_base) || location.origin)}/api/v1/events/simulate \\
  -H "Content-Type: application/json" \\
  -d '{"type":"gift","username":"player123","gift_name":"Rose","quantity":5}'</pre>
          </section>

          <section class="card">
            <div class="card-head"><div><h3 class="card-title">Segurança e privacidade</h3></div><span class="badge system">local-first</span></div>
            <p class="settings-note"><b>Escuta apenas em 127.0.0.1 por padrão.</b> Não há login nem token: qualquer processo local pode chamar a API. Não exponha a porta <code>21213</code> na internet sem colocar um proxy autenticado na frente.</p>
            <p class="settings-note" style="margin-top:8px"><b>Dados:</b> configurações, regras e playlist ficam em <code>opentik-data/</code>. Eventos e chat ficam só na memória (últimos 500) e não são gravados em disco.</p>
            <p class="settings-note" style="margin-top:8px"><b>Licença:</b> uso, cópia, estudo e distribuição gratuita permitidos; venda do software ou de réplicas para venda é proibida. Veja <code>LICENSE</code>.</p>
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
    if (page === state.page) return;
    closeModal();
    state.page = page;
    renderPage();
    loadPageData(page);
    window.scrollTo(0, 0);
  }

  // ---------------------------------------------------------------------------
  // Ações (delegação de eventos)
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
      case 'provider':
        selectProvider(el.dataset.provider);
        break;
      case 'connect':
        await connectOrDisconnect();
        break;
      case 'sim-gift': {
        const payload = { type: 'gift', username: pickSimUser(), gift_name: el.dataset.gift, quantity: Number(el.dataset.qty || 1) };
        await simulateEvent(payload);
        break;
      }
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
        if (state.ruleDraft.actions.length >= 8) { toast('Uma regra pode ter no máximo 8 ações.', 'error'); break; }
        state.ruleDraft.actions.push({ action: 'spawn', target: '', amount: 1, text: '' });
        renderActionRows();
        break;
      case 'rule-remove-action': {
        syncRuleDraftFromForm();
        const row = el.closest('[data-action-row]');
        const index = Number(row?.dataset.index);
        if (!state.ruleDraft) break;
        if (state.ruleDraft.actions.length <= 1) { toast('A regra precisa de pelo menos uma ação.', 'error'); break; }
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
        try { state.music = await api('/music'); updateMusicUI(); toast('Estado do player atualizado.'); } catch (err) { toast(err.message, 'error'); }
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
        if (!name) { toast('Informe o nome do presente.', 'error'); return; }
        if (qty < 1) { toast('A quantidade deve ser pelo menos 1.', 'error'); return; }
        await simulateEvent({ type: 'gift', username: user, gift_name: name, quantity: qty, combo_completed: !!$('#sim-combo')?.checked });
      } else if (kind === 'chat') {
        const input = $('#sim-chat-input');
        const message = (input?.value || '').trim();
        if (!message) { toast('Digite uma mensagem para o chat.', 'error'); return; }
        await simulateEvent({ type: 'chat', username: user, message });
        if (input) input.value = '';
      } else if (kind === 'like') {
        const count = Number($('#sim-like-count')?.value) || 1;
        if (count < 1) { toast('Informe pelo menos 1 curtida.', 'error'); return; }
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
      if (!path) { toast('Informe o caminho de um arquivo de áudio.', 'error'); return; }
      try {
        state.music = await api('/music/tracks', { method: 'POST', body: JSON.stringify({ path }) });
        if (input) input.value = '';
        updateMusicUI();
        toast('Faixa adicionada à playlist.', 'success');
      } catch (err) { toast(err.message, 'error'); }
      return;
    }

    if (form.dataset.form === 'settings') {
      const fd = new FormData(form);
      const cfg = {
        tiktok_signer_url: String(fd.get('tiktok_signer_url') || '').trim(),
        tiktok_user_agent: String(fd.get('tiktok_user_agent') || '').trim(),
        auto_connect_provider: String(fd.get('auto_connect_provider') || ''),
        auto_connect_channel: String(fd.get('auto_connect_channel') || '').trim(),
      };
      try {
        state.config = await api('/config', { method: 'PUT', body: JSON.stringify(cfg) });
        toast('Configurações salvas.', 'success');
        const saved = $('#cfg-saved');
        if (saved) { saved.textContent = 'Salvo agora ✓'; setTimeout(() => { if (saved) saved.textContent = ''; }, 2500); }
      } catch (err) { toast(err.message, 'error'); }
      return;
    }
  }

  function onChange(ev) {
    const el = ev.target;
    if (el.matches('[data-rule-toggle]')) { toggleRule(el.dataset.ruleToggle, el.checked); return; }
    if (el.id === 'rule-trigger') { syncRuleDraftFromForm(); updateRuleFormHints(); return; }
    if (el.id === 'music-enabled') {
      musicAction(el.checked ? 'enable' : 'disable');
      return;
    }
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
    toast('Copiado para a área de transferência.', 'success');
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
  // Tick periódico (status, progresso da música, listas)
  // ---------------------------------------------------------------------------
  async function tick() {
    if (document.hidden) return;
    tickCount++;
    if (tickCount % 2 === 0) {
      try { const st = await api('/status'); applyStatus(st); } catch { /* servidor momentaneamente indisponível */ }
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
    renderPage();
    connectWS();

    document.addEventListener('click', onClick);
    document.addEventListener('submit', onSubmit);
    document.addEventListener('change', onChange);
    document.addEventListener('input', onInput);
    document.addEventListener('keydown', onKeyDown);
    window.addEventListener('hashchange', onRoute);

    try {
      const [status, rules, events, music, config, gifts, viewers] = await Promise.all([
        api('/status'), api('/rules'), api('/events?limit=500'), api('/music'), api('/config'), api('/gifts'), api('/viewers'),
      ]);
      state.status = status;
      state.rules = rules || [];
      state.events = events || [];
      state.music = music;
      state.config = config;
      state.gifts = gifts || [];
      state.viewers = viewers || [];
      applyInitialConnection();
    } catch (err) {
      toast(`Não foi possível carregar os dados iniciais: ${err.message}`, 'error');
    }
    renderPage();
    setInterval(tick, 1000);
  }

  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', boot);
  else boot();
})();

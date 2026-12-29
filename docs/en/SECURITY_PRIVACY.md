# Security and privacy

## Trust model

OpenTik is designed to run **on the streamer's machine**, listening only on `127.0.0.1`. Any local process (including the browser and game plugins) can call the API without authentication. This is intentional for simple local integration, but it means:

- **Do not expose** port `21213` (or the chosen one) to the internet or untrusted networks.
- If you need to control it from another device, use a tunnel/proxy with authentication and TLS (e.g. a password-protected reverse proxy) in front, and keep `--host 127.0.0.1` whenever possible.
- The API **has no token, password or RBAC** in this version.

## Assets and data

| Data | Where it lives | Retention |
| --- | --- | --- |
| Settings (`config.json`) | Disk (`--data-dir`) | Until changed/deleted. |
| Rules (`rules.json`) | Disk | Until changed/deleted. |
| Playlist and volume (`music.json`) | Disk | Until changed/deleted. |
| Custom locales and `custom.css` | Disk (`locales/`, `custom.css`) | Until manual removal. |
| Branding and language (`language`, `brand_name`, `brand_tagline`) | Disk (`config.json`) | Until changed. |
| Music uploads (`music/`) | Disk | Until manual removal. |
| Events, chat, usernames, stats, ranking | **Memory only** (last 500 events) | Lost on exit/restart. |
| TikTok signer cookies | Memory, during the connection | Discarded when the connection ends. |
| Signer credentials (if any) | Not stored by OpenTik | — |

OpenTik **does not write chat history or events to disk** by default. Consequence: there is no replay after a restart and history is limited to 500 events in memory. If you add persistence or logs in production, implement a retention policy and legal basis (LGPD/GDPR).

## Threats and mitigations

| Threat | Current mitigation | Recommendation |
| --- | --- | --- |
| API exposed on the network | Default listen on `127.0.0.1` | Do not use `--host 0.0.0.0` without a firewall/authenticated proxy. |
| Malicious local process controls the player/rules | No local authentication (design trade-off) | Run OpenTik as a dedicated/low-privilege user; do not run it on a shared machine. |
| Command injection via chat | Chat only compares text against filters and generates typed actions; it does not execute code/shell/SQL | Do not implement plugins that interpret `message` as an arbitrary command. |
| Arbitrary execution via the actions API | Actions are just data (`action`, `target`, `amount`, `text`) | Plugins should treat `target`/`text` as data and validate before using them. |
| Path traversal in music upload | The file name is reduced to a sanitized `file_stem` (`A-Za-z0-9-_`) + UUID prefix; fixed destination in `opentik-data/music` | Do not change `import_upload` to use the original name. |
| Malicious extensions | Allowlist `mp3`, `wav`, `flac`, `ogg`; decoding via `rodio/symphonia` | Keep dependencies updated. |
| Huge upload / DoS | 210 MB limit on the body and 200 MB on the file | Lower it if you do not need such large files. |
| Invalid rules / spam | Field validation, size limits, 8 actions, per-rule cooldown, 100 like crossings per event | Use cooldowns on chat/join rules. |
| Duplicate gifts | Deduplication cache of 4,096 keys | — |
| Slow client stalling the server | Broadcast limited to 2,048; lagging clients are notified | Plugins should consume the WS continuously. |
| Malicious TikTok signer | Only `ws_url` (ws/wss) and headers with safe characters are accepted; cookies go in the `Cookie` header | Use only a trusted signer; never put credentials in URLs. |
| XSS in the web panel | All dynamic text is escaped in `app.js` (`esc()`); no `innerHTML` with raw data | Keep the sanitization when editing the panel. |
| XSS/CSRF via local API | External web pages cannot read responses without CORS (CORS is not enabled); JSON POST triggers a preflight | Do not add `*` CORS without authentication. |
| Leak of viewer data | In-memory retention; no automatic export | Avoid showing personal data in public overlays without consent. |
| Data of minors | Not intentionally collected; events may contain usernames | Comply with applicable law (LGPD art. 14, GDPR, COPPA). |

## Privacy by default

- **Minimization:** OpenTik only processes the fields needed for the game (user, event type, values). It does not query profiles, emails or phone numbers.
- **No telemetry:** no data is sent to OpenTik servers; there is no embedded analytics.
- **No account:** there is no login, sign-up or cloud.
- **Music:** audio and files stay on the local machine.
- **Logs:** the server only records operational events (startup, connection errors). TikTok debug logging (`RUST_LOG=opentik=debug`) may include frame details; avoid sharing logs with viewer data.
- **Signer:** when using an external signer, `unique_id`, `room_id` and `User-Agent` are sent to it; returned cookies are used only in memory. Evaluate the provider's privacy policy.

## Deployment best practices

1. Run OpenTik as a system user without administrative privileges and with restricted access to the `opentik-data/` folder.
2. Keep `--host 127.0.0.1` (default). For remote access, use a reverse proxy with authentication/TLS and rate limiting.
3. Protect `opentik-data/config.json` (contains the signer URL; does not contain TikTok secrets).
4. Do not commit music uploads or personal data to Git.
5. Before distributing a game that uses OpenTik, state in the game/README that the integration uses a local server and which viewer data is displayed.
6. In commercial products with minors or sensitive data, obtain consent and define minimal retention.
7. Update Rust dependencies periodically (`cargo update`, `cargo audit`).

## Limitations and scope

- There is no encryption at rest for settings/rules/playlist; protect the file system.
- Custom locales and `custom.css` are trusted by definition (they are served to the panel itself and can inject HTML/styles). Do not copy locale or CSS files from untrusted third parties into `opentik-data/`.
- Locale/CSS files have no upload endpoint; they are placed manually in the data folder.
- There is no authentication, authorization, HTTP rate limit or audit logs.
- The local WebSocket channel does not use TLS (`ws://`); traffic does not leave the machine.
- The security of the TikTok protocol and the signer is outside the project's control.
- This documentation does not constitute legal advice.

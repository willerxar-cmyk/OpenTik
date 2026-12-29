# Arquitetura

## Visão geral

O OpenTik é um único crate Rust (`opentik`) com duas formas de execução:

1. **Servidor + painel web** (`cargo run`): sobe a API local e serve o painel embutido no binário.
2. **Estúdio nativo** (`cargo run --features desktop -- --studio`): sobe o mesmo servidor em uma thread com runtime Tokio próprio e abre a janela `eframe/egui` na thread principal.

Os plugins dos engines são clientes WebSocket finos: não conhecem o protocolo do TikTok, não executam regras e não precisam de Rust. Toda a complexidade fica no servidor local.

```text
Fonte (TikTok / Relay / Simulador)
        │
        ▼
Provedor (tarefa Tokio) ──► AppState.ingest(evento)
                                │
              ┌─────────────────┼──────────────────┐
              ▼                 ▼                  ▼
        Estatísticas       Motor de regras     Persistência (regras/config/música)
        Plateia            (cooldown, likes)
        Presentes               │
              │                 ▼
              │          eventos action
              ▼                 ▼
        broadcast::Sender<ServerMessage> (2.048)
              │
      ┌───────┼────────┬───────────┐
      ▼       ▼        ▼           ▼
   WebSocket  SSE   Painel web   Estúdio nativo
      │
      ▼
  Godot / Unity / Unreal / OBS / bots
```

## Módulos

| Arquivo | Responsabilidade |
| --- | --- |
| `src/main.rs` | CLI (`--host`, `--port`, `--data-dir`, `--headless`, `--studio`), logging e boot. |
| `src/lib.rs` | Exporta os módulos públicos e a feature `desktop`. |
| `src/model.rs` | Estruturas serializáveis: `LiveEvent`, `Rule`, `RuleAction`, `Config`, `MusicState`, `StatusResponse`, `ServerMessage`. |
| `src/state.rs` | Núcleo `AppState`: ingestão, deduplicação, estatísticas, plateia, catálogo de presentes, avaliação de regras, histórico, sessão de provedor, persistência de regras/config. |
| `src/rules.rs` | Presets, validação/normalização de regras, correspondência de filtros e construção de eventos `action`. |
| `src/api.rs` | Rotas REST, upgrade WebSocket, SSE, assets estáticos e `serve()`. |
| `src/providers/tiktok.rs` | Resolução de sala, assinante, conexão WebSocket, heartbeat, ACK e reconexão. |
| `src/providers/tiktok_proto.rs` | Mensagens Protobuf (Prost), codec de `PushFrame`, gzip e mapeamento para `LiveEvent`. |
| `src/providers/relay.rs` | Cliente WebSocket genérico + conversores OpenTik/TikFinity. |
| `src/music.rs` | Player `rodio` em thread dedicada, playlist, upload e persistência. |
| `src/storage.rs` | Leitura/escrita JSON atômica (`arquivo.tmp` + rename). |
| `src/studio.rs` | Estúdio nativo `eframe/egui` (feature `desktop`). |
| `src/i18n.rs` | Catálogo de idiomas embutidos (`en`, `pt-BR`) + locales personalizados em `opentik-data/locales/`. |
| `src/web/` | Painel web sem build (`index.html`, `style.css`, `app.js`, `favicon.svg`, `locales/*.json`). |

## Modelo de execução e concorrência

- **Tokio multi-thread** roda o servidor HTTP/WS/SSE e as tarefas dos provedores.
- **Provedores** rodam em `tokio::spawn`; o `JoinHandle` fica em `AppState` e é abortado em `disconnect` ou ao trocar de provedor.
- **Ingestão** é síncrona dentro da tarefa do provedor/handler: atualiza estatísticas, plateia, presentes, histórico e avalia regras antes de retornar. Os locks são de escopo curto (`std::sync::Mutex`/`RwLock`), nunca seguram I/O de rede.
- **Broadcast** usa `tokio::sync::broadcast` com capacidade 2.048. Cada cliente WS/SSE tem seu próprio receptor; clientes lentos acumulam `Lagged` e são avisados, sem travar os demais.
- **WebSocket** usa uma tarefa de envio (select entre respostas diretas e broadcast) e o loop de recebimento na tarefa de upgrade.
- **Música** roda em thread do sistema operacional (`opentik-audio`) porque `rodio`/`cpal` não são `Send` para o runtime. A thread recebe comandos por `std::sync::mpsc`, atualiza o `MusicState` compartilhado e avança automaticamente para a próxima faixa quando o player esvazia.
- **Estúdio nativo**: o servidor roda em thread separada com seu próprio runtime Tokio; a UI `egui` lê o estado diretamente por `AppState` (sem HTTP) a cada frame (repaint a cada 300 ms).

### Locks e ordem

Nenhuma função mantém dois locks de subsistema enquanto chama broadcast ou código de usuário. Os únicos pares aninhados são leitura de `stats` + `viewers` em `stats()` e `status()` (sempre nessa ordem), e `rules`/`like_milestones`/`cooldowns` em `evaluate_rules` (locks liberados antes de emitir eventos).

## Ingestão passo a passo

`AppState::ingest(event)`:

1. `ensure_defaults()`: preenche `id`, `timestamp`, `source`, normaliza `type` para minúsculas.
2. `action`/`system`: apenas registra no histórico e transmite (não contam estatísticas nem reavaliam regras).
3. Deduplicação: se `dedup_key` já existe no cache de 4.096 chaves, retorna `duplicate: true` sem efeitos.
4. Estatísticas e normalização específica:
   - `gift`: quantidade ≥ 1, diamantes ≥ 0; presentes/estatísticas/plateia só contam quando `combo_completed` é verdadeiro.
   - `like`: `total_likes = max(total_anterior + count, total_informado)`.
   - `viewer_count`: atualiza `viewers_online`/`total_viewers`.
5. Catálogo de presentes (para `gift`): cria ou atualiza entrada pelo nome (case-insensitive), incrementando `count` ao completar.
6. `touch_viewer`: cria/atualiza o perfil do espectador e seus pontos.
7. Registra no histórico (limite 500) e transmite `ServerMessage::Event`.
8. `evaluate_rules`: para cada regra habilitada com gatilho correspondente, aplica filtro, quantidade, combo, marco de curtidas e cooldown; gera zero ou mais eventos `action`.
9. Ações são contabilizadas em `stats.actions_fired`, registradas no histórico e transmitidas.

O retorno é `IngestResult { event, actions, duplicate }`; o simulador usa `actions` para responder na mesma chamada REST.

## Camada de provedores

```rust
AppState::connect(provider, channel, room_id)
  ├─ simulator: define status "connected" e emite system; nenhuma tarefa
  ├─ tiktok:   tokio::spawn(tiktok::run)
  └─ relay:    tokio::spawn(relay::run)
```

- O status de conexão fica em `RwLock<ConnectionStatus>`; mudanças geram `ServerMessage::Status`.
- `abort_provider()` cancela a tarefa anterior; como toda a lógica é assíncrona, o cancelamento ocorre no próximo ponto de `await`.
- Reconexão: backoff exponencial (2→4→…→30 s no TikTok; 1→2→…→30 s no relay), incrementando `reconnects` e mantendo o último erro visível.
- O TikTok emite `system` com `stream_ended` quando recebe `WebcastControlMessage action=3`; a tarefa encerra com estado `disconnected`.

## Persistência

Pasta de dados (`--data-dir`, padrão `./opentik-data`):

| Arquivo | Conteúdo | Escrita |
| --- | --- | --- |
| `config.json` | Configurações gerais (assinante, UA, auto-conexão). | Ao salvar configurações. |
| `rules.json` | Lista de regras. | Criar/editar/excluir regra (e presets no primeiro boot). |
| `music.json` | `enabled`, `volume`, playlist e `current_index`. | Alterações de música. |
| `music/` | Uploads de áudio (`<id>_<nome>.<ext>`). | Upload. |
| `locales/<code>.json` | Idioma personalizado ou override de textos (opcional, editado manualmente). | Manual. |
| `rules.default.json` | Regras iniciais personalizadas (opcional; usado só quando `rules.json` não existe). | Manual. |
| `gifts.json` | Presentes extras/overrides do catálogo (opcional). | Manual. |
| `custom.css` | CSS do painel carregado após o tema (opcional). | Manual. |

Eventos, chat, estatísticas, plateia, presentes, cooldowns, marcos de curtidas, deduplicação e sessão ficam **apenas em memória**.

A escrita usa arquivo temporário + rename; em caso de falha de rename no Windows, remove o destino e tenta novamente. Não há banco de dados nem migrações nesta versão.

## Decisões de projeto

| Decisão | Motivo |
| --- | --- |
| Núcleo Rust único, plugins finos | Uma implementação de protocolo/regras para todos os engines; plugins sem dependências pesadas. |
| API local em vez de IPC proprietário | Qualquer linguagem/engine integra por WebSocket/REST/SSE; fácil de depurar com `curl`. |
| WebSocket + SSE + REST | WebSocket para tempo real bidirecional; SSE para clientes unidirecionais; REST para comandos e consultas. |
| Painel web embutido com `include_str!` | Zero build de front-end, zero Node, funciona offline; sempre disponível mesmo sem GUI. |
| Estúdio nativo opcional (`desktop`) | Atende quem quer janela nativa em Rust puro sem carregar dependências de GUI no build padrão. |
| i18n embutido + locales em arquivo | Interface e estúdio leem o mesmo catálogo; qualquer pessoa adiciona um idioma ou sobrescreve textos sem recompilar. |
| Identidade visual configurável | `brand_name`/`brand_tagline` no `config.json` e `custom.css` permitem reutilizar o projeto com outra marca sem tocar no código. |
| JSON em vez de SQLite | Menos dependências nativas, arquivos versionáveis no Git, escrita atômica suficiente para configuração/regras/playlist. |
| Simulador de primeira classe | Desenvolvimento e testes sem live, sem credenciais e sem custo. |
| Assinante TikTok plugável | O handshake anti-bot muda e não é público; o núcleo não embute bypass nem depende de um fornecedor fixo. |

## Limites e proteção contra sobrecarga

- Histórico de eventos: 500 (descarta os mais antigos).
- Buffer de broadcast: 2.048 mensagens; clientes lentos recebem `ack` de `lagged`.
- Deduplicação: 4.096 chaves (`tiktok:<método>:<msg_id>`).
- Curtidas: no máximo 100 cruzamentos de marco avaliados por evento.
- Regras: 8 ações; `cooldown_ms` até 1 h; quantidade até 1 bilhão (presente até 100 mil no simulador).
- Upload: 210 MB de corpo, 200 MB de arquivo; extensões restritas.
- Heartbeat Webcast: 10 s; timeout de primeira resposta: 25 s.
- Requisições de rede do provedor TikTok: timeout de 15 s.

## Testabilidade

- **Unitários** (`src/**`): regras/filtros/validação, presets, estado (presentes, combo, curtidas, cooldown, dedup, CRUD), relay, codec Protobuf com frames gzip sintéticos, música (validação de upload), catálogo i18n (paridade de chaves, merge de locale personalizado) e presets personalizados.
- **Integração** (`tests/api.rs`): sobe o router em porta efêmera e valida REST, WebSocket (hello, broadcast, comandos, ack), SSE, regras, configuração, conexão simulador, música (add/volume/upload/remove/persistência) e relay real via WebSocket local.
- **Manual**: painel web (Chrome headless) e estúdio nativo (execução local + captura de janela).

## Roadmap arquitetural

- Persistência opcional em SQLite para histórico/replay e economia de espectadores.
- Camada de overlays/TTS/OBS como plugins do próprio OpenTik (consomem a mesma API pública).
- Servidor autoritativo multiplayer separado, consumindo eventos e expondo comandos validados.
- Editor visual em grafo gerando o mesmo JSON de regras.
- Benchmarks reproduzíveis de throughput/latência com harness de carga.

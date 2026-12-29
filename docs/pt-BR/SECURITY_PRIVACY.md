# Segurança e privacidade

## Modelo de confiança

O OpenTik foi desenhado para rodar **na máquina do streamer**, escutando apenas em `127.0.0.1`. Qualquer processo local (incluindo o navegador e os plugins dos jogos) pode chamar a API sem autenticação. Isso é intencional para integração local simples, mas significa:

- **Não exponha** a porta `21213` (ou a escolhida) na internet ou em redes não confiáveis.
- Se precisar controlar de outro dispositivo, use um túnel/proxy com autenticação e TLS (ex.: reverse proxy com senha) na frente e mantenha `--host 127.0.0.1` sempre que possível.
- A API **não tem token, senha ou RBAC** nesta versão.

## Ativos e dados

| Dado | Onde fica | Retenção |
| --- | --- | --- |
| Configurações (`config.json`) | Disco (`--data-dir`) | Até serem alteradas/apagadas. |
| Regras (`rules.json`) | Disco | Até serem alteradas/apagadas. |
| Playlist e volume (`music.json`) | Disco | Até serem alteradas/apagadas. |
| Locales personalizados e `custom.css` | Disco (`locales/`, `custom.css`) | Até remoção manual. |
| Branding e idioma (`language`, `brand_name`, `brand_tagline`) | Disco (`config.json`) | Até serem alterados. |
| Uploads de música (`music/`) | Disco | Até remoção manual. |
| Eventos, chat, nomes de usuário, estatísticas, ranking | **Memória apenas** (últimos 500 eventos) | Perdidos ao encerrar/reiniciar. |
| Cookies de assinante TikTok | Memória, durante a conexão | Descartados ao encerrar a conexão. |
| Credenciais de assinante (se houver) | Não são armazenadas pelo OpenTik | — |

O OpenTik **não grava histórico de chat nem eventos em disco** por padrão. Consequência: não há replay após reinício e o histórico é limitado a 500 eventos em memória. Se você adicionar persistência ou logs em produção, implemente política de retenção e base legal (LGPD/GDPR).

## Ameaças e mitigações

| Ameaça | Mitigação atual | Recomendação |
| --- | --- | --- |
| Exposição da API na rede | Escuta padrão em `127.0.0.1` | Não use `--host 0.0.0.0` sem firewall/proxy autenticado. |
| Processo local malicioso controla o player/regras | Sem autenticação local (trade-off de design) | Execute o OpenTik com usuário dedicado/baixo privilégio; não rode em máquina compartilhada. |
| Injeção de comandos via chat | Chat só compara texto com filtros e gera ações tipadas; não executa código/shell/SQL | Não implemente plugins que interpretem `message` como comando arbitrário. |
| Execução arbitrária via API de ações | Ações são apenas dados (`action`, `target`, `amount`, `text`) | Plugins devem tratar `target`/`text` como dados e validar antes de usar. |
| Path traversal em upload de música | Nome do arquivo é reduzido a `file_stem` sanitizado (`A-Za-z0-9-_`) + prefixo UUID; destino fixo em `opentik-data/music` | Não altere `import_upload` para usar o nome original. |
| Extensões maliciosas | Allowlist `mp3`, `wav`, `flac`, `ogg`; decodificação via `rodio/symphonia` | Mantenha dependências atualizadas. |
| Upload gigante / DoS | Limite de 210 MB no corpo e 200 MB no arquivo | Reduza se não precisar de arquivos tão grandes. |
| Regras inválidas / spam | Validação de campos, limites de tamanho, 8 ações, cooldown por regra, 100 cruzamentos de curtidas por evento | Use cooldown em regras de chat/entrada. |
| Presentes duplicados | Cache de deduplicação de 4.096 chaves | — |
| Cliente lento travando o servidor | Broadcast limitado a 2.048; cliente lagado é avisado | Plugins devem consumir o WS continuamente. |
| Assinante TikTok malicioso | Apenas `ws_url` (ws/wss) e headers com caracteres seguros são aceitos; cookies vão no header `Cookie` | Use somente assinante de confiança; nunca coloque credenciais em URLs. |
| XSS no painel web | Todo texto dinâmico é escapado no `app.js` (`esc()`); sem `innerHTML` com dados crus | Mantenha a sanitização ao editar o painel. |
| XSS/CSRF via API local | Páginas web externas não conseguem ler respostas sem CORS (não há CORS liberado); POST JSON dispara preflight | Não adicione CORS `*` sem autenticação. |
| Vazamento de dados de espectadores | Retenção em memória; sem exportação automática | Evite exibir dados pessoais em overlays públicos sem consentimento. |
| Dados de menores | Não coletados intencionalmente; eventos podem conter nomes de usuário | Cumpra a legislação aplicável (LGPD art. 14, GDPR, COPPA). |

## Privacidade por padrão

- **Minimização:** o OpenTik só processa os campos necessários ao jogo (usuário, tipo de evento, valores). Não consulta perfis, e-mails ou telefones.
- **Sem telemetria:** nenhum dado é enviado para servidores do OpenTik; não há analytics embutido.
- **Sem conta:** não há login, cadastro ou nuvem.
- **Música:** o áudio e os arquivos ficam na máquina local.
- **Logs:** o servidor registra apenas eventos operacionais (startup, erros de conexão). O log de debug do TikTok (`RUST_LOG=opentik=debug`) pode incluir detalhes de frames; evite compartilhar logs com dados de espectadores.
- **Assinante:** ao usar um assinante externo, `unique_id`, `room_id` e `User-Agent` são enviados a ele; cookies retornados são usados só em memória. Avalie a política de privacidade do provedor.

## Boas práticas de implantação

1. Rode o OpenTik com um usuário do sistema sem privilégios administrativos e com acesso restrito à pasta `opentik-data/`.
2. Mantenha `--host 127.0.0.1` (padrão). Para acesso remoto, use proxy reverso com autenticação/TLS e limite de taxa.
3. Proteja `opentik-data/config.json` (contém URL do assinante; não contém segredos do TikTok).
4. Não versione uploads de música nem dados pessoais no Git.
5. Antes de distribuir um jogo que usa o OpenTik, informe no jogo/README que a integração usa um servidor local e quais dados de espectadores são exibidos.
6. Em produtos comerciais com menores ou dados sensíveis, obtenha consentimento e defina retenção mínima.
7. Atualize as dependências Rust periodicamente (`cargo update`, `cargo audit`).

## Limitações e escopo

- Não há criptografia em repouso para configurações/regras/playlist; proteja o sistema de arquivos.
- Locales personalizados e `custom.css` são confiáveis por definição (são servidos para o próprio painel e podem injetar HTML/estilos). Não copie arquivos de locales ou CSS de terceiros não confiáveis para `opentik-data/`.
- Arquivos de locale/CSS não têm endpoint de upload; são colocados manualmente na pasta de dados.
- Não há autenticação, autorização, rate limit HTTP ou logs de auditoria.
- O canal WebSocket local não usa TLS (`ws://`); o tráfego não sai da máquina.
- A segurança do protocolo TikTok e do assinante foge ao controle do projeto.
- Esta documentação não constitui aconselhamento jurídico.

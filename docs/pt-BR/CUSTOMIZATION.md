# Personalização e uso genérico

O OpenTik é **genérico e personalizável por princípio**: o motor não conhece nenhum jogo, streamer, marca ou idioma específico. Eventos são normalizados, ações são apenas dados tipados (`spawn`, `heal`, `command`...) e tudo que é visível ao usuário pode ser alterado **sem modificar o código Rust**.

Toda personalização de runtime fica na pasta de dados (`--data-dir`, padrão `./opentik-data`). Os templates estão em [`templates/`](../../templates).

| Arquivo em `opentik-data/` | Para que serve | Template |
| --- | --- | --- |
| `config.json` | Idioma, identidade visual, assinante TikTok, auto-conexão. | `templates/config.json` |
| `locales/<code>.json` | Adiciona um idioma ou sobrescreve qualquer texto da interface. | `templates/locale.es.json` |
| `custom.css` | CSS extra carregado depois do tema padrão (`/custom.css`). | — |
| `rules.default.json` | Regras iniciais usadas quando `rules.json` ainda não existe. | `templates/rules.default.json`, `templates/rules.pt-BR.json` |
| `gifts.json` | Presentes extras/sobrescritos para catálogo e simulador. | `templates/gifts.json` |
| `rules.json` | Regras ativas (criado no primeiro boot, editável no painel/API). | gerado |
| `music.json`, `music/` | Playlist e uploads de música. | gerado |

## 1. Idioma e locales

- Idiomas embutidos: **`en` (padrão)** e **`pt-BR`**.
- A fonte de verdade das chaves é [`src/web/locales/en.json`](../../src/web/locales/en.json); `pt-BR.json` precisa ter as mesmas chaves (há teste unitário garantindo paridade).
- Painel web e estúdio nativo leem o mesmo catálogo; chaves com prefixo `studio.` são usadas pelo estúdio nativo.
- O idioma ativo é `language` em `config.json` (altere em **Configurações → Identidade visual e idioma**, no seletor da barra superior ou via `PUT /api/v1/config`).

### Adicionar um idioma

1. Copie `templates/locale.es.json` para `opentik-data/locales/es.json` (o código é o nome do arquivo sem `.json`).
2. Traduza as chaves que quiser. O arquivo pode ser **aninhado** (`{ "nav": { "dashboard": "Panel" } }`) ou **plano** (`{ "nav.dashboard": "Panel" }`); as chaves são achatadas com ponto.
3. Defina `_meta.label` (nome exibido no seletor) e opcionalmente `_meta.dir` (`ltr` ou `rtl`).
4. Chaves faltantes caem automaticamente para o **inglês**. Locales personalizados aparecem no seletor com `✦` e em `GET /api/v1/i18n`.

```json
{
  "_meta": { "label": "Español" },
  "nav": { "dashboard": "Panel", "settings": "Ajustes" },
  "conn": { "title": "Conecta tu directo", "connect": "Conectar" }
}
```

### Sobrescrever textos embutidos (white-label)

Crie um arquivo parcial com o mesmo código de um idioma embutido, por exemplo `opentik-data/locales/pt-BR.json` ou `opentik-data/locales/en.json`:

```json
{ "quick": { "title": "Interações de teste" }, "studio": { "kicker": "MEU ESTÚDIO" } }
```

Suas chaves são mescladas **sobre** o idioma embutido. Não precisa reiniciar nem recompilar; recarregue o painel (ou troque de idioma) para ver o resultado.

> Locales personalizados são arquivos locais do administrador. Eles podem conter marcação HTML nos valores (algumas dicas embutidas usam `<code>`), então só instale arquivos de locale confiáveis.

### API de idiomas

- `GET /api/v1/i18n` → `{ "default": "en", "languages": [{ "code", "label", "builtin", "dir" }] }`
- `GET /api/v1/i18n/{code}` → objeto plano `{ "chave": "texto" }` mesclado sobre o inglês.

## 2. Identidade visual

Edite `config.json` (ou **Configurações**):

```json
{
  "language": "pt-BR",
  "brand_name": "MinhaLive Engine",
  "brand_tagline": "Interação em tempo real para a minha comunidade",
  "tiktok_signer_url": "",
  "tiktok_user_agent": "Mozilla/5.0 ...",
  "auto_connect_provider": "",
  "auto_connect_channel": ""
}
```

- `brand_name` (até 40 caracteres) aparece no topo do painel, no estúdio nativo, no título da aba, em `/api/v1/health` (`name`) e em `/api/v1/status` (`server.name`).
- `brand_tagline` (até 80 caracteres) aparece abaixo do nome.
- O nome do binário, dos pacotes dos plugins e os avisos de licença não mudam com o branding; isso fica nos arquivos do repositório (veja o [checklist](#6-checklist-white-label)).

## 3. CSS personalizado

Crie `opentik-data/custom.css`. Ele é servido em `/custom.css` e carregado **depois** do tema padrão, então qualquer regra vence os padrões:

```css
:root {
  --pink: #22d3ee;      /* destaque principal (botões, badges, realces) */
  --mint: #a3e635;      /* destaque secundário */
}
.brand-mark { background: linear-gradient(135deg, #22d3ee, #6366f1); }
.conn-card::before { background: linear-gradient(90deg, transparent, #22d3ee, transparent); }
```

As variáveis úteis estão no topo de [`src/web/style.css`](../../src/web/style.css): `--bg`, `--panel`, `--line`, `--text`, `--muted`, `--pink`, `--mint`, `--amber`, `--violet`, `--blue`, `--red`, `--green`, `--radius`, `--font`. Algumas regras antigas ainda têm o rosa original em `rgba()`; sobrescreva a classe específica se quiser uma paleta 100% consistente. Para trocar o favicon ou o SVG inline da marca, edite `src/web/favicon.svg` / `src/web/index.html` em um fork.

O estúdio nativo usa um tema egui (constantes no topo de `src/studio.rs`); `custom.css` vale para o painel web. `brand_name` vale para os dois.

## 4. Regras e presets são dados, não código

O motor não traz lógica de jogo. Ações são strings interpretadas pelo **seu** jogo/plugin:

```json
{ "action": "spawn", "target": "void_dragon", "amount": 1 }
```

Aqui `void_dragon` é arbitrário — mapeie para qualquer ator, prefab, entidade ou comando que o seu jogo entenda. Você pode renomear alvos, adicionar ações ou criar regras totalmente diferentes pelo painel, API ou `rules.json`.

### Regras iniciais personalizadas

1. Pare o OpenTik.
2. Copie `templates/rules.pt-BR.json` (nomes em português) ou `templates/rules.default.json` (inglês) para `opentik-data/rules.default.json` e edite à vontade. Cada regra aceita:
   ```json
   {
     "name": "Presente → Ação",
     "trigger": "gift",
     "filter": "Rose | Doughnut",
     "min_quantity": 1,
     "combo_each": false,
     "cooldown_ms": 500,
     "actions": [{ "action": "spawn", "target": "minha_entidade", "amount": 2, "text": "" }]
   }
   ```
3. Se `opentik-data/rules.json` **não** existir, o OpenTik usa `rules.default.json` (quando válido) ou o template embutido, e então grava `rules.json`. Para regenerar a partir do template depois, faça backup e apague `rules.json` antes de reiniciar.

Os limites de validação estão em [RULES.md](RULES.md). Regras inválidas são descartadas no carregamento.

### Catálogo de presentes personalizado

`opentik-data/gifts.json` aceita um array de `{ "id": número, "name": texto, "diamonds": número }`. Entradas sobrescrevem presets embutidos com o mesmo nome (sem diferenciar maiúsculas) ou adicionam novos. Eles são usados pelo simulador (busca automática de `gift_id`/`diamonds`) e exibidos no catálogo; eventos reais continuam atualizando o catálogo dinamicamente.

```json
[
  { "id": 900001, "name": "Custom Star", "diamonds": 50 },
  { "id": 5655, "name": "Rose", "diamonds": 2 }
]
```

## 5. Portas e uso genérico

- CLI: `--host`, `--port`, `--data-dir`, `--headless`, `--studio`. Use `--port 0` para porta efêmera em testes.
- O servidor expõe apenas transportes genéricos (REST, WebSocket, SSE); qualquer linguagem, engine, overlay ou bot pode consumir. Os plugins Godot/Unity/Unreal são clientes de referência, não dependências obrigatórias.
- `POST /api/v1/connect` aceita `provider`, `channel` e `room_id` opcional; o provedor `relay` transforma qualquer WebSocket com JSON OpenTik/TikFinity em eventos.
- Para expor o OpenTik a outras máquinas, mantenha o servidor HTTP em loopback e coloque um proxy TLS autenticado na frente (veja [SECURITY_PRIVACY.md](SECURITY_PRIVACY.md)).
- Instaladores/CI podem pré-popular `opentik-data/` (`config.json`, `locales/`, `custom.css`, `rules.default.json`, `gifts.json`) na sua distribuição.

## 6. Checklist white-label

O que dá para mudar sem tocar no Rust:

- [ ] `brand_name`, `brand_tagline` → painel, estúdio, health/título.
- [ ] `language` + `opentik-data/locales/<code>.json` → qualquer idioma ou texto alternativo.
- [ ] `opentik-data/custom.css` → cores, tipografia, espaçamento, ajustes de logo.
- [ ] `rules.default.json` → automações iniciais do seu jogo.
- [ ] `gifts.json` → presentes extras/sobrescritos do catálogo.

O que fica em arquivos-fonte (apenas em fork):

- [ ] Nome do binário (`Cargo.toml`, uso em `src/main.rs`), `brand_name`/`brand_tagline` padrão em `model::Config::default()`.
- [ ] Nomes de plugins/pacotes (`plugin.cfg`, `package.json`, `OpenTikLiveBridge.uplugin`, namespaces) e título da janela do estúdio nativo (`src/studio.rs`, `run_native`).
- [ ] Favicon/SVG da marca (`src/web/favicon.svg`, `src/web/index.html`), tokens do tema (`src/web/style.css`), cores do egui (`src/studio.rs`).
- [ ] Locales embutidos (`src/web/locales/en.json`, `pt-BR.json`) e regras padrão embutidas (`templates/rules.default.json`).

Pela [Licença OpenTik Community](../../LICENSE), uso, modificação e redistribuição gratuitos são permitidos; **vender o software ou réplicas/rebrands é proibido**. Rebrands gratuitos devem manter a licença e os avisos de copyright, e não podem sugerir endosso do projeto OpenTik.

## 7. Receitas rápidas

**Interface em espanhol sem código, no primeiro uso:**

```powershell
# Windows PowerShell
New-Item -ItemType Directory -Force opentik-data\locales | Out-Null
Copy-Item templates\locale.es.json opentik-data\locales\es.json
# Defina "language": "es" em opentik-data/config.json (ou use o seletor na barra superior)
```

```bash
# Linux/macOS
mkdir -p opentik-data/locales
cp templates/locale.es.json opentik-data/locales/es.json
```

**Marca própria para equipe/comunidade:**

```json
{ "language": "pt-BR", "brand_name": "MinhaLive Engine", "brand_tagline": "Interação em tempo real para o meu jogo" }
```

**Jogo genérico com ações próprias:** mantenha os nomes de ação (`spawn`, `heal`, `damage`, `give_coins`, `command`, `overlay`, `sound`, `chat_reply`, `custom`) e mapeie `target`/`text`/`amount` no código do seu plugin — não é preciso alterar o OpenTik.

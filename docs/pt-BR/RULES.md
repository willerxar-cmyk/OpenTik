# Motor de regras

As regras transformam eventos normalizados em **ações** para o jogo. Elas ficam em `opentik-data/rules.json`, são editáveis pelo painel **Regras**, pela API REST (`/api/v1/rules`) e pelo estúdio nativo (ativar/excluir). O motor é determinístico e avaliado na thread assíncrona do servidor, sem bloquear a renderização.

## Estrutura

```json
{
  "id": "uuid",
  "name": "Rosa → Slime",
  "enabled": true,
  "trigger": "gift",
  "filter": "Rose",
  "min_quantity": 1,
  "combo_each": false,
  "cooldown_ms": 0,
  "actions": [
    { "action": "spawn", "target": "slime", "amount": 1, "text": "" }
  ]
}
```

| Campo | Papel |
| --- | --- |
| `name` | Nome exibido no painel e nos eventos `action` (1–80 caracteres). |
| `enabled` | Regra desativada é ignorada sem perder configuração. |
| `trigger` | `gift`, `chat`, `like`, `follow`, `share`, `subscribe`, `join`. |
| `filter` | Filtro textual do gatilho (presente ou chat). |
| `min_quantity` | Quantidade mínima (presente) ou marco (curtidas). |
| `combo_each` | Em presentes, dispara em cada tick do combo em vez de só ao completar. |
| `cooldown_ms` | Intervalo mínimo entre disparos da mesma regra (0–3.600.000 ms). |
| `actions` | Até 8 ações executadas em sequência quando a regra casa. |

A API valida e normaliza toda regra antes de salvar: nome obrigatório, gatilho e ações conhecidos, limites de tamanho, `amount` entre -1.000.000 e 1.000.000, pelo menos uma ação e no máximo oito. Erros retornam `400` com `{ "error": "..." }`.

## Gatilhos

### Presente (`gift`)

- `filter`: nome exato do presente, sem diferenciar maiúsculas. Vazio = qualquer presente. Use `|` para alternativas: `Rose | Doughnut`.
- `min_quantity`: quantidade mínima do combo (`quantity`). Ex.: `5` exige combo de 5 ou mais.
- **Combos:** ao completar, `combo_completed` é `true` e `quantity` é o total do combo. Com `combo_each: false` (padrão), ticks intermediários (`combo_completed: false`) não disparam a regra. Com `combo_each: true`, cada tick é avaliado e o jogo recebe a ação múltiplas vezes.
- Estatísticas (`gifts`, `diamonds`) e pontos do espectador só contam quando o combo é concluído; o catálogo de presentes é atualizado ao completar.
- Presentes desconhecidos são aceitos: usam o nome enviado e os diamantes informados (ou 0) e entram no catálogo.

### Comentário (`chat`)

- `filter`: comparação exata sem diferenciar maiúsculas (`!fire` casa com `!FIRE`, não com `!fireball`).
- Use `|` para alternativas (`!heal | !vida`) e `*` no final para prefixo (`!fire*`).
- Vazio = qualquer comentário (use com cooldown para evitar spam).
- `min_quantity` não é usado; `combo_each` não é usado.

### Curtidas (`like`)

- `min_quantity` é o **marco** (padrão prático: `100`; zero é tratado como `1`).
- O servidor acumula `stats.total_likes`; cada evento `like` traz `count` (delta) e `total_likes` (acumulado).
- A regra dispara quando o total cruza um novo múltiplo do marco: de 0→100 dispara 1 vez; de 110→230 cruza 200 e dispara 1 vez; de 0→350 dispara 3 vezes (limitado a 100 cruzamentos por evento).
- Uma regra de curtidas criada depois de já existirem curtidas começa a contar a partir do total anterior ao próximo evento — não dispara por curtidas antigas.
- `filter` e `combo_each` não são usados.

### Seguidor (`follow`), Compartilhamento (`share`), Inscrição (`subscribe`) e Entrada (`join`)

- Qualquer evento do tipo dispara a regra; `filter` e `min_quantity` não são usados.
- Combine com `cooldown_ms` se quiser limitar ações em enxurradas de entradas (ex.: `join`).

## Ações

Cada ação vira um evento independente `type: "action"` e é transmitida pelo WebSocket/SSE. O evento carrega o contexto do evento original (usuário, presente, quantidade etc.) além de `rule_id` e `rule_name`.

| `action` | Campos usados | Exemplo de interpretação no jogo |
| --- | --- | --- |
| `spawn` | `target`, `amount` | Criar `amount` criaturas `target` (slime, void_dragon, npc, chest, ally). |
| `heal` | `target`, `amount` | Curar `target` em `amount` (player). |
| `damage` | `target`, `amount` | Causar dano. |
| `give_coins` | `target`, `amount` | Adicionar moeda virtual. |
| `command` | `target`, `amount`, `text` | Executar comando do jogo (`fireball`, `multiply_enemies`...). |
| `overlay` | `target`, `text` | Mostrar alerta/overlay. |
| `sound` | `target`, `amount` | Tocar som (`target`) com volume (`amount`). |
| `chat_reply` | `text` | Responder no chat (se o cliente implementar o envio). |
| `custom` | `target`, `amount`, `text` | Uso livre pelo jogo. |

`amount` é inteiro; `0` é válido e útil para ações que não usam valor (ex.: `chat_reply`). `text` é omitido quando vazio.

## Cooldown

- Controlado por regra (`rule.id`), em memória; não é persistido.
- A primeira execução de uma regra nunca é bloqueada.
- Em regras de curtidas, o marco avança mesmo quando o cooldown bloqueia o disparo (o cooldown limita a taxa, não acumula dívida).
- Editar ou excluir uma regra limpa seu cooldown e seu marco de curtidas.

## Presets

O OpenTik inicia com nove regras em inglês definidas em `templates/rules.default.json` (Rose → Slime, Doughnut → Heal etc.). Você pode desativá-las, editá-las ou excluí-las. Para trocar os presets sem recompilar, copie `templates/rules.pt-BR.json` (ou crie o seu) para `opentik-data/rules.default.json` antes do primeiro boot — quando `rules.json` ainda não existe, esse arquivo é usado como template inicial. Se `rules.json` não existir, os presets são gravados; se existir uma lista vazia, ela é respeitada (nenhuma regra é recriada).

## Exemplos de receitas

**Combo de 5 presentes iguais → multiplicar inimigos por 2 (uma vez por combo):**

```json
{
  "name": "Combo 5+ → Multiplicar inimigos",
  "trigger": "gift",
  "filter": "",
  "min_quantity": 5,
  "combo_each": false,
  "cooldown_ms": 5000,
  "actions": [{ "action": "command", "target": "multiply_enemies", "amount": 2 }]
}
```

**Cada tick de presente durante o combo → spawn individual (modo “presente a presente”):**

```json
{
  "name": "Cada presente invoca slime",
  "trigger": "gift",
  "filter": "Rose",
  "min_quantity": 1,
  "combo_each": true,
  "cooldown_ms": 0,
  "actions": [{ "action": "spawn", "target": "slime", "amount": 1 }]
}
```

**Dano em chefe a cada 100 curtidas, com cooldown:**

```json
{
  "name": "Curtidas ferem o chefe",
  "trigger": "like",
  "min_quantity": 100,
  "cooldown_ms": 1000,
  "actions": [{ "action": "damage", "target": "boss", "amount": 50 }]
}
```

**Comando de chat com prefixo e múltiplas ações:**

```json
{
  "name": "!party → festa",
  "trigger": "chat",
  "filter": "!party",
  "cooldown_ms": 3000,
  "actions": [
    { "action": "overlay", "target": "party", "text": "Festa liberada!" },
    { "action": "sound", "target": "party_horn", "amount": 80 },
    { "action": "spawn", "target": "confetti", "amount": 20 }
  ]
}
```

## Depuração

- Use a aba **Simulador** ou `POST /api/v1/events/simulate`; a resposta traz `actions` disparadas.
- O monitor de eventos mostra o evento de entrada seguido das ações (`⚡`).
- `GET /api/v1/events?limit=50` traz o histórico recente em memória.
- Para isolar uma regra, desative as demais no painel e observe o log da simulação.
- Regras inválidas não são carregadas na inicialização (são descartadas); corrija por `rules.json` ou recrie pelo painel.

## Observações

- O motor não executa código vindo do chat. O chat apenas compara texto com filtros e emite ações tipadas.
- O editor web cobre todos os campos e segue o idioma da interface; o estúdio nativo permite ativar/desativar e excluir regras e aponta para o painel web para edição completa. Nomes de regras e textos de ações são dados do usuário e não são traduzidos.
- O editor visual em grafo (estilo Blueprints) está no roadmap; o modelo atual é uma lista de regras com gatilho → filtro → ações.

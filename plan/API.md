# API v0.0.1 — identidade, descoberta e sinalização

**Anexo de [`SPECs.md`](SPECs.md).** Contrato do **servidor mínimo** entre clientes e backend. Formas de
dados: [`DATA_MODEL.md`](DATA_MODEL.md). Regras de comportamento: [`CONTRACT.md`](CONTRACT.md).

O servidor expõe **apenas** identidade, diretório de nós e sinalização WebRTC. Não há API de feature:
a maior parte da comunicação é **peer-to-peer direta por WebRTC**, e o servidor é seed, diretório e
sinalizador, com STUN/TURN gerenciados pela Cloudflare.

Base: `https://api.pekwaab.app` (alpha: `https://alpha-api.pekwaab.app`). WebSocket: `wss://…/v1/signal`.

---

## 1. Princípios

1. **P2P primeiro, com o BE como conjunto de nós duráveis.** Perigos, semáforos, trânsito,
   compartilhamentos e **blobs de seed verificados** viajam em data channels WebRTC. Os pods comunitários do BE
   participam como nós sempre online e persistem os dados em stores próprios; conteúdo efêmero de peer e dados privados do
   motorista não vão para o banco.
2. **Servidor = seed + rendezvous + pods comunitários.** Ele apresenta nós elegíveis, encaminha SDP/ICE, serve
   **seed estático** publicado em S3 somente leitura (tiles, catálogo, assets) e mantém um nó WebRTC sempre
   online com os dados comunitários no Postgres.
3. **Login obrigatório para o servidor.** Google, Apple ou Microsoft (OIDC). Sem sessão válida não há nó,
   descoberta nem sinalização. O modo local (mapa, veículo, settings) não exige conta; sincronização de
   configuração entre dispositivos é P2P.
4. **Anonimato de conta, não de rede.** Um peer conhece um `peer_ref` efêmero, a chave pública de sessão e
   o **IP** da conexão direta ou o **relay** TURN. Conta, e-mail, nome, provedor e `node_id` não cruzam o
   fio P2P. Só um nó autenticado entra no rendezvous/sinalização; não há descoberta anônima de peers.
5. **SDP self-hosted, ICE Cloudflare e IPv6-first.** Offer/answer SDP e candidatos ICE são gerados pelos
   clientes e trocados pelo `signal` self-hosted; a Cloudflare fornece apenas STUN/TURN. O caminho preferido
   é IPv6 direto (`host`/`srflx`), depois IPv4 direto e, por fim, TURN. Em conexão direta o peer vê o IP; em
   relay, vê o endereço do TURN.
6. **Minimização.** O servidor guarda conta, sessão, nó e metadados de abuso pelo menor tempo possível.
   Sem histórico de localização do motorista, sem dados privados de rota/telemetria e sem e-mail.
7. **Nós duráveis.** Cada pod comunitário participa como qualquer peer e mantém o estado no seu store para
   recompartilhar. Se não houver peers, ele responde; se o P2P e os pods falharem, o cliente usa cache local.
8. **S3 é estático.** Tiles, catálogo e assets ficam em S3 read-only e são redistribuíveis por P2P; perigos,
   semáforos e trânsito **não** ficam em S3.
9. **Seed cacheado e servido por peers.** Objetos estáticos são content-addressed e verificáveis; o cliente
   tenta peers antes do S3, e o S3 é origem/fallback para evitar sobrecarregar a taxa do MEGA.

---

## 2. Convenções

| Item | Regra |
|---|---|
| Corpo | JSON UTF-8; `Content-Type: application/json` em escrita |
| Erro | `{"error": "mensagem", "code": "código", "request_id": "…"}`; `code` é aditivo e é o contrato de branching |
| Auth | Web: cookie `__Host-pekwaab_session` (HttpOnly, Secure, SameSite=Lax). Nativo: `Authorization: Bearer <session_token>` |
| CSRF | Escrita autenticada por cookie exige `X-Pekwaab-CSRF` (valor de `GET /v1/auth/session`) e `Origin` permitida |
| IDs | opacos, prefixados: `acc_`, `nd_`, `pr_`, `sig_`; nunca derivar significado de bits |
| Tempo | `*_ms`, epoch UTC |
| Rede | somente HTTPS/WSS; HSTS; sem token em query string |
| Corpo máximo | 16 KiB (padrão), 64 KiB (sinalização), 32 KiB (envelope P2P) |
| Rate limit | por conta, por nó e por IP; `429` com `Retry-After` |
| Cache | `/v1/auth/*` e respostas de nó: `Cache-Control: no-store` |
| Versão | `/v1`; mudança incompatível cria `/v2`, nunca muda o significado de um campo |

### 2.1 Códigos de erro

| `code` | HTTP | Quando |
|---|---|---|
| `validation_failed` | 400 | entrada inválida; a mensagem nomeia campo e motivo |
| `unauthorized` | 401 | sessão ausente, expirada ou revogada |
| `forbidden` | 403 | conta sem permissão para o nó/recurso |
| `not_found` | 404 | nó, peer ou recurso ausente/expirado |
| `conflict` | 409 | nó já registrado ou estado incompatível |
| `rate_limited` | 429 | limite por conta/nó/IP; `Retry-After` |
| `node_expired` | 410 | nó passou do TTL; recrie o nó |
| `peer_unavailable` | 404/409 | peer válido saiu/expirou; sem banimento |
| `ip_banned` | 403 | IP em banimento de 24 h por `peer_ref` inválido repetido; `retry_after_s` |
| `peer_unreachable` | 409 | ICE não conectou mesmo com TURN; sem caminho de rede |
| `turn_unavailable` | 503 | Cloudflare TURN indisponível; direto ainda possível |
| `seed_unavailable` | 502/503 | S3 indisponível ou dataset não configurado |
| `community_unavailable` | 503 | store/pod comunitário indisponível |
| `method_not_allowed` | 405 | método diferente de GET/HEAD no proxy de seed |
| `not_configured` | 503 | serviço sem configuração (ex.: `DATABASE_URL` ausente) |
| `provider_error` | 502 | Google/Apple/Microsoft falhou; nunca vaza payload do provedor |
| `internal` | 500 | erro não tratado; só `request_id` |

Nunca vazar payload de provedor, SQL, caminho de arquivo, token, e-mail ou stack. Isso vai para o log com
`request_id`.

### 2.2 Idempotência

- `POST /v1/nodes` aceita `Idempotency-Key` (UUID). Replay devolve o mesmo `node_id` e não cria um segundo
  nó.
- `POST /v1/turn` aceita `Idempotency-Key`; replay devolve o mesmo `iceServers` até o TTL.
- Sinalização **não** é idempotente por chave; a mensagem tem `id` e o receptor deduplica.
- A chave é escopada à conta e expira em 10 min.

### 2.3 Borda

- Só o gateway é público. `auth`, `directory`, `signal`, `turn`, `community` e `seed` escutam em portas internas.
- O gateway preserva método, path, query, headers, corpo e status; remove hop-by-hop; recomputa `Host`.
- CORS restrito às origens do app; WebSocket valida `Origin`.
- `/health`, `/v1/auth/providers` e `GET/HEAD /v1/seed/*` são públicos. Todo o resto exige sessão.

---

## 3. Autenticação (OIDC)

Provedores: `google`, `apple`, `microsoft`. O servidor é cliente confidencial OIDC; o cliente nunca vê
`client_secret` nem fala direto com o provedor.

### 3.1 Fluxo

```text
app                         servidor                         provedor
 │  POST /auth/start           │                                │
 │───────────────────────────► │ cria transação (10 min)         │
 │ ◄── authorization_url ───── │                                │
 │  abre navegador do sistema ─────────────────────────────────► │
 │                             │ ◄──── code (redirect fixo) ──── │
 │                             │ troca code, valida ID token     │
 │ ◄── redirect_uri?login_code ┤                                │
 │  POST /auth/exchange        │                                │
 │───────────────────────────► │ valida PKCE, cria sessão        │
 │ ◄── session_token ───────── │                                │
```

- **PKCE S256** entre app e servidor; **state** e **nonce** validados no callback.
- O `redirect_uri` do provedor é fixo por provedor e aponta para o servidor. O app recebe o retorno em
  `redirect_uri` próprio (web: mesma origem; nativo: `pekwaab://auth`).
- `login_code` é opaco, one-time, TTL 60 s; nunca é sessão.
- Apple: `sub` é a chave; e-mail e nome não são pedidos nem armazenados. Google/Microsoft idem.
- Conta é criada no primeiro login; não há vínculo entre provedores na v1 (cada provedor = uma conta).
  Vínculo é `TODO` rastreável, não requisito.

### 3.2 Endpoints

#### `GET /v1/auth/providers`

Público.

```json
{ "providers": [ { "id": "google", "enabled": true }, { "id": "apple", "enabled": true }, { "id": "microsoft", "enabled": true } ] }
```

#### `POST /v1/auth/start`

```json
{
  "provider": "google",
  "redirect_uri": "https://app.pekwaab.app/auth/callback",
  "code_challenge": "base64url(sha256(verifier))",
  "code_challenge_method": "S256",
  "state": "opaque-do-cliente",
  "client": "web"
}
```

`200`:

```json
{ "authorization_url": "https://accounts.google.com/o/oauth2/v2/auth?…" }
```

`400 validation_failed` para provedor desabilitado, `redirect_uri` fora da allowlist ou PKCE ausente.
`client` ∈ `web` | `native`; nativo usa um `redirect_uri` de scheme próprio (`pekwaab://auth`).

#### `GET /v1/auth/callback/{provider}`

Recebe `code` e `state` do provedor. Valida, troca o code, valida o ID token (`iss`, `aud`, `exp`, `nonce`)
e redireciona para o `redirect_uri` da transação:

```text
https://app.pekwaab.app/auth/callback?login_code=lc_…&state=opaque-do-cliente
```

Falha do provedor redireciona com `error=provider_error` e `state`; nunca com dados do provedor.

#### `POST /v1/auth/exchange`

```json
{ "login_code": "lc_…", "code_verifier": "verifier-do-app" }
```

`200`:

```json
{
  "expires_at_ms": 1730000000000,
  "refresh_at_ms": 1729000000000,
  "account": { "account_id": "acc_…" }
}
```

| Campo extra | Web | Nativo |
|---|---|---|
| `session_token` | ausente (cookie HttpOnly) | presente, uma vez; guardar no keychain/Keystore |

- `login_code` é consumido; replay → `401 unauthorized`.
- `client: "web"` recebe `Set-Cookie: __Host-pekwaab_session=…` e **não** recebe `session_token` no corpo.
- `client: "native"` recebe `session_token` e guarda no keychain/Keystore; nunca em log.
- `session_token` é opaco, 256 bits, TTL 7 dias; o servidor guarda só o hash.

#### `GET /v1/auth/session`

Requer sessão.

```json
{
  "account_id": "acc_…",
  "provider": "google",
  "expires_at_ms": 1730000000000,
  "csrf_token": "csrf_…",
  "nodes": [ { "node_id": "nd_…", "expires_at_ms": 1730000120000 } ]
}
```

O `csrf_token` é exigido em escrita por cookie. Não retorna e-mail, nome, foto ou `sub` do provedor.

#### `POST /v1/auth/refresh`

Rotaciona a sessão; a anterior é revogada. `200` com o mesmo shape de `/auth/exchange` (cookie para web, token para nativo).

#### `POST /v1/auth/logout`

Revoga a sessão atual e os nós pertencentes a ela. `204`.

#### `DELETE /v1/auth/account`

Remove conta, sessões, nós e chaves públicas. `204`. Conteúdo P2P não é armazenado pelo
servidor, então não há o que apagar além dos metadados.

### 3.3 Sessão e conta

| Item | Regra |
|---|---|
| `account_id` | opaco, gerado no servidor; nunca derivado de `sub` ou e-mail |
| Chave de identidade | `(issuer, subject)` único; um registro por provedor |
| Dados armazenados | `account_id`, `(issuer, subject)`, `created_at_ms`, `last_seen_at_ms`; **sem** e-mail/nome/foto |
| Sessão | token opaco de 256 bits, hash no servidor; TTL 7 dias; refresh rotativo |
| Nós por conta | até 5; cada device é um nó |
| Revogação | logout, expiração, `DELETE /account`, abuso confirmado |
| Vínculo entre provedores | fora da v1; contas separadas |

---

## 4. Nós

Um **nó** é uma instância do app autenticada e online, capaz de abrir data channels. O `node_id` é privado
do dono e do servidor; peers nunca o veem.

### `POST /v1/nodes`

```json
{
  "kind": "user",
  "cell": "6gkzw",
  "prefer_ipv6": true,
  "capabilities": ["hazard", "traffic", "signal", "route"],
  "public_key": "base64(ed25519-public-key)",
  "client": { "platform": "web", "version": "0.0.1" }
}
```

`201`:

```json
{
  "node_id": "nd_…",
  "kind": "user",
  "coverage": "cell",
  "peer_ref": "pr_…",
  "epoch": 1730000000000,
  "expires_at_ms": 1730000120000,
  "heartbeat_s": 30,
  "rendezvous_url": "/v1/rendezvous",
  "signal_url": "wss://api.pekwaab.app/v1/signal",
  "ice_policy": "all",
  "ip_family_policy": "ipv6-first",
  "turn_url": "/v1/turn",
  "ice_servers": [ { "urls": ["stun:stun.cloudflare.com:3478"] } ]
}
```

- `kind` ∈ `user` | `seed`. `seed` é um pod comunitário do BE, autenticado por `X-Service-Token`
  (não por OIDC), sem conta. Pods `seed` usam `coverage: "all"` e cobrem **todas as células/tópicos**, não
  uma região; ficam sempre online.
- Em nó `user`, `cell` é geohash **5–6** (grosso, ~5 km/1 km) e o servidor não recebe coordenada exata nem
  histórico. Em nó `seed`, `cell` é dispensável: `coverage: "all"` cobre todas as células. O ponto do evento
  comunitário chega no envelope.
- `public_key` é a chave de sessão usada nos envelopes P2P; rotaciona a cada época (10 min) e ao trocar de `cell`, junto do
  `peer_ref`. O cliente gera a nova chave e a registra via `PATCH` antes de `next_epoch_ms`.
- `peer_ref` é derivado de `HMAC(segredo, node_id, epoch, cell)` e rotaciona a cada época (10 min). Para
  `seed` global, `cell` é `"*"`, gerando um `peer_ref` estável por época para todas as regiões.
- A rotação de `peer_ref`/chave vale para **novas conexões**; um data channel já aberto mantém a
  identidade até fechar.
- Um nó expira em 120 s sem heartbeat; expirado não recebe sinalização nem aparece no rendezvous.
- `Idempotency-Key` opcional; replay devolve o mesmo nó.

### `PATCH /v1/nodes/{node_id}`

Atualiza `cell`, `capabilities` e/ou `public_key`. `200` com o nó atualizado. Nó `seed` não troca de
`cell`: sua cobertura é `all`; ele só atualiza chave/capacidades. Trocar `cell` força nova
época e novo `peer_ref`. Trocar `public_key` é permitido no máximo uma vez por época ou por troca de `cell`; a chave anterior
não é aceita em envelopes novos.

### `POST /v1/nodes/{node_id}/heartbeat`

```json
{ "expires_at_ms": 1730000120000, "peer_ref": "pr_…", "epoch": 1730000000000, "next_epoch_ms": 1730000060000, "rotate_key": false }
```

`rotate_key: true` quando a próxima época começa antes do próximo heartbeat; o cliente gera nova chave e
faz `PATCH` com `public_key` antes de `next_epoch_ms`.

`410 node_expired` se o nó já expirou; recrie.

### `DELETE /v1/nodes/{node_id}`

`204`. Fecha sinalização e invalida `peer_ref` do nó.

### Regras

- Toda rota de nó de usuário exige sessão e confere `account_id` do dono. Nó `seed` usa `X-Service-Token` e não tem conta.
- `capabilities` é subconjunto de `hazard`, `traffic`, `signal`, `route`; valor desconhecido é `400`.
- Um nó não pode ler outro nó; `404` para não revelar existência.
- O servidor nunca devolve `node_id` de outro nó nem mapeia `peer_ref` → conta para o cliente.

---

## 5. Descoberta (seed/rendezvous)

### `GET /v1/rendezvous?cell=6gkzw&topic=hazard&limit=8`

Requer sessão e header `X-Node-Id: nd_…`.

```json
{
  "cell": "6gkzw",
  "topic": "hazard",
  "epoch": 1730000000000,
  "next_epoch_ms": 1730000600000,
  "peers": [
    {
      "peer_ref": "pr_…",
      "public_key": "base64…",
      "capabilities": ["hazard"],
      "seed": false,
      "expires_at_ms": 1730000180000
    }
  ]
}
```

- `limit` 1–32, padrão 8; sem paginação (evita enumeração).
- Só a mesma `cell` e o mesmo `topic`; `cell` ausente é `400`.
- `seed: true` identifica um nó-semente do servidor. Os pods comunitários são `seed: true`, com `coverage: "all"`, e são devolvidos para qualquer `cell` do seu `topic`; persistem no próprio store. Os demais seeds só sinalizam.
- A resposta do rendezvous não contém `node_id`, conta, IP, coordenada ou histórico; o IP só aparece no ICE da conexão direta.
- Rate limit: 1 req/s por nó; `429` acima disso.
- Sem peers → `200` com `peers: []`; nunca inventar peer.
- **Regiões de interesse são locais.** O cliente calcula as `cell` que cobrem suas regiões/rota e consulta
  o rendezvous por célula; o servidor não guarda lista de regiões, interesses ou histórico.

### Tópicos

| Tópico | Conteúdo |
|---|---|
| `hazard` | reporte, voto e expiração de perigo |
| `traffic` | snapshot de trânsito com fonte e validade |
| `signal` | estado de semáforo com fonte, confiança e validade |
| `route` | compartilhamento de rota/ETA entre nós |
| `seed` | cache P2P de objetos estáticos (tiles, catálogo, assets) |

Tópicos novos exigem contrato em [`CONTRACT.md`](CONTRACT.md) e fixture; o servidor só roteia o nome.

### 5.1 Regiões de interesse

| Campo | Tipo | Regra |
|---|---|---|
| `cell` | geohash 5–6 | célula que o motorista quer acompanhar |
| `topic` | enum | `hazard`, `traffic`, `signal`, `route` |
| `radius_m` | u32 opcional | raio local para exibição/consulta; não vai ao servidor |
| `priority` | u8 | ordem de atualização local |

- A lista é local (`StoragePort`), não tem endpoint e não é enviada ao servidor.
- O cliente expande regiões/rota em células e chama `GET /v1/rendezvous` por célula/tópico.
- Sync entre dispositivos do mesmo motorista é um envelope P2P cifrado próprio, fora da v0.0.1; não
  existe API de regiões.

---

## 6. Sinalização SDP (self-hosted)

`wss://api.pekwaab.app/v1/signal?node_id=nd_…`

O **SDP offer/answer** e os candidatos ICE são gerados pelos clientes e trocados por este WebSocket
self-hosted. A Cloudflare **não** participa da sinalização; ela só fornece STUN/TURN (seção 7).

- Web: cookie de sessão + `Origin` validada. Nativo: `Authorization: Bearer`. Nó `seed`: `X-Service-Token`.
- O nó precisa existir e estar dentro do TTL; nó de usuário precisa pertencer à conta.
- O servidor **não** guarda SDP/ICE, não faz fila offline e não retransmite após a desconexão.

### 6.1 Mensagens

Cliente → servidor:

```json
{ "type": "hello", "cell": "6gkzw", "topics": ["hazard", "traffic"], "capabilities": ["hazard"] }
{ "type": "signal", "id": "sig_…", "to": "pr_…", "kind": "offer", "payload": { "sdp": "v=0…" } }
{ "type": "signal", "id": "sig_…", "to": "pr_…", "kind": "answer", "payload": { "sdp": "v=0…" } }
{ "type": "signal", "id": "sig_…", "to": "pr_…", "kind": "ice", "payload": { "candidate": "candidate:…" } }
{ "type": "ping", "id": "sig_…" }
```

Servidor → cliente:

```json
{ "type": "welcome", "node_id": "nd_…", "peer_ref": "pr_…", "epoch": 1730000000000, "expires_at_ms": 1730000120000, "heartbeat_s": 30 }
{ "type": "peer", "event": "join", "peer_ref": "pr_…", "public_key": "base64…", "capabilities": ["hazard"], "seed": false }
{ "type": "peer", "event": "leave", "peer_ref": "pr_…" }
{ "type": "signal", "id": "sig_…", "from": "pr_…", "kind": "offer", "payload": { "sdp": "v=0…" } }
{ "type": "pong", "id": "sig_…" }
{ "type": "error", "code": "peer_unavailable", "message": "peer left", "request_id": "…" }
```

### 6.2 Regras

- `kind` ∈ `offer` | `answer` | `ice`; payload opaco, máximo 32 KiB.
- `to` precisa ser um `peer_ref` atual na mesma `cell`/`topic`; inválido entra na política de abuso (6.3); peer válido offline é `peer_unavailable`.
- O servidor encaminha SDP/ICE **sem filtrar** candidatos; `host`/`srflx` para conexão direta e `relay`
  para o TURN da Cloudflare. Em conexão direta o peer vê o IP; em relay, vê o endereço do TURN.
- O cliente prioriza candidatos **IPv6** (host/srflx/relay) e usa IPv4 como fallback; o SDP não é reescrito
  pelo servidor.
- Sem armazenamento: peer offline = `peer_unavailable`; o cliente tenta outro peer ou fica local.
- Limites: 30 mensagens/s, burst 60; frame 64 KiB; abuso fecha com `1008`.
- `welcome` é sempre a primeira mensagem; `hello` deve vir em 10 s ou a conexão fecha.
- Heartbeat do WebSocket: `ping` do cliente a cada 30 s; sem `pong` em 60 s, fecha.

### 6.3 `peer_ref` inválido e banimento

Um `peer_ref` é inválido quando o formato é inválido, está fora da época, pertence a outra `cell`/`topic`
ou não existe. O cliente renova `peer_ref` no heartbeat; referência de época antiga é inválida. Peer válido
que saiu/expirou é `peer_unavailable` e **não** conta para banimento.

- Cada tentativa inválida não é encaminhada e responde `429 rate_limited` com `retry_after_s` exponencial:
  1 s, 2 s, 4 s, 8 s, 16 s (teto 300 s).
- Tentar antes de `retry_after_s` conta como nova violação.
- **5 violações em 10 min** → `403 ip_banned`, `retry_after_s: 86400`; o IP fica banido por 24 h.
- A chave do banimento é `HMAC(IP_HASH_SECRET, ip)`, com TTL de 24 h no Redis; o IP cru não é gravado.
- O contador é por IP e por conta/nó; NAT compartilhado pode afetar vários usuários — o admin pode revogar.
- Vale para o WebSocket de sinalização; `rendezvous` tem rate limit próprio e não revela existência.
- Métricas: `invalid_peer_ref_total`, `ip_bans_total`, `backoff_rejections_total`; log só com hash.

---

## 7. ICE (STUN/TURN Cloudflare)

O **ICE** usa STUN e TURN gerenciados pela Cloudflare (Realtime TURN). O SDP continua self-hosted na seção 6;
a Cloudflare não vê offer/answer nem opera o `signal`. O servidor não opera relay próprio: apenas emite
credenciais efêmeras da Cloudflare. O caminho preferido é IPv6 direto; depois IPv4 direto; TURN por último.

### `POST /v1/turn`

Requer sessão e `X-Node-Id`.

```json
{ "ttl_s": 600, "ice_servers": [
  { "urls": ["stun:stun.cloudflare.com:3478"] },
  { "urls": ["turn:turn.cloudflare.com:3478?transport=udp", "turn:turn.cloudflare.com:3478?transport=tcp", "turns:turn.cloudflare.com:5349?transport=tcp"],
    "username": "…", "credential": "…" }
] }
```

- O servidor chama a API da Cloudflare com `CLOUDFLARE_TURN_KEY_ID`/`_API_TOKEN` e devolve o `iceServers`
  com TTL; cacheia até `ttl_s − 60` e nunca expõe o token ao cliente.
- `ttl_s` padrão 600; credencial expirada exige novo `POST /v1/turn`.
- Rate limit: 1 pedido/5 min por nó; `429` acima. `503 turn_unavailable` se a Cloudflare falhar; o cliente
  ainda pode tentar conexão direta.
- `iceTransportPolicy` padrão `all`: direto primeiro, TURN como fallback. `relay` é opção de privacidade
  (ver 14.2), não o padrão.
- **IPv6-first:** o cliente ordena pares e candidatos com IPv6 antes de IPv4; se a interface/rede não tiver
  IPv6, ou o TURN não alocar IPv6, cai para IPv4 sem falhar. Os hostnames da Cloudflare devem ter AAAA e A.
- O TURN da Cloudflare vê IP/metadados do fluxo; peers veem o endereço do relay, não o IP, quando a
  conexão é relayada. Em conexão direta, o peer vê o IP.
- O servidor continua sem ver mídia/dados; TURN é externo ao BE.

---

## 8. Seed estático (S3 somente leitura)

**Dois sentidos de seed.** *Seed de rede* é o rendezvous (apresenta peers e pode hospedar pods comunitários).
O *seed estático* é o conjunto de artefatos públicos versionados em S3. Ele fica em object storage — não no
banco — e o servidor nunca armazena conteúdo de usuário/P2P ali.

O pipeline/owner publica os artefatos em buckets S3-compatíveis (MEGA S4). O servidor **só lê e proxia**;
nunca escreve. Os clientes também **redistribuem os objetos por P2P** (8.5), para que o S3 seja origem e
fallback, não o caminho de todo download. Perigos, semáforos e trânsito ao vivo continuam P2P e são persistidos pelos pods comunitários, não pelo S3.

| Dataset | Conteúdo | Exemplo de chave |
|---|---|---|
| `tiles` | PMTiles/estilo do mapa | `tiles/2026-12-03/area.pmtiles` |
| `catalog` | POI, postos, preços regionais, índices de busca | `catalog/2026-12-03/poi.pmtiles` |
| `assets` | marca, ícones, textos estáticos | `assets/brand/logo.svg` |

Cada dataset tem manifesto com versão, `sha256`, tamanho e, quando aplicável, assinatura Ed25519. O
cliente valida o manifesto antes de usar o objeto.

### 8.1 Acesso

| Cliente | Como lê | Credencial |
|---|---|---|
| Nativo (Android/iOS) | direto no endpoint S3 | chave **read-only** embutida, escopada aos buckets |
| PWA | `GET/HEAD /v1/seed/{dataset}/{key}` no servidor | sessão não é exigida; o proxy usa a chave read-only do servidor |
| Peer (P2P) | data channel `seed`, em chunks | sem credencial; verifica manifesto/`sha256` antes de usar |

- `dataset` é uma allowlist (`tiles`, `catalog`, `assets`); `key` é caminho normalizado, sem
  `..`, sem query repassada e sem listagem.
- O nativo não depende do servidor para ler seed; a PWA nunca vê a chave S3.
- A chave embutida no nativo é extraível; ela é **read-only** e restrita por bucket policy. Rotação por
  plataforma é obrigatória.

### 8.2 Proxy da PWA

```http
GET /v1/seed/{dataset}/{key}
Range: bytes=0-1048575
```

- Só `GET` e `HEAD`; qualquer outro método → `405 method_not_allowed`.
- Público e rate-limited por IP; não exige sessão (o dado é público). O servidor não loga a chave S3.
- Preserva `Range`, `ETag`, `Content-Type` e `Cache-Control`; responde `404` para objeto ausente e
  `502/503 seed_unavailable` quando o S3 falha.
- Não lista bucket, não aceita `PUT`/`POST`/`DELETE` e não proxia outros hosts.

### 8.3 Boot: prova de somente leitura

No startup, para cada dataset configurado:

1. `HeadBucket` e `GetObject` no objeto de probe devem ser permitidos.
2. `PutObject` em `_readonly_probe/<uuid>` deve ser **negado** (`403`).
3. `DeleteObject` no mesmo prefixo deve ser **negado** (`403`/`404`).

Qualquer escrita/remoção aceita, ou verificação inconclusiva, aborta o startup com
`s3_not_read_only`; o proxy e o resto do servidor não sobem. O log registra dataset e status, nunca a
credencial. A sonda de escrita usa um prefixo descartável com lifecycle curto.

Se o provedor não distinguir `403` de outros erros, a verificação é inconclusiva e o startup aborta.
A verificação roda no boot e pode ser repetida periodicamente; se a credencial passar a escrever, o
servidor para de servir seed e alerta, sem tentar escrever. A chave read-only do nativo é verificada no CI
com a mesma sonda, nunca no app. O comando de operação
`pekwaab-server check-s3 --strict` executa a mesma sonda e sai `0` (read-only comprovado) ou `1`.

Sem `S3_DATASETS`, o seed fica desabilitado e o servidor sobe sem o proxy; com S3 configurado, a prova é
obrigatória. O nativo não faz sonda de escrita (não deve escrever para testar); a garantia vem da bucket
policy e da chave escopada por plataforma.

### 8.4 Configuração

| Variável | Papel |
|---|---|
| `S3_ENDPOINT` / `S3_REGION` | endpoint S3-compatible e região |
| `S3_FORCE_PATH_STYLE` | path-style quando o provedor exige |
| `S3_READONLY_ACCESS_KEY` / `S3_READONLY_SECRET` | credencial read-only do servidor |
| `S3_DATASETS` | mapa `dataset=bucket` (allowlist) |
| `S3_PROBE_OBJECT` | objeto existente por dataset para o `GetObject` |
| `S3_PROXY_MAX_BYTES` | teto por resposta do proxy |
| `S3_PROXY_CACHE_SECONDS` | cache público do proxy |

### 8.5 Distribuição P2P do seed

O S3 é **origem e fallback**; o caminho preferido é o cache P2P, para reduzir egress/rate do MEGA.

- **Objeto:** `id = sha256(bytes)`; o manifesto (dataset, versão, tamanho, `chunk_size`, hashes de chunk e
  assinatura Ed25519 do publisher) é publicado junto.
- **Chunks:** 16 KiB por mensagem (cabe no limite de 32 KiB do envelope); o receptor valida `sha256` do
  objeto e, quando presente, o hash do chunk.
- **Mensagens** no tópico `seed`:
  - `announce`: `{ objects: [{ id, dataset, bytes }], ttl_s }` — peer tem o objeto verificado no cache.
  - `want`: `{ id, offset? }` — pedido de chunks.
  - `chunk`: `{ id, index, offset, data }` — base64; máximo 16 KiB de dados.
  - `done`: `{ id, sha256 }` — fim do objeto; o receptor confere antes de persistir.
- **Fluxo:** rendezvous com `topic=seed` → peers da mesma célula → `announce`/`want` → chunks → verifica →
  cacheia → pode passar a anunciar.
- **Política do cliente:** tenta P2P primeiro; cai para S3 após 2 falhas/timeout de 2 s, sem repetir
  indefinidamente. Serve apenas objetos verificados; cache LRU com limite de bytes.
- **Servir é opt-in fora de Wi-Fi:** por padrão o cliente só envia seed em rede não medida; em celular,
  upload desligado salvo escolha explícita. Limite de upload e de peers simultâneos.
- **Servidor:** só roteia o tópico `seed` no rendezvous; não indexa hashes, não vê chunks e não guarda
  cache. O proxy S3 continua como fallback.
- **Privacidade:** objetos de seed são públicos; peers veem `id`/dataset, o padrão de pedidos e o IP da
  conexão direta. Isso pode sugerir a região (tiles), mas não identifica conta ou `node_id`.
- **TURN Cloudflare:** o seed P2P usa o mesmo ICE/TURN dos demais data channels; conexão que não fecha fica
  no cache local ou cai para o S3.
- **Métrica:** `seed_p2p_bytes_total`, `seed_s3_bytes_total` e taxa de acerto do cache; sem conteúdo.

## 9. Serviços comunitários independentes (pool de nós)

O **BE** é o conjunto de serviços sempre ativos. Cada serviço comunitário é **independente**: processo/pod
próprio, store próprio (Postgres e/ou Redis), **sem banco compartilhado e sem replicação entre pods**. Cada
pod é um nó WebRTC (`kind: seed`, `seed: true`) e **captura e semeia o seu tópico em todas as células**
(`cell`); o conjunto dos pods cobre todos os `topic`. `radius_m`/`priority` são dimensões de consulta/ordenação, não partições.

| Serviço/pod | Store próprio | Dado |
|---|---|---|
| `hazard` | Postgres + Redis cache | `hazard`, `hazard_vote`, `community_envelope`; TTL 30 min–7 dias |
| `traffic` | Postgres e/ou Redis | `traffic_incident`; TTL 5–60 min |
| `traffic_signal` | **Postgres (catálogo)** + **Redis (estado)** | `signal_catalog` (ponto/URL/timing) e `signal_state` (cor atual, TTL 10 min) |
| `seed` | S3 | tiles/catálogo/assets estáticos |

O semáforo é o exemplo canônico: a URL/ponto/timing ficam no Postgres; **somente o estado atual** fica no
Redis, com TTL curto e sem replicação. Nenhum serviço lê o banco do outro.

### 9.1 Identidade e fluxo

- Cada pod é um nó de serviço, autenticado por token interno; **não** é conta de usuário e não expõe
  `account_id`, e-mail ou nome. Peers veem `peer_ref`/chave e IP direto ou relay.
- Cada pod entra no rendezvous como `seed: true` com `coverage: "all"` e é **apenas mais um nó**: o
  rendezvous o devolve para qualquer `cell` do seu `topic`; o conjunto dos pods cobre todos os `topic`.
  Clientes pedem `snapshot_request`/`snapshot`/`delta` a qualquer peer, sem líder, prioridade ou
  "último recurso".
- A cobertura é global em `cell` para o `topic` do pod; o conjunto cobre todos os `topic`. `radius_m` e
  `priority` são dimensões de consulta/ordenação da ingestão e do serving, não partições de banco.
- **Fluxo:** o cliente pede `snapshot` aos peers da célula/tópico. Quem tem dado fresco responde; o cliente
  valida, aplica, passa a servir e publica seus próprios `report`/`vote`/`state`.
- Cada pod valida Ed25519, deduplica `(author_key, id)`, aplica a regra, grava **no seu store**, agrega
  votos e responde `snapshot`/`delta` com cursor `updated_at_ms`. Não há merge entre bancos de pods.
- Sem peers, o pod responde; sem o seu store, ele para de servir e os clientes continuam no P2P/cache.
- Se o pod cair, os dados dele ficam indisponíveis até o pod voltar; **não há réplica/failover** entre pods;
  o cache P2P cobre a janela.
- O seed estático S3 não contém perigo/trânsito.
- Métricas: `community_snapshot_p2p_total`, `community_snapshot_be_total`; sem meta de ratio ou líder.

### 9.2 Ingestão de fontes externas

Cada pod tem um worker de ingestão para suas fontes (provedor de trânsito, catálogo de semáforos,
tiles, catálogo de POI/postos). O worker roda no próprio serviço, grava no próprio store e publica a
atualização para a rede.

- **Dado pequeno/mutável:** normaliza, valida e grava no Postgres/Redis do pod.
- **Objeto grande/estático:** grava no S3 (credencial de escrita separada da leitura) e registra no
  **índice de objetos** do serviço: `dataset`, `key`, `sha256`, `bytes`, `version`, `bbox/cell`, `source`,
  `license`, `fetched_at`, `expires_at`.
- **Distribuição:** após commit, o pod publica `delta`/`snapshot` no tópico ou atualiza o cache P2P; clientes
  e outros peers recebem pelos data channels.
- **Sem API HTTP de feature:** a ingestão é job interno; o dado só sai por WebRTC (ou S3 estático).
- **Falha de fonte:** mantém a última versão válida, marca `stale`, tenta backoff e alerta; nunca inventa
  dado nem apaga o que já existe.
- **Licença/atribuição:** `source` e `license` viajam com o dado; o cliente exibe a atribuição exigida.

### 9.3 Separação de dados

| Dado | Store | Motivo |
|---|---|---|
| Tiles, catálogo, assets | S3 read-only | grande, imutável, versionado, cacheável por P2P |
| Perigo/voto | Postgres do pod `hazard` + cache P2P | geoespecial, TTL, agregação |
| Trânsito | Postgres/Redis do pod `traffic` + cache P2P | TTL curto, fonte e severidade |
| Catálogo de semáforo | Postgres do pod `traffic_signal` | ponto/URL/timing mudam pouco |
| Estado de semáforo | Redis do pod `traffic_signal` | cor atual, TTL 10 min, escrita frequente |
| Rota compartilhada, telemetria, settings | cliente/P2P | privado ou efêmero; não vai ao BE |

### 9.4 Privacidade e retenção

- Cada pod guarda a coordenada do seu tópico e o `reporter_ref`, nunca a conta do autor.
- Retenção segue o TTL do tipo; `hazard` expirado é removido por job, `traffic_signal` mantém só a janela
  curta, `community_envelope` é podado junto.
- Cada pod vê o IP/relay dos peers do seu tópico e o conteúdo que persiste; isso é necessário para ser nó.
- Sem histórico de localização do motorista; só o ponto do evento comunitário.

## 10. Contrato P2P (normativo)

O conteúdo de feature viaja em data channels WebRTC. O servidor só apresenta peers e encaminha sinais.

### 10.1 Envelope

Todo payload P2P é um envelope JSON canônico (chaves ordenadas, UTF-8, sem float não finito):

```json
{
  "v": 1,
  "topic": "hazard",
  "kind": "report",
  "id": "env_…",
  "ts_ms": 1730000000000,
  "key": "base64(ed25519-public-key)",
  "payload": { "kind": "pothole", "point": { "lat": -23.55, "lon": -46.63 }, "heading_deg": 90 },
  "sig": "base64(ed25519(sign(canonical(v,topic,kind,id,ts_ms,payload))))"
}
```

- `key` é a chave de sessão registrada no nó; o peer confere contra a chave recebida no `welcome`/`peer`.
- `sig` cobre o JSON canônico sem `sig`; assinatura inválida → descarte silencioso e métrica local.
- `id` é único por emissor; deduplicar por `(key, id)` por 10 min.
- `ts_ms` é o relógio do emissor (advisory); o receptor aplica janela de ±5 min e TTL do tipo.
- Tamanho máximo 32 KiB; acima disso, fragmentar no domínio ou descartar.
- Sem conta, e-mail, nome, `node_id` ou IP no envelope; o IP aparece no ICE, não no payload. `key` e `peer_ref` são efêmeros e rotacionam.

### 10.2 Tópicos e tipos

| Tópico | `kind` | Papel |
|---|---|---|
| `hazard` | `report`, `vote`, `expire`, `snapshot_request`, `snapshot`, `delta` | reporte, votos, expiração e sincronização P2P/BE |
| `traffic` | `snapshot_request`, `snapshot`, `delta` | incidente com `source`, severidade e validade |
| `signal` | `snapshot_request`, `state`, `snapshot`, `delta` | estado de semáforo com `source`, confiança e validade |
| `route` | `share` | rota/ETA compartilhada entre nós |
| `seed` | `announce`, `want`, `chunk`, `done` | cache P2P de objetos de seed verificados |

Payloads detalhados e regras de domínio ficam em [`CONTRACT.md`](CONTRACT.md) e
[`DATA_MODEL.md`](DATA_MODEL.md). O BE valida payload dos tópicos comunitários antes de persistir; todo receptor valida assinatura,
forma e regra antes de exibir.

### 10.3 Canal

- Um `RTCDataChannel` por tópico, ordenado e confiável para controle; telemetria de trânsito pode usar
  não confiável se o contrato permitir.
- `HELLO`/`PING`/`PONG` do canal são do domínio, não do servidor.
- Sem retransmissão pelo servidor; sem histórico.

---

## 11. Abuso

### `POST /v1/abuse`

```json
{ "peer_ref": "pr_…", "reason": "spam", "evidence_hash": "sha256:…" }
```

`202`; o servidor resolve `peer_ref` → nó → conta internamente e pode revogar nó/sessão. Não recebe
conteúdo, só o hash da evidência local. Rate limit: 5/h por conta.

### 11.1 Banimento automático

O gateway e o `signal` consultam `ban:ip:<hmac>` antes de autenticar. O banimento dura 24 h, é renovável
se houver novas violações e pode ser revogado no admin (`DELETE /v1/admin/bans/{ip_hash}`). A resposta é
genérica (`ip_banned`), sem dizer qual peer/ref existe. Métricas e auditoria usam o hash.

---

## 12. Saúde

### `GET /health`

Público.

```json
{ "status": "ok", "version": "0.0.1", "seed": "ok", "community": "ok" }
```

`seed` ∈ `ok` | `degraded` | `disabled`. `degraded` quando a leitura do S3 falha depois do boot; a
credencial com escrita não chega a subir (8.3).

`community` ∈ `ok` | `degraded` | `disabled`: estado dos pods comunitários e dos stores. Readiness = porta
aberta + stores de identidade/nó + Postgres; não inclui provedor OIDC.

---

## 13. O que não é API HTTP de feature

| Fora do servidor | Onde vive |
|---|---|
| Veículo, settings, lugares salvos, fila | cliente (local-first) |
| Rota, previsão, custo, postos, busca | provedor local/adapters do cliente |
| Perigos, votos, semáforos e trânsito | pods independentes (Postgres/Redis próprios) + P2P; sem HTTP de feature |
| Telemetria OBD-II | cliente (memória) |
| KV pessoal e feature flags | cliente (local) / build |
| Seed estático (tiles, catálogo, assets) | S3 somente leitura (origem) + cache P2P (distribuição) |
| Dados privados do motorista, histórico de localização, fila de mensagens | ninguém no servidor |

O servidor não tem endpoint HTTP de feature. Os pods comunitários guardam e servem perigo/semáforo/trânsito pelo
data channel; dados privados do motorista e conteúdo efêmero de peer não vão ao banco. O seed S3 é estático
e read-only.

---

## 14. Privacidade e modelo de ameaça

### 14.1 O que cada parte vê

| Parte | Vê |
|---|---|
| Servidor | conta (`issuer/sub`), sessão, `node_id`, `peer_ref` atual, `cell` grosseira, IP de conexão, metadados de sinalização e dados comunitários persistidos |
| Peer | `peer_ref`, chave pública de sessão, **IP** da conexão direta, envelopes assinados |
| Provedor OIDC | o que o provedor já sabe; o servidor só recebe `sub`/`iss` |
| Provedor S3 | objetos, IP do nativo e padrão de leitura; não vê conta |

### 14.2 Garantias

- `peer_ref` rotaciona por época (10 min) e por `cell`; não é reutilizado entre células/épocas.
- A chave pública rotaciona junto do `peer_ref` (época e célula); a chave antiga não é aceita em conexões
  novas. Um canal já aberto mantém a chave que negociou até fechar.
- `node_id` nunca é enviado a peers; `account_id` nunca sai do servidor.
- Só nó autenticado entra no rendezvous/sinalização e recebe `peer_ref`; um visitante não vê lista de peers
  nem IP. O IP de um peer só aparece no ICE da conexão direta, nunca no rendezvous.
- `peer_ref` rotaciona; conhecer o IP não permite derivar o `peer_ref` de outra época. Durante a conexão
  ativa, o peer vê IP e `peer_ref` correntes; a rotação impede a correlação histórica.
- IPv6 e IPv4 têm a mesma visibilidade: em conexão direta o peer vê o endereço escolhido; em TURN vê o relay.
- SDP/ICE com `host`/`srflx`/`relay`; o servidor não filtra candidatos e não opera relay. Em conexão
  direta o peer vê o IP; em TURN da Cloudflare, vê o relay. A Cloudflare vê metadados do fluxo.
- Sem e-mail, nome, foto ou `sub` no wire P2P. O BE guarda o ponto do evento comunitário, nunca a localização contínua do motorista.
- Logs: `request_id`, `account_id` pseudônimo, evento, status; **sem** payload, token, SDP, IP completo ou
  texto de usuário. IP é retido por 24 h apenas para rate limit/abuso e depois agregado.
- `DELETE /v1/auth/account` apaga conta, sessões, nós e chave pública. Relatos comunitários não são ligados à conta e seguem o TTL do tipo.
- A chave S3 nunca chega à PWA: o proxy lê com a credencial do servidor e só aceita `GET`/`HEAD`. O boot
  prova que a credencial não escreve; se escrever, o servidor não sobe (8.3).

### 14.3 Limites conhecidos

- O servidor é confiável para disponibilidade, para o mapeamento conta↔nó e para os dados comunitários
  persistidos; um servidor comprometido pode negar serviço ou ler o DB, mas não decifra DTLS nem o
  conteúdo efêmero de peer.
- Análise de tráfego, timing e Sybil continuam possíveis; o app aplica rate limit, reputação local e
  bloqueio por peer.
- Dentro da mesma célula/época, um peer que participa de vários tópicos pode ser correlacionado entre
  eles (mesma conexão); não há correlação entre células ou épocas.
- No tópico `seed`, peers veem `id`/dataset e o padrão de pedidos; isso pode sugerir a região (tiles), mas
  não identifica conta ou `node_id`; o IP já é visível na conexão direta.
- Em conexão direta, o peer vê IP e volume; em TURN, vê o relay e a Cloudflare vê IP/metadados. Não há
  relay operado pelo BE.
- O S3 vê o IP do nativo e o padrão de leitura; o proxy vê o IP da PWA, o dataset e a chave. Nenhum dos
  dois recebe conta. As regiões de interesse não são enviadas ao servidor.
- Sem moderação central de conteúdo: o receptor valida e pode bloquear; abuso é reportado por hash.

---

## 15. Serviços e portas

| Serviço | Porta | Prefixos | Estado |
|---|---|---|---|
| `gateway` | 8080 | `/health`, `/v1/*` | público |
| `auth` | 8081 | `/v1/auth/*` | interno |
| `directory` | 8082 | `/v1/nodes/*`, `/v1/rendezvous` | interno |
| `signal` | 8083 | `/v1/signal` (WS) | interno |
| `turn` | 8084 | `/v1/turn` | interno; broker Cloudflare TURN |
| `seed` | 8085 | `/v1/seed/*` + índice | interno (proxy público via gateway; publisher interno) |
| `hazard` | 8086 | data channel WebRTC | pod always-on; Postgres/Redis próprios |
| `traffic` | 8087 | data channel WebRTC | pod always-on; store próprio |
| `traffic_signal` | 8088 | data channel WebRTC | pod always-on; Postgres (catálogo) + Redis (estado) |
| `admin` | 8089 | `/v1/admin/*` | interno, sem gateway |

Configuração (ambiente; ausente = desabilitado, nunca fallback silencioso):

| Variável | Papel |
|---|---|
| `OIDC_GOOGLE_CLIENT_ID` / `_SECRET` | cliente Google |
| `OIDC_APPLE_CLIENT_ID` / `_TEAM_ID` / `_KEY_ID` / `_PRIVATE_KEY` | cliente Apple |
| `OIDC_MICROSOFT_CLIENT_ID` / `_SECRET` / `_TENANT` | cliente Microsoft |
| `SESSION_SECRET` | hash/rotação de sessão |
| `PEER_REF_SECRET` | HMAC de `peer_ref` (rotação versionada) |
| `SERVICE_TOKEN` | autentica pods comunitários como serviço, sem conta |
| `CLOUDFLARE_TURN_KEY_ID` / `_API_TOKEN` | credencial do TURN Cloudflare |
| `TURN_TTL_S` / `TURN_CACHE_SKEW_S` | TTL e margem de cache (600/60) |
| `ALLOWED_ORIGINS` | CORS/WS |
| `AUTH_DATABASE_URL` | contas/sessões (Postgres próprio) |
| `DIRECTORY_REDIS_URL` | nós/peer_refs/presença (Redis próprio) |
| `SIGNALING_REDIS_URL` | presença de sinalização (Redis próprio) |
| `HAZARD_DATABASE_URL` / `HAZARD_REDIS_URL` | store do pod hazard |
| `TRAFFIC_DATABASE_URL` / `TRAFFIC_REDIS_URL` | store do pod traffic |
| `TRAFFIC_SIGNAL_DATABASE_URL` / `TRAFFIC_SIGNAL_REDIS_URL` | catálogo (PG) + estado (Redis) |
| `ABUSE_REDIS_URL` | rate limit/banimento (Redis próprio) |
| `IP_HASH_SECRET` | HMAC do IP no banimento |
| `ABUSE_WINDOW_S` / `ABUSE_BAN_THRESHOLD` / `ABUSE_BAN_TTL_S` | janela, violações e 24 h |
| `S3_*` | seed read-only (ver §8.4) |
| `S3_WRITE_*` | publisher/ingestão de objetos (não usado pelo proxy) |
| `SEED_INDEX_DATABASE_URL` | índice de objetos S3 do serviço seed |
| `SOURCE_*` / `INGEST_INTERVAL_S` | credenciais/intervalo das fontes externas |
| `IPV6_FIRST` / `ICE_CANDIDATE_POLICY` | `true` / `ipv6-first`; fallback IPv4 |

---

## 16. Compatibilidade e evolução

- Campos podem ser adicionados em `/v1`; clientes ignoram desconhecido.
- Campo existente não muda de significado nem de unidade dentro de `/v1`.
- Remover/renomear exige `/v2`.
- `code` de erro é o contrato de branching; a mensagem é diagnóstico.
- A API cobre identidade, nós, descoberta, sinalização SDP self-hosted, ICE/TURN Cloudflare e seed S3
  read-only; features não fazem parte do servidor.
- Toda mudança de wire passa por [`CONTRACT.md`](CONTRACT.md) e pelo gate de aprovação.

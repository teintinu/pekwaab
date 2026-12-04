# Modelo de dados

**Anexo de [`SPECs.md`](SPECs.md).** Define entidades, value objects, unidades, storage por runtime e
regras de offline/sincronização. É a referência para `spec/fixtures`: fixture que contradiz este arquivo é
bug em um dos dois, e ambos mudam juntos.

Unidades canônicas e vocabulário: [`GLOSSARY.md`](GLOSSARY.md) §6. Contrato HTTP: [`API.md`](API.md).
Contrato de comportamento: [`CONTRACT.md`](CONTRACT.md).

---

## 1. Princípios

1. **O domínio define a forma.** Tabela, índice e arquivo são detalhe atrás de porta. Nenhum tipo SQL, nome
   de store do IndexedDB ou anotação de persistência aparece em tipo de domínio.
2. **Unidade canônica dentro, unidade de display fora.** Todo runtime armazena e calcula em SI (metros,
   segundos, m/s, kWh, litros, kg, graus). Conversão para milhas, km/L ou °F acontece só na camada de
   display do cliente. Nenhum DTO do servidor devolve dado de feature nem unidade de display.
3. **Ausente é estado, não zero.** Preço, câmbio, altitude ou conector desconhecidos produzem `unknown`
   explícito. Zero é um valor.
4. **Sem mistura de unidade ou moeda.** kWh e litros não somam; BRL e USD não somam.
5. **Aritmética determinística.** Dinheiro e preço unitário são inteiros. O arredondamento acontece em
   **um** lugar por operação e é fixado por fixture.
6. **Local-first onde o dado é do motorista; server-first onde o dado é da comunidade.**
7. **Alpha descartável.** Sem migração, backfill ou shim antes de 1.0.0.

---

## 2. Value objects e unidades

### 2.1 Unidades

| Quantidade | Canônico | Representação | Campo no wire | Display (só cliente) |
|---|---|---|---|---|
| Posição | graus WGS84 | `f64`, 7 casas (~1 cm) | `lat`, `lon` | nome/endereço |
| Bounding box | graus | `minLon, minLat, maxLon, maxLat` (lon primeiro) | `bbox` | — |
| Distância | metro | `f64`, 0,1 m no wire | `distance_m` | km/mi/auto |
| Duração | segundo | `f64`, 0,1 s no wire | `duration_s` | min/h |
| Velocidade | m/s | `f64` | `speed_mps` | km/h, mph |
| Altitude | metro | `f64` (só ganho/perda importam; datum vertical se cancela) | `altitude_m` | — |
| Bearing | grau 0 ≤ x < 360 | `f64`, 0,1° | `bearing_deg` | rótulo de bússola |
| Energia elétrica | kWh | `f64`, 0,001 kWh | `kwh` | kWh, Wh |
| Combustível líquido | litro | `f64`, 0,01 L | `l` | L, gal |
| GNV | kg | `f64`, 0,01 kg | `kg` | kg |
| Consumo | unidade canônica por 100 km | `f64`: kWh/100km, L/100km, kg/100km | `per_100km` | L/100km, L/km, km/L, mi/100mi |
| Potência de carga | kW | `f64`, 0,1 kW | `max_power_kw` | kW |
| Nível / SoC | percentual 0–100 | `f64`, 0,1 % | `level_percent` | percentual ou volume |
| Tempo | ms desde epoch UTC | `i64` | `*_ms` | formatado por locale |
| Dinheiro | unidade menor (centavo) | `i64` | `amount_minor` | moeda local |
| Preço unitário | micros da unidade maior por unidade (1e-6) | `i64` | `unit_price_micros` | moeda por kWh/L/kg |
| Câmbio | unidades destino por 1 unidade origem × 1e6 | `i64` | `rate_micros` | razão |
| Confiança | pontos-base 0–10000 | `i64` | `confidence_bp` | — |
| País/região | ISO 3166-1 alpha-2 + ISO 3166-2 opcional | `string` | `country`, `region_code` | — |
| Moeda | ISO 4217 maiúsculo 3 | `string` | `currency` | símbolo + formato local |
| Id | string UUID | `string` | `id` | — |

**Por que micros inteiros no preço unitário.** BRL 0,679/kWh não é representável exatamente em float e
precisa produzir o mesmo custo em TypeScript, Kotlin, Swift e Rust. `679_000` micros é exato. Dinheiro é
inteiro em unidade menor pelo mesmo motivo.

### 2.2 Política de arredondamento

| Operação | Regra | Onde |
|---|---|---|
| Quantidade de energia para o wire | half away from zero; 3 casas para kWh, 2 para L e kg | domínio do cliente, depois DTO |
| Custo = quantidade × preço | `round_half_away(quantity × price_micros / (1e6 × minor_per_major))`, multiplicação inteira antes da divisão | domínio `ComputeEnergyCost` |
| Conversão de moeda | `round_half_away(amount_minor × rate_micros / 1e6)` | domínio `ConvertToReferenceCurrency` |
| Formatação de display | regra do locale; **nunca** volta para cálculo | `ui-web/src/format`, `DisplayValue` |
| Distância/duração no wire | 1 casa | camada DTO |

Só o domínio arredonda. Adapter passa; componente formata e nunca re-arredonda para storage.

### 2.3 Dinheiro e preços no wire

- `unit_price_micros` é autoritativo; o decimal `unit_price` é **display-only**.
- `cost_cents`/`total_cost_cents` existentes são unidade menor inteira e canônicos; o nome interno novo é
  `cost_minor`. `cents` é nome específico de BRL e não pode ganhar outro significado.
- Toda quantia vem com `currency`.
- Campos de dinheiro e preço **nunca** são float no wire; nenhum cliente deriva custo de string formatada.

### 2.4 Identidade e tempo

- IDs de feature (envelope, perigo, rota, parada) são gerados pelo cliente pela porta `IdGenerator` e
  assinados; **não** existe id autoritativo de servidor para conteúdo.
- `account_id`, `node_id` e `peer_ref` são opacos e não derivam de PII; `peer_ref` é efêmero.
- `ts_ms` do envelope é relógio do emissor (advisory); o receptor aplica janela e TTL. `created_at_ms`,
  `expires_at_ms` e `updated_at_ms` de sessão/nó vêm do `Clock` do servidor.
- Ordenação usa timestamp explícito, nunca ordem de inserção. Empate desempata por id.

### 2.5 Conta, sessão, nó e peer

| Entidade | Campos | Regra |
|---|---|---|
| `Account` | `account_id`, `issuer`, `subject`, `created_at_ms`, `last_seen_at_ms` | `issuer`/`subject` nunca saem do servidor; sem e-mail, nome ou foto |
| `Session` | `session_hash`, `account_id`, `created_at_ms`, `expires_at_ms`, `revoked_at_ms?` | token opaco; rotação e revogação |
| `Node` | `node_id`, `kind` (`user`/`seed`), `account_id?`, `peer_ref`, `public_key`, `cell?`, `coverage` (`cell`/`all`), `capabilities`, `prefer_ipv6`, `epoch`, `expires_at_ms` | `seed` cobre todas as `cell` do seu `topic`; sem conta, token de serviço; TTL 120 s |
| `PeerRef` | `value`, `node_id`, `epoch`, `cell`, `expires_at_ms` | `HMAC(secret, node_id, epoch, cell)`; `seed` usa `cell="*"`; rotaciona; só o valor vai a peers |
| `PeerRefAttempt` | `ip_hash`, `violations`, `window_start_ms`, `next_allowed_at_ms` | Redis TTL 10 min; backoff exponencial |
| `IpBan` | `ip_hash`, `reason`, `created_at_ms`, `expires_at_ms`, `revoked_at_ms?` | Redis/Postgres; TTL 24 h |
| `TurnCredential` | `node_id`, `ttl_s`, `expires_at_ms`, `ice_servers` | Cloudflare STUN/TURN; credencial não é armazenada |
| `IceCandidate` | `family` (`ipv6`/`ipv4`), `type` (`host`/`srflx`/`relay`), `priority` | SDP self-hosted; IPv6-first |

### 2.6 Envelope P2P

| Campo | Tipo | Regra |
|---|---|---|
| `v` | u8 | versão do envelope (1) |
| `topic` | enum | `hazard`, `traffic`, `signal`, `route`, `seed` |
| `kind` | string | tipo do tópico (`report`, `vote`, `expire`, `snapshot`, `delta`, `state`, `share`, `announce`, `want`, `chunk`, `done`) |
| `id` | string | único por emissor; dedupe por `(key, id)` |
| `ts_ms` | i64 | relógio do emissor; janela ±5 min |
| `key` | base64 | chave pública Ed25519 da sessão do nó |
| `payload` | object | forma definida pelo domínio do tópico |
| `sig` | base64 | Ed25519 sobre o JSON canônico sem `sig` |

- Assinatura inválida, `key` desconhecida ou `ts_ms` fora da janela → descarte silencioso + métrica local.
- Sem conta, e-mail, nome, `account_id`, `node_id` ou IP no envelope.
- `key` rotaciona com `peer_ref` (época de 10 min e troca de célula); a chave antiga não vale para envelopes novos.
- Tamanho ≤ 32 KiB; acima disso, fragmentar no domínio ou descartar.

---

## 3. Vehicle

| Campo | Tipo | Unidade / valores | Invariante |
|---|---|---|---|
| `id` | UUID | — | estável entre edições |
| `name` | string | 1–40 chars, texto do usuário | não é chave de i18n |
| `carriers` | `EnergyCarrier[]` | ver abaixo | 1–4, `source` único |
| `connectors` | `ConnectorKind[]` | type2, ccs2, chademo, tesla, j1772, gb_t, schuko | só para carrier elétrico |
| `mass_kg` | f64 | kg | 100 < x ≤ 40.000 |
| `drag_area_m2` | f64 | m² | 0,2 < x ≤ 3,0 |
| `icon` | enum | car, truck, bus, motorcycle | glifo no mapa |
| `colour` | token | token de design | sem hex cru |
| `toll_category` | enum | car, motorcycle, truck_2_axle, truck_3_axle, … | capturado no cadastro |
| `created_at_ms`, `updated_at_ms` | i64 | UTC | `updated_at_ms` cresce |

`kind` (`electric` | `combustion` | `hybrid`) é **derivado**, nunca armazenado: um carrier elétrico →
electric; nenhum elétrico → combustion; ambos → hybrid (flex é híbrido de gasolina e etanol). Derivar remove
a segunda fonte de verdade.

### 3.1 EnergyCarrier

| Campo | Tipo | Unidade | Invariante |
|---|---|---|---|
| `source` | enum | electric, gasoline, ethanol, diesel, cng | único por veículo |
| `capacity` | f64 | kWh útil, L ou kg conforme a fonte | > 0 e ≤ 500 kWh, ≤ 500 L, ≤ 200 kg |
| `level` | f64 | mesma unidade da capacidade | 0 ≤ level ≤ capacity |
| `consumption_per_100km` | f64 | kWh/100km, L/100km, kg/100km | 0 < x < 100 |
| `tank_group` | string opcional | — | carriers que dividem tanque físico compartillham o grupo (flex: gasolina + etanol) |

Regras:

- Energia por fonte é calculada por carrier e **nunca** somada entre carriers.
- Em `tank_group`, a capacidade é do tanque e o nível vale para o grupo; as quantidades por fonte se
  dividem por uso, não por capacidade.
- Telemetria define `level = percent × capacity / 100`, arredondado na resolução de §2.2.
- `ValidateVehicleProfile` roda no cliente antes de persistir. Inválido retorna `Validation`, nunca valor
  limitado. O servidor não grava perfil de veículo.

---

## 4. Postos, preços e moeda

### 4.1 Station

| Campo | Tipo | Notas |
|---|---|---|
| `id` | string | estável por import; prefixo por fonte (`osm:node/123`) |
| `kind` | enum | charging, fuel, mixed |
| `name` | string | texto do provedor; exibir como dado, não como cópia de UI |
| `operator` | string opcional | — |
| `point` | GeoPoint | obrigatório |
| `address` | string opcional | — |
| `connectors` | `Connector[]` | carga e misto |
| `fuels` | `EnergySource[]` | combustível e misto |
| `prices` | `StationPrice[]` | pode ser vazio |
| `source` | enum | osm, ocm, community, manual |
| `attribution` | string | texto de licença a exibir quando exigido |
| `updated_at_ms` | i64 | hora do import |

`Connector`: `kind` (enum), `max_power_kw` (f64), `count` (u16 ≥ 1).

`StationPrice`: `source`, `unit` (`kwh` | `l` | `kg`), `unit_price_micros` (i64 ≥ 0), `currency`
(ISO 4217), `observed_at_ms` (i64). **Preço sem moeda conhecida não é preço.**

### 4.2 Resolução de preço (regra do cliente)

`ResolveEnergyPrice` para previsão, por fonte:

```text
1. candidato = preços de posto para a fonte, ao longo da rota
     - dentro do corredor (padrão 3 km, configurável em Settings)
     - conector compatível quando o carrier é elétrico
     - moeda conhecida e unidade compatível com a fonte
   escolhe o mais próximo da rota; empate por observed_at_ms mais recente; depois menor id
   -> price_source = "station"

2. senão, média regional para (region_code, source, currency)
   -> price_source = "region"

3. senão -> price_source = "unknown", cost = null, fonte listada em forecast.unknown
```

- Região vem de `RegionResolver` (país + estado) dos pontos da rota. Rota que cruza regiões usa a região da
  maioria da distância; rota transfronteiriça reporta cada moeda separadamente, sem total, a menos que
  exista conversão para uma única moeda de referência.
- Preço em moeda sem taxa é **indisponível**, não convertido a 1,0.
- O resultado nunca fabrica valor: `unknown` é desfecho de primeira classe e é o que a UI mostra.

### 4.3 Money, UnitPrice, ExchangeRate, CostView

| Value object | Campos | Regras |
|---|---|---|
| `Money` | `amount_minor: i64`, `currency` | moeda obrigatória; sem aritmética entre moedas |
| `UnitPrice` | `price_micros: i64`, `unit`, `currency`, `source`, `observed_at_ms` | `unit` casa com a fonte |
| `ExchangeRate` | `from`, `to`, `rate_micros: i64`, `source` (manual/auto), `observed_at_ms` | manual na v0.0.1; refresh automático é TODO |
| `CostView` | `known: Money` ou `unknown: reason` | custo desconhecido **nunca** é `0` |

- O motorista escolhe moeda de referência e digita taxa manual (1 BRL = X referência).
- Todo custo aproximado aparece na moeda de referência; a moeda local fica no payload para exibir
  "R$ 24,756 ≈ US$ 4,97".
- Taxa ausente ou velha além da janela → custo convertido desconhecido. **Zero convertido é defeito.**
- Moedas alpha: BRL + USD, EUR, GBP, ARS, CLP, PYG, UYU, BOB, PEN, COP. Adicionar código é dado.

### 4.4 Catálogo de POI (provider local, D8)

| Entidade | Campos | Notas |
|---|---|---|
| `Poi` | `id`, `layer`, `kind`, `point`, `name?`, `source`, `updated_at_ms`, `tags?` | um elemento de mapa; `name` é dado do provedor |
| `PoiLayer` | `id`, `display_category`, `default_visible`, `min_zoom`, `source` | registry que os toggles usam |
| `PoiQuery` | `bbox`, `zoom`, `layer_ids`, `limit` | limitada; provider rejeita query sem bbox |

Regras:

- Fonte real é um extract/provider local no cliente, atrás de `PoiProvider`; não há consulta a PostGIS para POI.
- Só camadas habilitadas retornam. Camada sem dado na bbox devolve resultado vazio com flag de cobertura,
  nunca ponto fabricado.
- Resposta cacheada carrega `fetched_at_ms` e `coverage_bbox`; stale é rotulado.
- Fake devolve o conjunto fixo por camada para o mesmo contract test.

---

## 5. Rotas, paradas e sessão de rota

### 5.1 Route

| Campo | Tipo | Notas |
|---|---|---|
| `id` | string | id do provedor ou gerado |
| `geometry` | `GeoPoint[]` | ordenada; altitude opcional por ponto |
| `distance_m` | f64 | ≥ 0 |
| `duration_s` | f64 | ≥ 0 |
| `bounds` | BoundingBox | calculada da geometria |
| `steps` | `Step[]` | pode ser vazio |
| `provider` | enum | osrm, demo, cached |
| `is_demo` | bool | true no provedor linha reta; cliente não pode apresentar como estrada |
| `computed_at_ms` | i64 | relógio do cliente/provider |

`Step`: `maneuver` (depart, turn, roundabout, merge, fork, ramp, arrive, …), `modifier`
(left/right/slight/sharp/uturn/straight), `road_name?` (dado do provedor), `instruction_key` (chave i18n,
**não** frase em inglês), `distance_m`, `duration_s`. Cliente localiza a partir de `maneuver` + `modifier` +
`road_name`; texto em inglês do provedor não faz parte do contrato.

### 5.2 Stop e RouteSession

`Stop`: `id`, `point`, `label` (nome do lugar ou texto do usuário), `kind`
(`origin` | `destination` | `waypoint` | `charge` | `fuel` | `food` | `rest` | `planned`), `place_id?`,
`arrival_eta_s?`, `dwell_s?` (padrão 0).

`RouteSession` (propriedade do cliente):

| Campo | Tipo | Regra |
|---|---|---|
| `main_route` | Route | origem → destino original |
| `active_route` | Route | o que a orientação segue (principal ou perna de desvio) |
| `stops` | `Stop[]` | ordenada; primeira é origem, última é destino |
| `alternatives` | `Route[]` | candidatas da perna ativa |
| `next_stop_index` | u8 | 0-based em `stops` |
| `corridor_m` | f64 | limiar de off-route, padrão 60 m |
| `last_recalculated_at_ms` | i64 | — |

Regras (ADR 0006; compartilhadas onde o cliente avalia):

- Recalcular **só para a próxima parada** quando o motorista sai da linha ativa.
- ETA da próxima parada entre 10 e 30 min → recalcular a perna a cada 3 min e oferecer alternativa
  materialmente mais rápida.
- Existe rota principal → recálculo em background a cada 3 h.
- "Recalcular" manual ignora timers e mira a próxima parada.
- Timers só rodam com rastreio ativo; todo timer vem de `ClockPort`.
- `AddStop` insere depois da parada atual e mantém a rota principal; `RemoveStop`/`MoveStop` replanejam a
  perna afetada; `SelectAlternative` troca apenas `active_route`.

---

## 6. Perigos, semáforos, trânsito e fila offline

### 6.1 Hazard

| Campo | Tipo | Notas |
|---|---|---|
| `id` | string | gerado pelo autor (`env_…`), único por emissor |
| `author_key` | base64 | chave Ed25519 do autor; preservada no DB |
| `kind` | enum | police, accident, hazard, pothole, road_closure, construction, stopped_vehicle, flooding, debris, animal, speed_camera |
| `point` | GeoPoint | — |
| `ts_ms` | i64 | relógio do emissor, advisory; o receptor valida ±5 min |
| `expires_at_ms` | i64 | `ts_ms + ttl(kind)` calculado pelo BE e aceito pelo cliente |
| `confidence_bp` | i64 0–10000 | base do tipo + votos recebidos |
| `confirmations` | u32 | agregado no nó do BE; cache local otimista |
| `denials` | u32 | agregado no nó do BE; cache local otimista |
| `source` | enum | community, import, simulator |
| `reporter_ref` | string | fingerprint da chave de sessão (`peer_ref`), nunca a conta |
| `status` | enum | active, expired, removed |
| `updated_at_ms` | i64 | relógio do BE; cursor de `delta` |

**TTL por tipo (alpha; a constante do domínio é autoritativa e mudá-la exige fixture):**

| Tipo | TTL | Razão |
|---|---|---|
| `police` | 45 min | operação sai do lugar |
| `stopped_vehicle` | 30 min | transitório |
| `speed_camera` | 6 h | radar fixo persiste; móvel é re-reportável |
| `accident` | 2 h | autoridades limpam |
| `hazard` | 3 h | genérico |
| `flooding` | 6 h | depende do clima |
| `animal` | 6 h | transitório |
| `debris` | 12 h | janela de limpeza |
| `road_closure` | 12 h | pode durar mais; re-reportável |
| `construction` | 7 dias | longo |
| `pothole` | 24 h | persiste até reparo |

**Persistência.** Cada pod comunitário grava o envelope assinado e a projeção no próprio store (Postgres/PostGIS ou Redis)
(`geography(Point,4326)`, `cell`, `expires_at`); clientes mantêm cache local. Se não houver peers na região,
o BE é quem responde.

**Dedupe (`Hazard::is_duplicate`).** Mesmo `kind`, distância ≤ 50 m, ambos ativos e o reporte existente
criado nos últimos 10 min → o novo reporte vira confirmação do existente em vez de nova linha. O predicado
roda no BE e no receptor; o cache local só restringe candidatos por bbox e tipo.

**Votos.** Cada `(hazard_id, voter_ref)` conta uma vez; o BE agrega, o cliente aplica otimista e reconcilia
no `snapshot`/`delta`. Confirmar +1 `confirmations`; negar +1 `denials`. Confiança =
`clamp(base_bp(kind) + 500×confirmations − 700×denials, 500, 10000)`. Perigo com `denials` excedendo
`confirmations` em 3 e confiança abaixo de 2000 vira `removed` e não é retornado. Constantes exatas em
`policies/hazard` e fixadas por `FX-HAZ-003`.

### 6.2 OfflineReport e fila

| Campo | Tipo | Notas |
|---|---|---|
| `client_report_id` | UUID | identidade local; só sai do device para reconciliação |
| `idempotency_key` | UUID | gerada na captura, reutilizada em todo retry |
| `kind` | HazardKind | — |
| `point` | GeoPoint | posição capturada |
| `captured_at_ms` | i64 | relógio do device, advisory |
| `note` | string opcional | texto do usuário, ≤ 140 chars, **não** sobe na v0.0.1 |
| `attempts` | u8 | 0 até a primeira falha |
| `last_attempt_at_ms` | i64 opcional | — |
| `state` | enum | pending, uploading, failed, discarded |
| `published_envelope_id` | string opcional | definido no sucesso da publicação |
| `published_at_ms` | i64 opcional | quando o envelope saiu |
| `last_error_code` | string opcional | código local/P2P, só diagnóstico |

`SyncOfflineReports` (`MAX_UPLOAD_ATTEMPTS = 5`):

1. Pega só `pending` e `failed` retryable.
2. Ordena por `captured_at_ms` asc; empate por `client_report_id` para todos os runtimes concordarem.
3. Publica uma por vez no tópico P2P e para os pods comunitários, com o mesmo `id`/assinatura.
4. Sucesso (ao menos um peer ou o BE aceitou) → sai da fila e registra `published_envelope_id`/`published_at_ms`.
5. Falha → `attempts += 1`, `last_attempt_at_ms = now`, `pending` enquanto `attempts < 5`, depois `failed`
   sem retry automático.
6. Retry manual reseta `attempts = 0` e `pending`; descarte manual marca `discarded` e remove o payload.
7. Replay do mesmo envelope (`key,id`) nunca cria segundo perigo nem adiciona confirmação.

### 6.3 TrafficIncident

`id`, `kind` (jam, accident, construction, road_closure, hazard, weather), `point`, `severity` 1–3,
`delay_s`, `reported_at_ms`, `expires_at_ms`, `source`, `cell`. Chega por `traffic.snapshot` P2P ou provider
local; o pod `traffic` persiste e serve o snapshot. Incidente expirado nunca é retornado. `source` viaja no
payload para cada cliente honrar a licença do provedor.

### 6.4 TrafficSignal (catálogo + estado)

O pod `traffic_signal` separa o que muda pouco do que muda sempre:

**`signal_catalog` (Postgres do pod):**

| Campo | Tipo | Notas |
|---|---|---|
| `id` | string | id estável do cruzamento/semáforo |
| `point` | GeoPoint | posição do semáforo |
| `cell` | string | geohash para índice |
| `timing_s` | object opcional | `{red, yellow, green}` quando conhecido |
| `source` | enum | community, provider, import |
| `updated_at_ms` | i64 | última mudança de catálogo |

**`signal_state` (Redis do pod):**

| Campo | Tipo | Notas |
|---|---|---|
| `signal_id` | string | referência ao catálogo |
| `state` | enum | red, yellow, green, unknown |
| `confidence_bp` | i64 0–10000 | — |
| `observed_at_ms` | i64 | relógio do emissor, advisory |
| `expires_at_ms` | i64 | TTL 10 min |

O estado atual **só** existe no Redis; o Postgres guarda apenas o catálogo/URL/timing. Estado desconhecido
nunca é apresentado como verde/vermelho. Não há leitura do Postgres de catálogo por outro pod.

---

## 7. Outras entidades

| Entidade | Campos | Notas |
|---|---|---|
| `Account` / `Session` / `Node` / `PeerRef` | ver §2.5 | privado do servidor; nunca vai a peers |
| `SeedDataset` / `SeedObject` | nome do dataset, bucket, versão, manifesto, `sha256`, chunks, assinatura | S3 read-only; estático (tiles/catálogo/assets) |
| `Source` | `id`, `kind`, `url`, `license`, `interval_s`, `last_success_at_ms` | pod que ingere |
| `IngestRun` | `id`, `source_id`, `started_at_ms`, `finished_at_ms`, `status`, `rows`, `error?` | pod que ingere |
| `ObjectIndex` | `dataset`, `key`, `sha256`, `bytes`, `version`, `bbox/cell`, `source`, `license`, `fetched_at`, `expires_at` | Postgres do serviço `seed` |
| `SignalCatalog` | `id`, `point`, `cell`, `timing_s?`, `source`, `updated_at_ms` | Postgres do pod `traffic_signal` |
| `SignalState` | `signal_id`, `state`, `confidence_bp`, `observed_at_ms`, `expires_at_ms` | Redis do pod `traffic_signal`; TTL 10 min |
| `SeedCacheEntry` | `id`, `bytes`, `source` (`p2p`/`s3`), `verified_at_ms`, `last_used_ms` | cliente (local); LRU |
| `InterestRegion` | `cell`, `topic`, raio/prioridade opcional | cliente (local); sem API de regiões |
| `Place` | `id`, `name`, `kind` (fuel, charging, food, parking, lodging, shop, attraction, other), `point`, `address?`, `source` | resultado de busca; nunca fabricado quando o provedor falha |
| `SavedPlace` | `id`, `label` (Casa/Trabalho/custom, texto do usuário), `kind` (home, work, custom), `point`, `created_at_ms`, `deleted_at_ms?` | soft delete para sync posterior |
| `Settings` | `language`, `unit_system` (auto, metric, imperial), `consumption_unit`, `reference_currency`, `exchange_rate`, `offline_corridor_km` (1–50, padrão 3), `poi_visibility`, `map_theme` (auto/day/night), `telemetry_enabled`, `simulator_enabled` (alpha) | um registro por device; local-first |
| `TripForecast` | `distance_m`, `duration_s`, `energy[]`, `total_cost?`, `reference_cost?`, `unknown[]`, `computed_at_ms` | montado no cliente |
| `EnergyEstimate` | `source`, `quantity`, `unit`, `unit_price_micros?`, `price_source`, `cost_minor?`, `currency?`, `consumption_per_100km` | uma linha por carrier; custo nulo quando desconhecido |
| `CoverageRegion` | `id`, `bbox`, `corridor_km`, `downloaded_bytes`, `total_bytes`, `status` (planned, downloading, ready, stale), `version`, `fetched_at_ms` | bbox da rota + 3 km |
| `CacheEntry` | `key`, `kind`, `payload`, `fetched_at_ms`, `ttl_ms`, `source` | toda leitura cacheada expõe idade |
| `TelemetrySample` | `speed_mps`, `level_percent`, `rpm`, `voltage`, `at_ms`, `source` (obd2, simulator) | só o último em memória; não sai do device |
| `FeatureFlag` | `key`, `enabled` | build-time/local; sem servidor |
| `KvEntry` | `namespace`, `key`, `value`, `bytes`, `updated_at_ms` | local; quota do adapter |

---

## 8. Storage, propriedade e sincronização

### 8.1 Storage por runtime (atrás de portas)

| Dado | PWA | Android | iOS | Servidor |
|---|---|---|---|---|
| Conta/sessão | cookie + token local | Keystore | Keychain | Postgres (hash) |
| Nó/`peer_ref` | memória | memória | memória | Postgres/Redis com TTL |
| Settings | IndexedDB `settings` | DataStore | `UserDefaults` + JSON | — |
| Vehicle | IndexedDB `vehicles` | Room `vehicle` | arquivo JSON | — |
| Fila P2P | IndexedDB `offlineQueue` | Room `offline_report` | `offline-queue.json` | — |
| Cache de perigos | IndexedDB `hazards` | Room `hazard` | JSON por bbox | — |
| Perigo | cache | cache | cache | Postgres do pod `hazard` + nó WebRTC |
| Trânsito | cache | cache | cache | store do pod `traffic` + nó WebRTC |
| Semáforo (catálogo/estado) | cache | cache | cache | PG catálogo + Redis estado no pod `traffic_signal` |
| Postos / preços | IndexedDB `stations` | Room | JSON | — (provider local) |
| Cache de POI | IndexedDB `pois` | Room `poi` | JSON por camada/bbox | — |
| Tiles / packs | Cache Storage + OPFS | diretório do app | diretório de caches | S3 read-only (nativo direto; PWA proxy) + índice |
| Seed estático (catálogo/assets) | Cache Storage + OPFS | arquivos | arquivos | S3 read-only + índice de objetos + cache P2P |
| Lugares salvos | IndexedDB `places` | Room `saved_place` | JSON | — |
| Sessão de rota | IndexedDB `session` (última) | Room `route_session` | JSON | — |
| Flags/config | IndexedDB `flags` | DataStore | JSON | — |
| Telemetria | só memória | só memória | só memória | — |

A tecnologia exata é decisão de adapter e pode mudar sem tocar regra. **Não** podem mudar os nomes de store
(`settings`, `vehicles`, `offlineQueue`, `hazards`, `stations`, `places`, `session`, `flags`), porque
contract tests e o painel offline os referenciam.

### 8.2 Propriedade

| Dado | Autoridade | Regra de conflito |
|---|---|---|
| Conta, sessão, nó, `peer_ref` | servidor | privado; TTL e rotação; nunca exposto a outro nó |
| Perigo | Postgres do pod `hazard` + autor assinado | pod valida/deduplica/agrega; receptor confere `sig`/TTL |
| Trânsito | store do pod `traffic` + autor assinado | pod persiste e serve; receptor confere `sig`/TTL |
| Semáforo | catálogo PG + estado Redis do pod `traffic_signal` | estado TTL 10 min; sem leitura cruzada |
| Rota compartilhada | autor do envelope | receptor verifica `sig`, `key`, `ts_ms` e TTL; efêmera |
| Veículo, settings, lugares salvos | cliente (local-first) | última escrita por `updated_at_ms`; empate por id local |
| Fila P2P | cliente | ordem por `captured_at_ms`, `client_report_id` |
| Sessão de rota | cliente | recomputada do provider no próximo plano online |
| KV / flags | cliente | local; quota do adapter |
| Chave pública do nó | cliente gera; servidor registra | rotação com o nó; chave antiga expira |
| Seed S3 estático | publisher/ingestão publica | versão imutável + índice (`ObjectIndex`) + manifesto/assinatura; cliente só lê |
| Cache P2P de seed | cliente | objeto verificado por `sha256`; LRU; servir opt-in fora de Wi-Fi |
| Índice de objetos | serviço `seed` | fonte da verdade de versão/localização/licença; sem conteúdo no DB |
| Região de interesse | cliente | local; sem sync de servidor; P2P opcional |
| Dedupe `(key,id)` | pod e cliente | janela de 10 min; o pod mantém a linha, o cliente cacheia |
| Snapshot comunitário | pod (versão) + clientes (cache) | `cursor`/`updated_at_ms`; qualquer peer com dado fresco responde, inclusive pods |

### 8.3 Regras de offline

1. Todo reporte ganha `id` de envelope e assinatura na captura; replay é sempre seguro.
2. Pendentes publicam do mais antigo; falha incrementa; após 5 para o retry automático e a UI oferece
   retry/descartar.
3. Antes de uma rota, o cliente cacheia a cobertura (bbox + corredor 3 km, configurável 1–50) mais o último
   snapshot P2P, e mostra o timestamp.
4. Tela offline diz que está mostrando cache. Stale nunca é apresentado como vivo.
5. Janelas de frescor: perigos 60 s, trânsito 120 s, tiles até evicção. Fora da janela, o dado é
   sinalizado como stale ou retido — nunca confiado em silêncio.
6. Nenhuma escrita some: o que não alcança um peer nem um pod comunitário é enfileirado ou marcado pendente,
   e a UI mostra. O BE não tem fila de conteúdo privado; ele persiste o dado comunitário validado.

### 8.4 Remoção

- Dado do usuário (veículo, salvo, settings) usa soft delete (`deleted_at_ms`) local; purga compacta após
  30 dias.
- Envelope/perigo recebido é hard delete ao expirar, ao sair da cobertura ou quando o motorista limpa.
- Item de fila é hard delete em sucesso ou descarte.
- Metadados do servidor (conta, sessão, nó) seguem TTL/`DELETE /auth/account`.

---

## 9. Sem migração antes de 1.0.0

Os bancos alpha são descartáveis. A regra é imposta tornando a migração impossível:

- Schema criado com `CREATE TABLE IF NOT EXISTS` e `CREATE TABLE` no import PostGIS.
- Sem migration runner, sem `schema_migrations`, sem backfill, sem branch de compatibilidade.
- Cada store grava um **schema fingerprint** (hash constante da definição). No startup, divergência
  significa: parar, dropar e recriar o store alpha. Na PWA, o mesmo divergir limpa os stores do IndexedDB
  afetados. Comportamento **alpha-only**, logado alto.
- Dado que precisa sobreviver a mudança de schema é exportado à mão antes, não migrado por código.
- Em 1.0.0, migração é requisito: conjunto versionado, revisado e forward-only por store,
  com o fingerprint trocado por versão real. Só começa depois de o owner validar 1.0.0.
- PR que adiciona migração/backfill/shim antes de 1.0.0 é rejeitado.

---

## 10. Retenção e privacidade

| Dado | Retenção | Nota |
|---|---|---|
| Conta | até `DELETE /auth/account`; metadados de abuso por 30 dias | `(issuer, subject)`; sem e-mail/nome |
| Sessão | TTL 7 dias; refresh rotativo | token opaco, hash no servidor |
| Nó / `peer_ref` | nó 120 s sem heartbeat; `peer_ref` por época (10 min) | privado; nunca exposto a peers |
| IP | 24 h para rate limit/abuso; depois agregado | nunca em log de aplicação completo |
| Abuso | 30 dias | só `peer_ref`, motivo e hash |
| Perigo / voto | TTL do tipo (30 min–7 dias) | Postgres do pod `hazard` + cache local; sem conta |
| Semáforo | 10 min (estado) / catálogo persistente | Redis de estado + Postgres de catálogo no pod `traffic_signal` |
| Trânsito | 5–60 min por tipo | store do pod `traffic` |
| Rota compartilhada | TTL do envelope | P2P; não vai ao BE |
| Snapshot comunitário local | TTL do tópico | cache LRU; serve peers; não é autoridade |
| `ObjectIndex` | enquanto o objeto existir | metadado S3; sem bytes |
| `IngestRun` | 30 dias | auditoria da fonte; sem payload |
| Telemetria | só a última em memória; não sai do device | sem histórico |
| Logs | 30 dias no alpha | sem payload, SDP, token, e-mail ou IP completo |
| Tiles / packs | até evicção ou remoção pelo motorista | tamanho exibido antes do download |
| Seed S3 (cache) | até evicção; versão antiga pode ser removida | manifesto e `sha256` antes do uso |
| Regiões de interesse | até o motorista remover | local; não vão ao servidor |
| Cache P2P de seed | até evicção LRU | somente objeto verificado; sem conta |
| Snapshot comunitário local | TTL do tópico; LRU | `cursor`/`sha256`; cliente pode servir a peers |
| Tentativas `peer_ref` inválido | janela de 10 min | contador por `ip_hash`; sem IP cru |
| Estado de semáforo | 10 min no Redis | catálogo no Postgres do pod; sem réplica |
| Banimento de IP | 24 h | `HMAC(IP_HASH_SECRET, ip)`; revogável no admin |
| Credencial TURN | TTL 600 s | Cloudflare; servidor guarda só o cache até o TTL |
| Salvos / settings | até o motorista remover | soft delete local |

`account_id` é opaco; `issuer`/`subject` nunca saem do servidor. `peer_ref` é HMAC de `node_id|epoch|cell`;
o `node_id` nunca vai a peers. O IP de peer só é visível a nó autenticado, no ICE; o banimento guarda só
`HMAC(IP_HASH_SECRET, ip)` por 24 h.

---

## 11. Fixtures que fixam este documento

| Fixture | Fixa |
|---|---|
| `shared/estimate-energy/*` | física por carrier, ganho/perda de altitude, unidade de saída |
| `shared/validate-vehicle-profile/*` | todos os invariantes de §3, incluindo tanque flex |
| `shared/resolve-energy-price/*` | precedência de §4.2, moeda, `unknown` |
| `shared/plan-trip-forecast/*` | uma linha por carrier, conjunto `unknown`, nunca zero |
| `shared/convert-to-reference-currency/*` | taxa, arredondamento, conversão desconhecida |
| `client/convert-distance-display/*` | conversão e arredondamento de display |
| `shared/evaluate-hazard-alerts/*` | cone, look-ahead, máx. 5, ordenação |
| `shared/sync-offline-reports/*` | §6.2: ordem, tentativas, teto, replay idempotente (P2P) |
| `shared/p2p-envelope/*` | §2.6: canonicalização, assinatura, janela, dedupe |
| `community/report-hazard/*` | tabela TTL, raio/janela de dedupe, confiança |
| `server/peer-ref-rotation/*` | `peer_ref` por época/célula e TTL de nó |
| `shared/reorder-stops/*` | invariantes de ordem de parada |
| `shared/plan-offline-coverage/*` | bbox + corredor de 3 km |

---

## 12. Checklist de revisão de dados

- [ ] A mudança está em tipo de domínio e todo runtime que implementa a regra recebeu a fixture.
- [ ] Unidades canônicas; nada armazena unidade de display ou string formatada.
- [ ] Dinheiro e preço são inteiros; nenhum float de dinheiro.
- [ ] `unknown` modelado explicitamente; sem substituto zero, sem valor limitado.
- [ ] Moedas e fontes de energia misturadas são recusadas, não somadas.
- [ ] Determinismo: ordem, desempate e arredondamento especificados e fixados por fixture.
- [ ] Mudança de storage atrás de porta; nenhuma regra em SQL ou nome de store.
- [ ] Sem migração/backfill/shim; dado alpha é recriado.
- [ ] Leitura cacheada expõe `fetched_at_ms`; stale nunca vira vivo.
- [ ] Privacidade: sem conta/PII no envelope, `peer_ref` rotativo, sem coordenada crua em log.

# Contrato de comportamento

**Anexo de [`SPECs.md`](SPECs.md).** Define o contrato compartilhado em `spec/`: escopos, registry
completo de regras, formato de fixture, tolerâncias, runners, cenários, CI e paridade.

Este arquivo é normativo. Uma regra só existe quando está registrada aqui **e** tem fixture. Um runtime
que implementa uma regra do seu escopo **precisa** rodá-la; ausência de binding é falha, não skip.

---

## 1. Estrutura

```text
spec/
├─ behavior/
│  ├─ requirements.md        uma linha por REQ-*, link para a regra e as fixtures
│  ├─ rules.json             registry: escopo, autoridade, binding por runtime
│  ├─ fixture.schema.json    JSON Schema de toda fixture
│  └─ tolerance.md           arredondamento e comparação de float
├─ fixtures/
│  ├─ shared/<rule>/<case>.json    PWA, Android, iOS (regra de produto)
│  ├─ community/<rule>/<case>.json nó do BE + PWA, Android, iOS
│  ├─ client/<rule>/<case>.json    PWA, Android, iOS (nunca o servidor)
│  └─ server/<rule>/<case>.json    só Rust (auth, nó, rendezvous, sinalização)
├─ scenarios/*.feature       Gherkin, um arquivo por fluxo visível
└─ tools/
   ├─ lint.ts                schema + registry + binding + tolerância
   └─ verify.ts              orquestrador de `bun run spec:verify`
```

`spec/tools/` é o único código executável em `spec/`. Sem dependência de produto, sem rede.

Nomes de diretório são o kebab-case do nome da regra (`EvaluateHazardAlerts` →
`evaluate-hazard-alerts`). O registry é a fonte da verdade do nome; `spec:lint` falha quando os dois
divergem.

---

## 2. Escopo e autoridade

| Escopo | Quem implementa | Quem **não** implementa |
|---|---|---|
| `shared` | os três clientes | servidor não reimplementa |
| `community` | pods comunitários + três clientes | auth/sinalização puros |
| `client` | PWA, Android, iOS | servidor |
| `server` | só Rust (auth/nó/rendezvous/sinalização/seed) | clientes (consomem a API) |

| Autoridade | Significado | Quem roda |
|---|---|---|
| `shared-rule` | implementada pelos runtimes do escopo (clientes e/ou pods comunitários) | ts, kotlin, swift, rust |
| `server-rule` | só servidor: identidade, nó, rendezvous e sinalização | Rust; clientes **não** implementam |
| `display-rule` | mapeamento puro de apresentação (unidade, arredondamento de display) | clientes |

**Linha divisória:** regra de feature (catálogo, rota, perigo, trânsito) é do cliente ou do envelope P2P;
regra de identidade, nó, descoberta e sinalização é do servidor; regra comunitária roda no nó do BE e nos clientes. O servidor não reimplementa regra
de produto.

---

## 3. Registry de regras

### 3.0 Requisitos, áreas e rastreabilidade

`REQ-<AREA>-<NNN>` é o requisito **granular** de uma regra; `R<n>` é o requisito de produto (SPECs §13.A).
Vários `REQ-*` podem apontar para o mesmo `R<n>`. O mapeamento vive em `spec/behavior/requirements.md`:

| REQ | Regra | Frase | Portas |
|---|---|---|---|
| `REQ-HZ-004` | `M8-ALERT-001` | Só alerta perigo dentro de 800 m e do cone de 60°, no máximo 5, do mais próximo para o mais distante. | `HazardRepository`, `Clock` |

Códigos de área usados nas fixtures:

| Área | Tema | Área | Tema |
|---|---|---|---|
| `THM` | tema dia/noite | `STP` | paradas |
| `UNI` | unidades e display | `DWL` | dwell |
| `POI` | pontos de interesse | `OPT` | otimização de ordem |
| `VEH` | veículo | `RCH` | parada atingida |
| `CAM` | câmera/recentralizar | `PRG` | progresso |
| `LOC` | localização/frescor | `RRT` | recálculo |
| `SET` | settings | `MAN` | manobra |
| `SRH` | busca | `ARV` | chegada |
| `SAV` | lugares salvos | `SPD` | velocidade/limite |
| `REC` | recentes | `VOX` | voz/som |
| `RTE` | rota | `HAZ` | perigo |
| `ALT` | alternativas | `ALR` | alerta |
| `NRG` | energia | `QUE` | fila offline |
| `PRC` | preço | `POP` | popup |
| `FCS` | previsão | `STL` | "ainda está lá?" |
| `CUR` | câmbio | `RAD` | radar |
| `CST` | custo | `FST` | rota mais rápida |
| `TRF` | trânsito | `REP` | reporte |
| `ETA` | chegada estimada | `ARR` | chegada/encerramento |
| `COV` | cobertura offline | `SHR` | compartilhar |
| `PLN` | viagem planejada | `KVM` | KV |
| `FLG` | feature flags | `TEL` | telemetria |
| `OBD` | OBD-II | `P2P` | peer swarm |
| `TOL` | pedágios | | |

### 3.1 Marco 1 — mapa e posição

| ID | Regra | Escopo | Autoridade | Runtimes | Fixture | Origem |
|---|---|---|---|---|---|---|
| `M1-THEME-001` | Escolher dia/noite por hora local, pôr do sol e histerese; respeitar override | `client` | display-rule | ts, kotlin, swift | `client/m1-theme-001/` | D2, D12 |
| `M1-UNITS-001` | Converter distância canônica para display sem alterar o valor armazenado | `client` | display-rule | ts, kotlin, swift | `client/m1-units-001/` | D2, R39 |
| `M1-UNITS-002` | Converter consumo canônico para display (L/100 km, L/km, km/L, mi/100 mi) | `client` | display-rule | ts, kotlin, swift | `client/m1-units-002/` | R39 |
| `M1-POI-001` | Retornar só POIs de camada habilitada dentro de bbox e zoom | `client` | shared-rule | ts, kotlin, swift | `client/m1-poi-001/` | D2, D8 |
| `M1-POI-002` | Declutter determinístico por zoom, prioridade de camada e id estável | `client` | shared-rule | ts, kotlin, swift | `client/m1-poi-002/` | D2 |
| `M1-POI-003` | Query de POI exige bbox/zoom/limite; vazio devolve cobertura, não ponto fabricado | `shared` | shared-rule | ts, kotlin, swift | `shared/m1-poi-003/` | D8, D16 |
| `M1-VEHICLE-001` | Validar perfil: ≥ 1 fonte, consumo ≥ 0, nível 0–100, capacidade e conectores | `shared` | shared-rule | ts, kotlin, swift | `shared/m1-vehicle-001/` | D2, R43 |
| `M1-VEHICLE-002` | Tanque compartilhado (flex): capacidade do grupo e divisão por uso | `shared` | shared-rule | ts, kotlin, swift | `shared/m1-vehicle-002/` | R33, R43 |
| `M1-CAMERA-001` | Recentralizar retoma follow; no-op quando já seguindo | `client` | shared-rule | ts, kotlin, swift | `client/m1-camera-001/` | D2 |
| `M1-LOC-001` | Classificar posição em fresh/stale/absent com limiares explícitos | `client` | shared-rule | ts, kotlin, swift | `client/m1-loc-001/` | R20 |
| `M1-SETTINGS-001` | Normalizar settings: corredor 1–50, enums válidos, fallback de idioma | `client` | shared-rule | ts, kotlin, swift | `client/m1-settings-001/` | R39, R40, R42 |

### 3.2 Marco 2 — busca

| ID | Regra | Escopo | Autoridade | Runtimes | Fixture | Origem |
|---|---|---|---|---|---|---|
| `M2-SEARCH-001` | `q` 2–120, `limit` 1–20, bbox opcional; ranking relevância × proximidade × histórico; vazio não fabrica lugar | `shared` | shared-rule | ts, kotlin, swift | `shared/m2-search-001/` | R41, D16 |
| `M2-SEARCH-002` | Normalizar query (trim, caixa, acento) e aceitar coordenada/Plus Code | `shared` | shared-rule | ts, kotlin, swift | `shared/m2-search-002/` | R41, D16 |
| `M2-RECENT-001` | Recents por `used_at_ms` desc, dedupe por lugar, poda em 20 | `client` | shared-rule | ts, kotlin, swift | `client/m2-recent-001/` | R41 |
| `M2-SAVED-001` | Validar lugar salvo: rótulo 1–40, kind home/work/custom, ponto válido, soft delete | `client` | shared-rule | ts, kotlin, swift | `client/m2-saved-001/` | R21 |

### 3.3 Marco 3 — pré-visualização

| ID | Regra | Escopo | Autoridade | Runtimes | Fixture | Origem |
|---|---|---|---|---|---|---|
| `M3-ROUTE-001` | Waypoints válidos/normalizados; rota com distância/duração ≥ 0, bounds e provider | `shared` | shared-rule | ts, kotlin, swift | `shared/m3-route-001/` | R29 |
| `M3-ALT-001` | Rotular e ordenar alternativas (mais rápida, mais curta, sem pedágio, delta) | `client` | display-rule | ts, kotlin, swift | `client/m3-alt-001/` | R29 |
| `M3-ENERGY-001` | Energia por perna/fonte com ganho e perda de altitude (road-load + grade) | `shared` | shared-rule | ts, kotlin, swift | `shared/m3-energy-001/` | R6, R32 |
| `M3-PRICE-001` | Preço: posto na rota → média regional → `unknown`; moeda conhecida; nunca zero | `shared` | shared-rule | ts, kotlin, swift | `shared/m3-price-001/` | R34, D16 |
| `M3-FORECAST-001` | Montar linhas por fonte, conjunto `unknown` e custo total; distância/tempo independentes de preço | `shared` | shared-rule | ts, kotlin, swift | `shared/m3-forecast-001/` | R32, D16 |
| `M3-CURRENCY-001` | Converter para moeda de referência; ausente/stale = desconhecido | `shared` | shared-rule | ts, kotlin, swift | `shared/m3-currency-001/` | R36, R37 |
| `M3-COST-001` | Custo = quantidade × preço em micros, arredondamento único half-away-from-zero | `shared` | shared-rule | ts, kotlin, swift | `shared/m3-cost-001/` | R32 |
| `M3-TRAFFIC-001` | Razão trânsito/livre → leve/moderado/pesado e cor semântica | `client` | display-rule | ts, kotlin, swift | `client/m3-traffic-001/` | R16 |
| `M3-ETA-001` | ETA = agora + duração restante (com trânsito) + dwell de paradas futuras | `client` | shared-rule | ts, kotlin, swift | `client/m3-eta-001/` | R29 |
| `M3-COVERAGE-001` | Área offline = bbox da rota + corredor de 3 km (configurável 1–50) | `shared` | shared-rule | ts, kotlin, swift | `shared/m3-coverage-001/` | R13, R25 |
| `M3-PLANNED-001` | Validar "sair às"/"chegar às" e calcular janela de partida | `client` | shared-rule | ts, kotlin, swift | `client/m3-planned-001/` | R29 |

### 3.4 Marco 4 — paradas

| ID | Regra | Escopo | Autoridade | Runtimes | Fixture | Origem |
|---|---|---|---|---|---|---|
| `M4-STOPS-001` | Origem/destino fixos; ordem estável; máximo 5; mover/remover não corrompe índices | `shared` | shared-rule | ts, kotlin, swift | `shared/m4-stops-001/` | R15, R29 |
| `M4-STOPS-002` | Adicionar insere após a parada atual e preserva a rota principal | `client` | shared-rule | ts, kotlin, swift | `client/m4-stops-002/` | R15 |
| `M4-DWELL-001` | Dwell soma no ETA e no total; ETA da perna não antecipa parada futura | `client` | shared-rule | ts, kotlin, swift | `client/m4-dwell-001/` | R29 |
| `M4-OPTIMIZE-001` | 2-opt determinístico até 5 pontos, desempate por id | `client` | shared-rule | ts, kotlin, swift | `client/m4-optimize-001/` | R29 |
| `M4-REACH-001` | Detectar parada atingida e aplicar auto-continue de 15 s | `client` | shared-rule | ts, kotlin, swift | `client/m4-reach-001/` | R29 |

### 3.5 Marco 5 — navegação

| ID | Regra | Escopo | Autoridade | Runtimes | Fixture | Origem |
|---|---|---|---|---|---|---|
| `M5-PROGRESS-001` | Progresso, distância restante, limiar de off-route e map-matching | `shared` | shared-rule | ts, kotlin, swift | `shared/m5-progress-001/` | R29 |
| `M5-REROUTE-001` | Alvo (próxima parada vs. principal), cadência 3 min/3 h, bypass manual | `shared` | shared-rule | ts, kotlin, swift | `shared/m5-reroute-001/` | R29, ADR 0006 |
| `M5-MANEUVER-001` | Escolher próxima manobra e instrução (sem texto de UI) | `shared` | shared-rule | ts, kotlin, swift | `shared/m5-maneuver-001/` | R29 |
| `M5-ARRIVE-001` | Chegada a < 50 m ou parado dentro de 100 m | `shared` | shared-rule | ts, kotlin, swift | `shared/m5-arrive-001/` | R29 |
| `M5-CAMERA-001` | Zoom por faixa de velocidade e aproximação de manobra | `client` | display-rule | ts, kotlin, swift | `client/m5-camera-001/` | R29 |
| `M5-ETA-002` | ETA restante com trânsito e dwell, atualizado a cada 60 s e em evento | `client` | shared-rule | ts, kotlin, swift | `client/m5-eta-002/` | R29 |

### 3.6 Marco 6 — velocidade e limite

| ID | Regra | Escopo | Autoridade | Runtimes | Fixture | Origem |
|---|---|---|---|---|---|---|
| `M6-SPEED-001` | Suavização, arredondamento e piso de 3 km/h | `shared` | shared-rule | ts, kotlin, swift | `shared/m6-speed-001/` | R29 |
| `M6-SPEED-002` | Máquina de estados de excesso: 2 s/1 s, tolerância, severo +20 | `shared` | shared-rule | ts, kotlin, swift | `shared/m6-speed-002/` | R29 |
| `M6-SPEED-003` | Limite desconhecido nunca fica vermelho nem toca som | `client` | shared-rule | ts, kotlin, swift | `client/m6-speed-003/` | R29 |
| `M6-SPEED-004` | Carência de 5 s após redução de limite | `shared` | shared-rule | ts, kotlin, swift | `shared/m6-speed-004/` | R29 |

### 3.7 Marco 7 — voz e sons

| ID | Regra | Escopo | Autoridade | Runtimes | Fixture | Origem |
|---|---|---|---|---|---|---|
| `M7-VOICE-001` | Selecionar instrução por tempo/distância e prioridade | `shared` | shared-rule | ts, kotlin, swift | `shared/m7-voice-001/` | R16 |
| `M7-VOICE-002` | Filtrar voz/som por modo (normal, só alertas, mudo) | `shared` | shared-rule | ts, kotlin, swift | `shared/m7-voice-002/` | R16 |
| `M7-VOICE-003` | Política de ducking e restauração (70%, 400 ms) | `client` | shared-rule | ts, kotlin, swift | `client/m7-voice-003/` | R16 |
| `M7-VOICE-004` | Descartar fala obsoleta (> 5 s e manobra passou) | `shared` | shared-rule | ts, kotlin, swift | `shared/m7-voice-004/` | R16 |

### 3.8 Marco 8 — perigos e popups

| ID | Regra | Escopo | Autoridade | Runtimes | Fixture | Origem |
|---|---|---|---|---|---|---|
| `M8-HAZARD-001` | TTL por tipo de perigo | `community` | shared-rule | rust, ts, kotlin, swift | `community/m8-hazard-001/` | R16 |
| `M8-HAZARD-002` | Duplicata: mesmo tipo, ≤ 50 m, ativo, ≤ 10 min → confirmação | `community` | shared-rule | rust, ts, kotlin, swift | `community/m8-hazard-002/` | R16 |
| `M8-HAZARD-003` | Confiança e remoção do perigo | `community` | shared-rule | rust, ts, kotlin, swift | `community/m8-hazard-003/` | R16 |
| `M8-ALERT-001` | Alerta: look-ahead 800 m, cone 60°, máx. 5, mais próximo primeiro | `shared` | shared-rule | ts, kotlin, swift | `shared/m8-alert-001/` | R16 |
| `M8-QUEUE-001` | Fila: ordem por captura, desempate por id, tentativas, teto 5, retry manual | `shared` | shared-rule | ts, kotlin, swift | `shared/m8-queue-001/` | R16, R19 |
| `M8-IDEMPOTENCY-001` | Replay devolve o perigo original e não adiciona confirmação | `community` | shared-rule | rust, ts, kotlin, swift | `community/m8-idempotency-001/` | R16 |
| `M8-VOTE-001` | Voto confirmar/negar atualiza contadores e confiança | `community` | shared-rule | rust, ts, kotlin, swift | `community/m8-vote-001/` | R16 |
| `M8-POPUP-001` | Prioridade, fila, expiração, ação padrão e teto de 3/30 s | `client` | shared-rule | ts, kotlin, swift | `client/m8-popup-001/` | R16 |
| `M8-STILL-001` | "Ainda está lá?" ao passar a < 300 m, janela 6 s | `client` | shared-rule | ts, kotlin, swift | `client/m8-still-001/` | R16 |
| `M8-RADAR-001` | Aviso de radar em 500/300/150 m e acoplamento com excesso | `client` | shared-rule | ts, kotlin, swift | `client/m8-radar-001/` | R16 |
| `M8-FASTER-001` | Oferta de rota mais rápida ≥ 2 min ou ≥ 5%; expirar mantém a rota | `client` | shared-rule | ts, kotlin, swift | `client/m8-faster-001/` | R16 |
| `M8-REPORT-001` | Validar reporte: tipo, ponto, rumo, hora, nota ≤ 140 | `shared` | shared-rule | ts, kotlin, swift | `shared/m8-report-001/` | R16 |

### 3.9 Marco 9 — chegada, share, planejadas

| ID | Regra | Escopo | Autoridade | Runtimes | Fixture | Origem |
|---|---|---|---|---|---|---|
| `M9-ARRIVAL-001` | Transição para `Arrived` e encerramento limpo (timers, wake lock) | `client` | shared-rule | ts, kotlin, swift | `client/m9-arrival-001/` | R29 |
| `M9-SHARE-001` | Conteúdo e validade do link de ETA | `client` | shared-rule | ts, kotlin, swift | `client/m9-share-001/` | R29 |
| `M9-PLANNED-002` | Antecedência da notificação = duração atual + margem (padrão 10 min) | `client` | shared-rule | ts, kotlin, swift | `client/m9-planned-002/` | R29 |
| `M9-SUMMARY-001` | Métricas do resumo e arredondamento | `client` | shared-rule | ts, kotlin, swift | `client/m9-summary-001/` | R29 |

### 3.10 Transversais

| ID | Regra | Escopo | Autoridade | Runtimes | Fixture | Origem |
|---|---|---|---|---|---|---|
| `X-KV-001` | Quotas de KV local; rejeitar sem truncar | `client` | shared-rule | ts, kotlin, swift | `client/x-kv-001/` | R17 |
| `X-FLAGS-001` | Flag local/build-time; sem atribuição no servidor | `client` | shared-rule | ts, kotlin, swift | `client/x-flags-001/` | R12 |
| `X-TELEMETRY-001` | Aplicar amostra ao perfil; inválida rejeitada sem mutar o último valor | `shared` | shared-rule | ts, kotlin, swift | `shared/x-telemetry-001/` | R5, R43 |
| `X-OBD-001` | Parse ELM327/PID (modo, código, fórmula, escala, offset) | `client` | shared-rule | kotlin, swift | `client/x-obd-001/` | R5 |
| `X-P2P-001` | SDP self-hosted; ICE Cloudflare; IPv6-first, IPv4/TURN fallback | `client` | shared-rule | ts, kotlin, swift | `client/x-p2p-001/` | R22, D15 |
| `X-TOLL-001` | Categoria de pedágio do veículo e moeda por país (tabela local) | `client` | shared-rule | ts, kotlin, swift | `client/x-toll-001/` | R26, Q8 (adiada) |
| `X-REGION-001` | Regiões de interesse: células locais; nenhuma lista vai ao servidor | `client` | shared-rule | ts, kotlin, swift | `client/x-region-001/` | D18 |

### 3.11 Servidor e P2P

| ID | Regra | Escopo | Autoridade | Runtimes | Fixture | Origem |
|---|---|---|---|---|---|---|
| `SRV-AUTH-001` | OIDC: validar `iss`/`aud`/`exp`/`nonce`/`state` e PKCE; sem e-mail/nome | `server` | server-rule | rust | `server/srv-auth-001/` | D13 |
| `SRV-AUTH-002` | Sessão opaca, TTL 7 dias, refresh rotativo e revogação | `server` | server-rule | rust | `server/srv-auth-002/` | D13 |
| `SRV-NODE-001` | Nó: TTL 120 s, heartbeat 30 s, máximo 5 por conta, `cell` grosseira | `server` | server-rule | rust | `server/srv-node-001/` | D14 |
| `SRV-NODE-002` | Nó `seed` autenticado por token de serviço, sem conta, com `hazard`/`traffic`/`signal` | `server` | server-rule | rust | `server/srv-node-002/` | D20 |
| `SRV-NODE-003` | Nó `seed` usa `coverage: all` e é devolvido para qualquer `cell`/`topic` | `server` | server-rule | rust | `server/srv-node-003/` | D25 |
| `SRV-PEER-001` | `peer_ref = HMAC(node_id, epoch, cell)`, rotação 10 min; `node_id` nunca vai a peers | `server` | server-rule | rust | `server/srv-peer-001/` | D15 |
| `SRV-KEY-001` | Chave pública rotaciona por época/célula; `PATCH` no máximo 1×/época; chave antiga rejeitada | `server` | server-rule | rust | `server/srv-key-001/` | D15 |
| `SRV-RDV-001` | Rendezvous devolve só `peer_ref`, chave, capacidades e TTL; sem conta/IP/coordenada | `server` | server-rule | rust | `server/srv-rdv-001/` | D15 |
| `SRV-SIGNAL-001` | Sinalização self-hosted encaminha SDP/ICE sem armazenar; não filtra `host`/`srflx` | `server` | server-rule | rust | `server/srv-signal-001/` | D15 |
| `P2P-ICE-001` | ICE com `host`/`srflx`/`relay` Cloudflare; direto antes de relay; falha vira `peer_unreachable` | `shared` | shared-rule | ts, kotlin, swift | `shared/p2p-ice-001/` | D15 |
| `P2P-ICE-002` | IPv6-first: prioriza candidatos/pares IPv6; IPv4 e TURN são fallback | `client` | shared-rule | ts, kotlin, swift | `client/p2p-ice-002/` | D23 |
| `SRV-SIGNAL-002` | SDP offer/answer só no `signal` self-hosted; Cloudflare não vê SDP | `server` | server-rule | rust | `server/srv-signal-002/` | D22 |
| `SRV-TURN-001` | Broker Cloudflare STUN/TURN: TTL 600 s, cache e `503 turn_unavailable`; sem relay próprio | `server` | server-rule | rust | `server/srv-turn-001/` | D15 |
| `P2P-SIGNAL-001` | Catálogo (PG) + estado (Redis) do semáforo; verifica assinatura/forma/TTL | `community` | shared-rule | rust, ts, kotlin, swift | `community/p2p-signal-001/` | D20 |
| `SRV-COMM-001` | Pod valida Ed25519/regra, deduplica `(author_key,id)` e grava no **próprio** store | `server` | server-rule | rust | `server/srv-comm-001/` | D20 |
| `SRV-COMM-002` | TTL/vacuum por tipo; remove expirado e mantém só a janela curta de semáforo | `server` | server-rule | rust | `server/srv-comm-002/` | D20 |
| `SRV-COMM-003` | `snapshot`/`delta` por `cell`/`topic` com cursor `updated_at_ms` | `server` | server-rule | rust | `server/srv-comm-003/` | D20 |
| `SRV-COMM-004` | Database-per-service: sem leitura cruzada, sem banco compartilhado, sem replicação | `server` | server-rule | rust | `server/srv-comm-004/` | D24 |
| `SRV-COMM-005` | Semáforo: catálogo no Postgres, estado só no Redis com TTL 10 min | `server` | server-rule | rust | `server/srv-comm-005/` | D24 |
| `SRV-INGEST-001` | Baixar fonte com timeout/limite, validar schema/licença e normalizar | `server` | server-rule | rust | `server/srv-ingest-001/` | D26 |
| `SRV-INGEST-002` | Gravar no DB do pod ou no S3 + `ObjectIndex`; escrita separada da leitura | `server` | server-rule | rust | `server/srv-ingest-002/` | D26 |
| `SRV-INGEST-003` | Após commit, publicar `delta`/`snapshot` via WebRTC; falha preserva versão anterior | `server` | server-rule | rust | `server/srv-ingest-003/` | D26 |
| `SRV-SEED-003` | Proxy/índice só serve objeto indexado e com `sha256`; versão/licença no índice | `server` | server-rule | rust | `server/srv-seed-003/` | D26 |
| `P2P-COMM-001` | `snapshot_request`/`snapshot`/`delta` com cursor; valida, persiste e serve | `community` | shared-rule | rust, ts, kotlin, swift | `community/p2p-comm-001/` | D20 |
| `P2P-COMM-002` | Qualquer peer com dado fresco (incluindo o BE) responde; sem líder/prioridade | `community` | shared-rule | rust, ts, kotlin, swift | `community/p2p-comm-002/` | D20 |
| `SRV-ABUSE-001` | `peer_ref` inválido não encaminha; `429` com backoff 1,2,4,8,16 s | `server` | server-rule | rust | `server/srv-abuse-001/` | D21 |
| `SRV-ABUSE-002` | 5 violações/10 min → `403 ip_banned` por 24 h, chave HMAC do IP | `server` | server-rule | rust | `server/srv-abuse-002/` | D21 |
| `SRV-ABUSE-003` | Peer válido offline é `peer_unavailable`, não conta para ban; resposta não revela existência | `server` | server-rule | rust | `server/srv-abuse-003/` | D21 |
| `SRV-S3-001` | Boot S3: `GetObject` permitido; `PutObject`/`DeleteObject` negados; senão aborta | `server` | server-rule | rust | `server/srv-s3-001/` | D17 |
| `SRV-S3-002` | Proxy de seed só `GET`/`HEAD`, dataset allowlist, range; sem escrita | `server` | server-rule | rust | `server/srv-s3-002/` | D17 |
| `SRV-SEED-001` | Rendezvous `topic=seed` só apresenta peers; sem índice/cache de objeto | `server` | server-rule | rust | `server/srv-seed-001/` | D19 |
| `P2P-SEED-001` | `announce`/`want`/`chunk`/`done`; chunk 16 KiB; `sha256` + manifesto | `shared` | shared-rule | ts, kotlin, swift | `shared/p2p-seed-001/` | D19 |
| `P2P-SEED-002` | P2P antes do S3; fallback após 2 falhas/2 s; servir só verificado; opt-in fora de Wi-Fi | `client` | shared-rule | ts, kotlin, swift | `client/p2p-seed-002/` | D19 |
| `P2P-SEED-003` | Objeto parcial, hash divergente ou manifesto inválido é descartado | `shared` | shared-rule | ts, kotlin, swift | `shared/p2p-seed-003/` | D19 |
| `P2P-ENV-001` | Envelope canônico Ed25519; dedupe `(key,id)`; ≤ 32 KiB; `ts_ms` ±5 min | `shared` | shared-rule | ts, kotlin, swift | `shared/p2p-env-001/` | D14 |
| `P2P-ANON-001` | Sem conta, `node_id` ou IP no envelope; chave e `peer_ref` efêmeros | `shared` | shared-rule | ts, kotlin, swift | `shared/p2p-anon-001/` | D15 |
| `P2P-REJECT-001` | Assinatura inválida, chave desconhecida ou `ts_ms` fora da janela → descarte | `shared` | shared-rule | ts, kotlin, swift | `shared/p2p-reject-001/` | D14 |

> Regras marcadas como adiadas não entram no gate da v0.0.1; quando entrarem, seguem o mesmo ciclo.

---

## 4. Formato de fixture

### 4.1 Exemplo

```json
{
  "fixture_id": "FX-HAZ-004-cone-60deg-in-range",
  "requirement": "REQ-HZ-004",
  "rule": "M8-ALERT-001",
  "scope": "shared",
  "authority": "shared-rule",
  "input": {
    "driver": { "point": { "lat": -4.16, "lon": -38.10 }, "heading_deg": 90, "speed_mps": 13.0 },
    "hazards": [
      { "id": "h1", "kind": "pothole", "point": { "lat": -4.16, "lon": -38.098 }, "confidence_bp": 6000 },
      { "id": "h2", "kind": "pothole", "point": { "lat": -4.16, "lon": -38.080 }, "confidence_bp": 6000 }
    ],
    "now_ms": 1730000000000
  },
  "expected": {
    "alerts": [
      { "hazard_id": "h1", "distance_m": 222.4, "bearing_deg": 90.0, "eta_s": 17.1 }
    ]
  },
  "tolerance": { "distance_m": 0.5, "eta_s": 0.5, "bearing_deg": 0.2 },
  "unordered": ["alerts"],
  "notes": "h2 está atrás do cone de 60° e não deve alertar."
}
```

### 4.2 Regras

- `fixture_id` único e estável: `FX-<AREA>-<NNN>-<slug>`. **Nunca** renumerar caso existente.
- `rule` existe no registry; o escopo do arquivo e o do registry precisam bater.
- `input` só dado puro: sem função, sem relógio, sem I/O. Todo input implícito (agora, ids, permissões,
  rede) é campo explícito.
- `expected` é a saída relevante completa. Para payload grande, usar `expected_file` ao lado.
- Falha usa `expected_error`:
  `{ "kind": "validation", "field": "carriers[0].capacity", "code": "validation_failed" }`.
  Texto de mensagem **nunca** é comparado.
- `tolerance` só para float e nunca acima do máximo de §5.
- `unordered` lista JSON Pointers de arrays comparados sem ordem. Fora disso, ordem importa.
- `notes` é documentação; não é comportamento.

### 4.3 JSON Schema (resumo normativo)

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Pekwaab behavior fixture",
  "type": "object",
  "required": ["fixture_id", "rule", "scope", "authority", "input"],
  "additionalProperties": false,
  "properties": {
    "fixture_id": { "type": "string", "pattern": "^FX-[A-Z]{2,6}-[0-9]{3}-[a-z0-9-]+$" },
    "requirement": { "type": "string", "pattern": "^REQ-[A-Z]{2,6}-[0-9]{3}$" },
    "rule": { "type": "string", "pattern": "^[A-Z][A-Z0-9]*-[A-Z0-9]+-[0-9]{3}$" },
    "scope": { "enum": ["shared", "client", "server"] },
    "authority": { "enum": ["shared-rule", "server-rule", "display-rule"] },
    "input": { "type": "object" },
    "expected": { "type": "object" },
    "expected_file": { "type": "string" },
    "expected_error": {
      "type": "object",
      "required": ["kind"],
      "properties": {
        "kind": { "enum": ["validation", "not_found", "conflict", "unavailable", "internal"] },
        "field": { "type": "string" },
        "code": { "type": "string" }
      }
    },
    "tolerance": { "type": "object", "additionalProperties": { "type": "number", "minimum": 0 } },
    "unordered": { "type": "array", "items": { "type": "string" } },
    "notes": { "type": "string" }
  },
  "oneOf": [
    { "required": ["expected"], "not": { "required": ["expected_error"] } },
    { "required": ["expected_file"], "not": { "required": ["expected_error"] } },
    { "required": ["expected_error"], "not": { "required": ["expected"] } }
  ]
}
```

### 4.4 Registro (`rules.json`)

```json
{
  "M8-ALERT-001": {
    "requirement": "REQ-HZ-004",
    "scope": "shared",
    "authority": "shared-rule",
    "bindings": {
      "typescript": "packages/domain/src/use_case/evaluate_hazard_alerts.ts#evaluateHazardAlerts",
      "kotlin": "native/android/domain/src/main/kotlin/com/pekwaab/domain/use_case/EvaluateHazardAlerts.kt#EvaluateHazardAlerts",
      "swift": "native/ios/Domain/Sources/PekwaabDomain/UseCase/EvaluateHazardAlerts.swift#EvaluateHazardAlerts"
    }
  }
}
```

`spec:lint` confere que o arquivo existe e que o símbolo declarado está presente. Stub que lança é `error`,
não `pass`.

---

## 5. Comparação e tolerância

| Tipo | Comparação | Exemplo |
|---|---|---|
| Inteiro, string, bool, enum, null | exata | `price_source: "unknown"`, `cost_minor: null` |
| Dinheiro (`*_minor`) | inteiro exato | `24756` |
| Preço unitário (`*_micros`) | inteiro exato | `1390000` |
| Float com `tolerance` | `abs(real − esperado) ≤ tolerância` | `distance_m: 222,4 ± 0,5` |
| Float sem `tolerance` | exata | contadores, índices |
| Arrays | sensível a ordem, salvo `unordered` | alertas são nearest-first |
| Objetos | chaves de `expected` precisam bater; chave extra no real falha, salvo `allow_extra: true` | evita campo silencioso |
| Timestamp de relógio | input explícito (`now_ms`), nunca relógio de parede | reproduzível |
| Texto localizado | nunca comparado; só chaves e códigos | sem inglês em fixture |

**Tolerâncias máximas:**

| Grandeza | Tolerância |
|---|---|
| Distância | 0,5 m |
| Duração | 0,5 s |
| Velocidade | 0,05 m/s |
| Bearing | 0,2° |
| Energia | 0,001 kWh |
| Combustível | 0,01 L/kg |
| Dinheiro e preço | exatos (inteiros) |

Runtime que precisa de tolerância maior muda `spec/behavior/tolerance.md` pelo gate de aprovação. Alargar
dentro de um teste é defeito.

---

## 6. Runners

| Runtime | Módulo | Entrada do runner | Framework | Comando |
|---|---|---|---|---|
| TypeScript | `packages/domain` | `test/spec/runner.ts` | `bun test` | `bun run spec:ts` |
| Kotlin | `native/android/domain` | `src/test/kotlin/com/pekwaab/domain/spec/SpecFixtureTest.kt` | JUnit 5 parameterized | `./gradlew :domain:test` |
| Swift | `native/ios/Domain` | `Tests/PekwaabDomainTests/SpecFixtureTests.swift` | XCTest (casos dinâmicos) | `swift test` |
| Rust (só `server`) | `backend/crates/domain` | `tests/spec_fixtures.rs` | `cargo test -p pekwaab-domain` | `cargo test` |

### 6.1 Contrato do runner

1. Resolver o diretório de spec por `PEKWAAB_SPEC_DIR`, padrão `<repo>/spec`.
2. Carregar toda fixture cujo escopo inclua o runtime (`shared` + o escopo do runtime).
3. Despachar por `rule`. **Regra sem binding é `missing`, e `missing` é falha.**
4. Comparar `expected` com o valor produzido usando §5.
5. Escrever um relatório JSON em `artifacts/spec/<runtime>.json` (e JUnit XML quando o framework suportar) e
   sair non-zero em qualquer falha, `missing` ou fixture que não parseia.
6. Nunca pular fixture porque uma porta não está disponível. Porta obrigatória ausente = `error`, não
   `skipped`.

### 6.2 Formato do relatório

```json
{
  "runtime": "kotlin",
  "runtime_version": "2.0.21",
  "spec_version": "2026-12-03",
  "fixtures": [
    {
      "fixture_id": "FX-HAZ-004-cone-60deg-in-range",
      "rule": "M8-ALERT-001",
      "status": "pass",
      "duration_ms": 3
    }
  ],
  "summary": { "total": 41, "passed": 40, "failed": 1, "missing": 0, "error": 0 }
}
```

`status` ∈ `pass` | `fail` | `missing` | `error`.

### 6.3 Orquestrador

`bun run spec:verify` roda `spec/tools/lint.ts`, depois cada runner, e mescla em
`artifacts/spec/verify.json`:

```text
fixture                                  ts      kotlin   swift    rust
FX-HAZ-004-cone-60deg-in-range           pass    pass     pass     pass
FX-FCS-002-unknown-price-not-zero        —       —        —        pass
FX-UNI-003-miles-from-meters             pass    pass     pass     —
```

Célula `—` só quando o escopo exclui o runtime. Qualquer outro buraco falha. Relatório ausente é falha, não
sucesso vazio. `spec:verify --reports-only` mescla relatórios já existentes (iteração local e merge de CI).

---

## 7. Cenários Gherkin

Um arquivo por fluxo visível. O cenário referencia requisito e fixtures; não substitui o teste de domínio.

| Arquivo | Fluxo | Requisito | Fixtures |
|---|---|---|---|
| `app_open.feature` | abrir no mapa, permissão, GPS ausente | R20 | `M1-LOC-001`, `M1-THEME-001` |
| `vehicle_management.feature` | listar, adicionar, editar, remover, selecionar | R42, R43 | `M1-VEHICLE-001/002` |
| `poi_layers.feature` | ligar/desligar camada no mapa e em Settings | D11 | `M1-POI-001/002` |
| `day_night.feature` | auto por pôr do sol e override | D12 | `M1-THEME-001` |
| `search_destination.feature` | buscar, escolher, Casa/Trabalho, recentes | R21, R41 | `M2-*` |
| `route_preview.feature` | alternativas, previsão, custo, Ir | R32, R37 | `M3-*` |
| `route_options.feature` | evitar pedágio/rodovia, recálculo | R29 | `M3-ROUTE-001` |
| `stops.feature` | adicionar, reordenar, remover, dwell | R15, R29 | `M4-*` |
| `navigation.feature` | banner, ETA, off-route, recálculo | R29 | `M5-*` |
| `speed_limit.feature` | estados de excesso, sem limite | R29 | `M6-*` |
| `voice.feature` | instruções, modos, ducking | R16 | `M7-*` |
| `hazard_report.feature` | reportar online/offline, dedupe, fila | R16 | `M8-*` |
| `hazard_alert.feature` | alerta por cone, "ainda está lá?" | R16 | `M8-ALERT-001`, `M8-STILL-001` |
| `arrival_share.feature` | chegada, resumo, compartilhar ETA | R29 | `M9-*` |
| `offline_mode.feature` | cache, timestamp, fila, retry | R13 | `M3-COVERAGE-001`, `M8-QUEUE-001` |
| `settings.feature` | idioma, unidades, moeda, corredor | R39–R42 | `M1-SETTINGS-001`, `M1-UNITS-001/002` |

---

## 8. CI e detecção de drift

```text
job spec-lint      bun run spec:lint                 schema, registry, bindings, tolerância
job spec-ts        bun run spec:ts                   ─┐
job spec-kotlin    ./gradlew :domain:test             │ cada um envia artifacts/spec/<runtime>.json
job spec-swift     swift test                         │
job spec-rust      cargo test -p pekwaab-domain     ─┘
job spec-gate      bun run spec:verify --reports-only
                   falha em failed/missing/error; publica a matriz
```

Regras do gate:

1. **Sem skip silencioso.** Runtime que não reporta fixture do seu escopo falha.
2. **Sem binding ausente.** `spec-lint` confere arquivo e símbolo; stub que lança é `error`.
3. **Sem contrabando de escopo.** Fixture `server` com binding de cliente falha.
4. **Sem mutação de fixture escondida.** Mudança de fixture e de domínio entram no mesmo pacote de
   aprovação, com diff visível ao owner.
5. **Determinismo.** Fixture contém `now_ms`, ids e permissões; runner que lê relógio/rede é corrigido.
6. **A matriz é a evidência.** `verify.json` + comentário no PR anexam-se ao relatório de QA.

Hook de pré-push roda `bun run spec:verify` por conveniência; o gate real é o CI.

---

## 9. Como adicionar, mudar ou remover uma regra

1. **Requisito.** Adicionar `REQ-<AREA>-<NNN>` em `requirements.md` com uma frase e as portas.
2. **Registro.** Adicionar ao registry com `scope` e `authority`. `server-rule` quando precisa de catálogo
   ou dado da comunidade; `shared-rule` quando precisa funcionar offline; `display-rule` quando só mapeia
   valor para display.
3. **Fixtures.** No mínimo caminho feliz, borda (ausente/zero/limite) e, se a regra falha, erro.
4. **Gherkin.** Adicionar cenário se for visível ao motorista, referenciando requisito e fixtures.
5. **TypeScript primeiro.** Implementar no domínio com testes de fake; rodar `bun run spec:ts` e
   `spec:lint`.
6. **Parar para aprovação** do pacote spec + domínio (diff + vermelho/verde).
7. **Depois da aprovação**, implementar em Kotlin, Swift e (para `shared`/`server`) Rust, adicionando
   bindings. Nenhuma implementação adiciona caso especial não coberto por fixture.
8. **Ligar a UI** em cada cliente: comando em `ui-domain` + método de porta se necessário. A ação de UI é
   traduzida uma vez.
9. **Provar paridade** com o checklist de §10 e anexar `verify.json`.

Remoção segue o mesmo caminho: apagar fixtures, entrada de registry e todos os bindings no mesmo pacote.

---

## 10. Checklist de paridade

Antes de declarar mudança cross-platform pronta. Cada item é sim/não; um "não" precisa de exceção
registrada ou TODO nomeando o cliente ausente.

- [ ] Regra registrada com escopo e autoridade corretos.
- [ ] Toda fixture valida contra o schema.
- [ ] Todo runtime do escopo reporta `pass` em toda fixture.
- [ ] Nenhum runtime reporta `missing` ou `error`.
- [ ] Casos incluem borda e, quando aplicável, erro.
- [ ] Dinheiro comparado como inteiro; sem igualdade de float em dinheiro.
- [ ] Floats dentro da tolerância; nenhuma tolerância alargada localmente.
- [ ] Ordenação e desempate iguais (fila, alertas, paradas).
- [ ] `unknown` tem a mesma forma (custo nulo, `price_source: "unknown"`), nunca zero.
- [ ] Mesma validação produz a mesma **chave** de mensagem e o mesmo caminho de campo.
- [ ] Unidades: canônicas dentro; conversão só na camada de display.
- [ ] ID do requisito no comentário/teste que implementa.
- [ ] Tela, rótulos e estados vazio/erro/offline/permissão nos três clientes.
- [ ] Chaves i18n em todos os locales; nenhuma cópia literal.
- [ ] Ação de UI mapeia para o mesmo comando de negócio nos três clientes.
- [ ] Android Auto/CarPlay expõem superfície equivalente ou exceção registrada.
- [ ] Offline idêntico: ordem da fila, teto de tentativas, faixa de cache.
- [ ] Telemetria e permissões degradam para os mesmos estados.
- [ ] Dia/noite, reduced motion e mínimos de acessibilidade em todos.
- [ ] Cenário de aceitação re-rodado quando o fluxo dirigido muda.
- [ ] `bun run spec:verify` e gates por runtime verdes, com evidência.
- [ ] Owner aprovou spec + domínio antes de adapters e UI.

---

## 11. Exceções de plataforma

Válidas só quando escritas aqui, aprovadas em `docs/approvals/` e refletidas em `SPECs.md`.

| ID | Plataforma | Restrição | Diferença permitida | Continua obrigatório |
|---|---|---|---|---|
| `PX-1` | Android Auto | template proíbe overlay e lista livre | lista limitada; sem toggle de camada no carro | mesmos alertas/ordem/voz |
| `PX-2` | CarPlay | sem digitação livre em movimento | destino por lista/recentes/salvos/voz | mesmos resultados e validação |
| `PX-3` | Web | sem background location com aba fechada | orientação pausa; sem keep-alive falso | estado "orientação pausada" |
| `PX-4` | Web | reconhecimento de voz varia por browser | `speechAvailable: false` mostra texto/lista | mesma resolução após o texto |
| `PX-5` | iOS | limites de background | posição pode ficar esparsa | stale marcado, nunca ao vivo |
| `PX-6` | Todos | hardware OBD-II pode faltar | porta reporta `unsupported` | entrada manual sempre disponível |

Qualquer diferença fora desta tabela é drift.

---

## 12. Protótipo e contrato

O protótipo (D9):

- fica em `prototypes/<work-id>/` e **nunca** é mergeado em `apps/web`;
- não é a quarta implementação e não recebe binding;
- valida interação, estados e critérios antes de programar;
- gera Playwright que vira contrato de UI para PWA, Android e iOS.

Se o protótipo revelar mudança de regra, a regra volta ao ciclo spec + fixture + aprovação. O protótipo
nunca é fonte da verdade.

---

## 13. Anti-padrões

| Errado | Por que falha | Certo |
|---|---|---|
| "Igualamos a outra plataforma na mão depois" | drift invisível até o motorista notar | fixture agora; TODO com owner só se inevitável |
| Implementar `server-rule` no cliente "por velocidade" | duas autoridades, duas respostas | chamar a API e cachear com timestamp |
| Regra sem fixture "porque só uma plataforma usa" | será copiada | fixture em escopo `client` |
| Comparar string formatada entre plataformas | diferença de locale não é comportamento | comparar valores e chaves |
| Aumentar tolerância dentro do teste | esconde divergência real de arredondamento | mudar `tolerance.md` via aprovação |
| Fixture que lê relógio/rede | flake, depois skip | `now_ms` e inputs explícitos |
| Copiar Kotlin para Swift | divergência na primeira correção | implementação independente atrás das mesmas fixtures |
| Pular fixture porque a porta não é suportada | build verde, produto quebrado | retornar o estado documentado e assertar |
| Guardar regra em componente/hook/SQL/manifesto | duas fontes de verdade | regra no domínio |

---

## 14. Definição de pronto cross-platform

1. `REQ-*` escrito, regra registrada, fixtures no escopo certo.
2. Todo runtime do escopo passa toda fixture, reportado em `artifacts/spec/verify.json`.
3. A ação de UI mapeia para um comando de negócio por cliente, e o mapeamento é idêntico.
4. Checklist de §10 percorrido; exceções registradas com aprovação.
5. `bun run spec:verify`, os gates de lint/test/build e o cenário de aceitação afetado verdes.
6. Owner aprovou spec + domínio antes de adapters e UI entrarem.

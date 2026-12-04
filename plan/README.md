# Pekwaab — plano v0.0.1

Esta pasta contém **o plano completo e autocontido** do Pekwaab v0.0.1: produto, features por marco,
arquitetura, regras de domínio, estratégia de testes, aceitação e assets de marca. A árvore de código é
construída a partir dele (§11.3).

---

## Comece por aqui

1. Leia **[`SPECs.md`](SPECs.md)** — é a fonte da verdade. Em conflito, ele vence.
2. Leia **[`CONTRACT.md`](CONTRACT.md)** antes de escrever qualquer regra de negócio.
3. Consulte os anexos quando precisar de detalhe:

| Arquivo | Use quando precisar de… |
|---|---|
| [`SPECs.md`](SPECs.md) | visão, escopo, features, critérios de aceite, testes, planos, backlog, decisões |
| [`GLOSSARY.md`](GLOSSARY.md) | vocabulário, unidades canônicas, regras de nomes |
| [`DATA_MODEL.md`](DATA_MODEL.md) | entidades, value objects, storage, offline e sync |
| [`API.md`](API.md) | contrato HTTP, pods comunitários, payloads, erros, limites, idempotência |
| [`DESIGN_TOKENS.md`](DESIGN_TOKENS.md) | cores, tipografia, espaçamento, movimento, ícones |
| [`CONTRACT.md`](CONTRACT.md) | registry de regras, fixtures, tolerâncias, runners, paridade |
| [`assets/`](assets/) | logo, ícones de app, biblioteca semântica de ícones |

---

## O produto em uma frase

Pekwaab é um companheiro de direção **consciente de energia**: planeja a viagem pelo veículo, mostra
distância, tempo, energia por fonte e custo aproximado com honestidade (`unknown` em vez de zero), orienta
curva a curva, funciona offline e compartilha perigos — sendo um produto só na web, no Android e no iPhone,
com Android Auto e CarPlay.

---

## Estrutura deste plano

```text
plan/
├─ README.md               este arquivo
├─ SPECs.md                documento único (produto + features + planos + testes)
├─ GLOSSARY.md             termos, unidades e nomes
├─ DATA_MODEL.md           entidades, storage, offline/sync
├─ API.md                  contrato HTTP + pods comunitários
├─ DESIGN_TOKENS.md        tokens visuais e uso de marca/ícones
├─ CONTRACT.md             contrato de comportamento (spec/fixtures)
└─ assets/
   ├─ README.md            como usar marca e ícones
   ├─ brand/               logo e ícones do app (SVG)
   └─ icons/               33 ícones semânticos (24×24, currentColor) + preview
```

---

## Como iniciar a árvore

Na raiz do repositório novo (vazio de código). Se este diretório ainda não for um repositório git, rode
`git init` primeiro (ou copie `plan/` para o repositório novo); os comandos assumem `plan/` na raiz.

```bash
# branch sem histórico anterior
git switch --orphan rebuild/0.0.1

# copie esta pasta para a raiz
cp -R /caminho/para/plan ./plan
git add plan
git commit -m "docs(plan): add unified SPECs for the 0.0.1 rebuild"
```

Ordem de construção (detalhe em `SPECs.md` §11.3):

1. `spec/` + `backend/` (workspace Rust) com as fixtures do Marco 1.
2. `packages/domain` (TS), `packages/adapters-fake`, `packages/ui-domain`, `packages/ui-web`, `apps/web`.
3. `native/android/domain` e `native/ios/Domain` com o mesmo runner de fixtures.
4. `backend/crates/{domain,adapters,services,app}` para as regras de servidor.
5. Marco 1: mapa, marcador, recentralizar, dia/noite, POI, Settings.
6. Só então a escada de aceitação, começando por **S1**.

Regra de ouro: **spec e domínio antes de adapter e UI; fixture antes de implementação.**

---

## Os nove marcos

| Marco | Entrega | Gate |
|---|---|---|
| 1 | Mapa fullscreen, marcador, recentralizar, dia/noite, POI, Settings | fixtures + demo + contrato de POI |
| 2 | Busca por nome, Casa/Trabalho, recentes, favoritos, categorias | busca + estados |
| 3 | Prévia com alternativas, previsão por fonte e custo | energia + preço + custo |
| 4 | Paradas: adicionar, reordenar, remover, dwell | route session |
| 5 | Navegação: banner, faixas, ETA, recálculo | **S1 executável** |
| 6 | Velocímetro e limite com estados de excesso | histerese + sem limite |
| 7 | Voz, sons, ducking, busca por voz | prioridade + modos |
| 8 | Perigos, alertas, popups, fila offline | idempotência + dedupe |
| 9 | Chegada, compartilhar ETA, viagens planejadas, Settings | demo 3 clientes + S1 aprovado |

---

## Regras que nunca mudam

- Sem migração, backfill ou shim antes de 1.0.0.
- Sem regra de negócio fora do domínio (componente, hook, handler, SQL, manifesto).
- Sem número inventado: `unknown` é estado, nunca zero.
- Sem coordenada crua na UI normal.
- Sem texto de interface fora do catálogo de localização.
- Sem commit/push sem o owner escrever exatamente `approved` depois do stage.
- Todo comportamento compartilhado tem fixture e roda nos runtimes do escopo.
- O **BE** é um conjunto de serviços always-on (gateway/auth/directory/signaling/turn/seed/admin + pods hazard/traffic/traffic_signal): cada pod tem seu store, emite credencial TURN Cloudflare e não há API HTTP de feature.
- Login Google/Apple/Microsoft é obrigatório para o servidor e para ser nó; o modo local não exige conta.
- Peers veem `peer_ref` efêmero e o **IP** da conexão direta (ou o relay TURN); conta e `node_id` nunca cruzam o fio P2P.
- **SDP é self-hosted**; **ICE (STUN/TURN) é Cloudflare**; IPv6-first com fallback IPv4/TURN. Em conexão direta o peer vê o IP, em relay vê o TURN.
- Seed **estático** é S3 somente leitura: tiles/catálogo/assets; nativo lê direto com chave read-only, PWA via proxy; o boot prova que a credencial não escreve.
- Perigo, semáforo e trânsito ficam em pods independentes, cada um com seu Postgres/Redis; sem banco compartilhado e sem replicação. Cada pod é **apenas mais um nó**: clientes trocam snapshot/delta com qualquer peer, sem líder ou prioridade.
- No semáforo, catálogo (ponto/URL/timing) fica no Postgres e **só o estado atual** fica no Redis, com TTL de 10 min.
- O conjunto dos pods cobre todos os `topic`; cada pod cobre todas as `cell` do seu tópico (`radius_m`/`priority` são consulta/ordenação). Cada pod baixa fontes externas para DB ou S3 + índice e redistribui por WebRTC.
- Seed também trafega por P2P: objetos `sha256` em chunks de 16 KiB; S3 é origem/fallback e o cache P2P
  reduz a taxa do MEGA.
- Regiões de interesse são locais; o servidor não recebe lista de regiões.
- Só nó autenticado vê `peer_ref`/IP; `peer_ref` inválido repetido sofre backoff e ban de IP por 24 h.

---

## Assets

- Marca: [`assets/brand/`](assets/brand/) — logo e ícones (SVG).
- Ícones semânticos: [`assets/icons/`](assets/icons/) — 33 ícones 24×24 em `currentColor`, com mapeamento
  para Lucide/Material/SF Symbols e uma prévia em [`assets/icons/preview.html`](assets/icons/preview.html).
- Uso, proporção e recoloração: [`DESIGN_TOKENS.md`](DESIGN_TOKENS.md) §1 e §12.

---

## Escopo e próximo passo

- **Escopo:** Pekwaab v0.0.1, servidor mínimo (identidade/seed/sinalização) e P2P WebRTC.
- **S1:** ainda não executado na árvore nova; só ele está habilitado.
- **Próximo passo:** aplicar o bootstrap (§11.3) e entregar o Marco 1 com fixtures e demo; auth/nó/
  rendezvous/sinalização entram antes do Marco 8.

# Pekwaab — SPECs

**Documento único de produto, features, planos e testes.**
Versão do plano: `0.0.1-plan.1` · Base: 2026-12-03 · Idioma: português do Brasil.
Identificadores, nomes de código, comandos e IDs de requisito permanecem em inglês (convenção do repositório).

> **Este arquivo é a fonte da verdade.** Ele consolida a visão, o escopo, as decisões, a arquitetura, as
> features por marco, as regras de domínio, os critérios de aceite, a estratégia de testes, a aceitação e
> o plano de entrega. Os anexos (`GLOSSARY.md`, `DATA_MODEL.md`, `API.md`, `DESIGN_TOKENS.md`,
> `CONTRACT.md`, `assets/`) detalham pontos específicos e **não podem contradizer** este documento.
> Em caso de conflito, vale `SPECs.md`; a correção é feita aqui primeiro.

**Sumário**

| § | Seção | § | Seção |
|---|---|---|---|
| [0](#0-como-usar-este-plano) | Como usar este plano | [7](#7-modelo-de-dados) | Modelo de dados |
| [1](#1-produto) | Produto | [8](#8-api) | API |
| [2](#2-decisões-e-restrições) | Decisões e restrições | [9](#9-estratégia-de-testes) | Estratégia de testes |
| [3](#3-arquitetura-alvo) | Arquitetura alvo | [10](#10-aceitação-e-evidências) | Aceitação e evidências |
| [4](#4-contrato-de-comportamento) | Contrato de comportamento | [11](#11-plano-de-entrega) | Plano de entrega |
| [5](#5-features-por-marco) | Features por marco | [12](#12-como-trabalhar) | Como trabalhar |
| [6](#6-features-transversais) | Features transversais | [13](#13-apêndices) | Apêndices |

---

## 0. Como usar este plano

### 0.1 Para que serve

Este plano é a **referência normativa única** do Pekwaab v0.0.1. Ele reúne produto, features, arquitetura,
regras e testes em um documento autocontido.

Ele responde, para cada entrega:

1. **O que** o produto faz e o que ele deliberadamente não faz.
2. **Por que** cada decisão existe (rastreável a `D<n>`, `R<n>` ou `ADR`).
3. **Como** o comportamento é especificado (regra de domínio + fixture + contrato de porta).
4. **Onde** o código mora (runtime, pacote, camada).
5. **Como provar** que está pronto (testes por nível + critérios de aceite + evidência).

### 0.2 Ordem de leitura recomendada

| Ordem | Seção | Quando ler |
|---:|---|---|
| 1 | §1 Produto | antes de qualquer decisão de escopo |
| 2 | §2 Decisões e restrições | antes de propor arquitetura ou feature |
| 3 | §3 Arquitetura alvo | antes de criar pacote, crate ou módulo |
| 4 | §4 Contrato de comportamento | antes de escrever regra de negócio |
| 5 | §5 Features por marco | ao planejar e ao implementar cada marco |
| 6 | §6 Features transversais | ao tocar veículo, dinheiro, offline, áudio, dados |
| 7 | §9 Estratégia de testes | antes de abrir o primeiro PR |
| 8 | §10 Aceitação | antes de qualquer deploy |
| 9 | §11 Plano de entrega | para sequenciar o trabalho |
| 10 | §12 Como trabalhar | regras de branch, aprovação e DoD |

### 0.3 Anexos normativos

| Arquivo | Conteúdo | Muda com que frequência |
|---|---|---|
| [`GLOSSARY.md`](GLOSSARY.md) | vocabulário, unidades canônicas, regras de nomes | raramente |
| [`DATA_MODEL.md`](DATA_MODEL.md) | entidades, value objects, storage por runtime, offline/sync | junto com fixture |
| [`API.md`](API.md) | contrato HTTP, códigos de erro, headers | junto com DTO |
| [`DESIGN_TOKENS.md`](DESIGN_TOKENS.md) | cores dia/noite, tipografia, espaçamento, movimento, ícones | junto com UI |
| [`CONTRACT.md`](CONTRACT.md) | formato de fixture, registry completo de regras, tolerâncias, runners, paridade | junto com regra |
| [`assets/`](assets/) | logo, ícones do app e biblioteca semântica de ícones | junto com marca/UI |

### 0.4 Convenções de identificadores

| Prefixo | Significado | Exemplo | Observação |
|---|---|---|---|
| `D<n>` | decisão do owner | `D7` | registrada na §2.1 |
| `ADR nnnn` | decisão de arquitetura difícil de reverter | `ADR 0003` | §2.2 |
| `R<n>` | requisito de produto herdado e preservado | `R32` | §13.A |
| `M<n>-<AREA>-<NNN>` | ID de **regra do Marco n** | `M1-THEME-001` | **não** é cenário médio |
| `S<n>` / `M<n>` / `L<n>` | cenário de aceitação (simples/médio/grande) | `S1`, `L1` | só `S1` habilitado |
| `FX-...` | fixture | `FX-HAZ-004` | ver `CONTRACT.md` |
| `F<nnn>` | item de trabalho | `F001` | ligado a um marco |
| `PH-<n>` | fase de infraestrutura | `PH-3` | §11.1 |
| `Q<n>` / `INF-<n>` / `O<n>` | questão aberta | `Q1` | §2.4 |

> Cuidado permanente: `M1-THEME-001` é **regra do Marco 1**. `M1` sozinho é o **cenário médio 1**. Quando
> houver risco de ambiguidade, escreva "Marco 1" e "cenário M1".

### 0.5 O que este plano NÃO carrega

- Nenhum código de produto: a implementação é construída a partir deste plano (§11.3).
- Nenhuma migração de banco, backfill ou shim de compatibilidade (proibido antes de 1.0.0).
- Nenhum dado real de usuário, coordenada privada, segredo ou chave.
- Nenhuma dependência de API paga, dado proprietário do Waze ou asset copiado de terceiros.

---

## 1. Produto

### 1.1 Visão

Pekwaab é um **companheiro de direção** para quem precisa responder, antes e durante a viagem, perguntas
que um navegador comum ignora:

- o veículo consegue completar o trajeto com a energia atual?
- onde carregar ou abastecer, e quanto custa?
- o que acontece se a conexão ou o GPS sumirem no meio da estrada?
- quais perigos outros motoristas já viram?
- a experiência é a mesma no celular e na tela do carro?

Aplicativos de navegação otimizam tempo. Pekwaab otimiza a **viagem inteira**: energia, custo, offline,
comunidade e paridade entre plataformas.

### 1.2 A promessa

Antes de sair, o Pekwaab informa **distância, duração, energia por fonte e custo aproximado**.
Durante a viagem, dá **orientação curva a curva** que respeita o veículo e os dados realmente
disponíveis, continua funcionando quando a conexão ou o GPS degradam e avisa sobre perigos reportados.
Ao chegar, encerra a navegação de forma limpa e volta ao mapa.

A promessa só vale se os números forem honestos. **Preço, taxa de câmbio, limite de velocidade ou GPS
ausente aparecem como `unknown`, nunca como zero, estimativa inventada ou dado ao vivo.**

### 1.3 Diferenciais

| Diferencial | O que significa no produto |
|---|---|
| **Consciente de energia** | Previsão e navegação por fonte: kWh para eletricidade, litros para líquidos, kg para GNV. Consumo, ganho/perda de altitude, preço no posto, média regional, conectores e nível atual entram no plano. Custo exibido na moeda de referência do motorista. |
| **Offline primeiro** | A área da rota é cacheada (bbox da rota + corredor de 3 km) com perigos e trânsito quando disponíveis. Toda tela mostra a idade do dado cacheado. Reportes offline guardam a chave de idempotência e sobem do mais antigo para o mais novo. |
| **Perigos da comunidade** | Motoristas reportam polícia, acidente, buraco, interdição, radar e similares; quem está perto recebe alerta e pode confirmar ou negar. Pekwaab usa os próprios reportes e dados abertos — não a rede privada do Waze. |
| **Superfícies nativas no carro** | Android Auto e CarPlay são superfícies de navegação de primeira classe, não espelho do celular. O contrato de comportamento é compartilhado; o chrome da plataforma não. |

### 1.4 Princípios

1. **O veículo é a unidade de planejamento.** Todo plano parte de um perfil de veículo: fontes de
   energia, consumo por fonte, nível atual e conectores. Plano que ignora o veículo não é plano Pekwaab.
2. **Desconhecido é um estado.** Preço, taxa, GPS, limite ou conexão ausentes produzem `unknown` ou
   `cached` explícito. O produto nunca fabrica zero, limite ou leitura ao vivo.
3. **Offline é um modo, não um erro.** Perder conexão muda o que está disponível, não se o app funciona.
   O motorista vê o que está cacheado e há quanto tempo.
4. **Atenção do motorista vem primeiro.** Controles alcançáveis com uma mão, texto escaneável, nenhum
   popup cobre banner de manobra, velocímetro ou limite. Digitação acontece antes de dirigir ou por voz.
5. **Regras vivem no domínio, uma vez por runtime.** Regra compartilhada tem fixture em `spec/`; todo
   runtime que a implementa roda a mesma fixture. Drift é teste falhando.
6. **Evidência acima de alegação.** Um marco termina quando as fixtures passam e a demo é gravada. Um
   release termina quando S1 passa e o owner valida a evidência.
7. **Um produto, três clientes.** PWA, Android e iPhone compartilham fluxos, rótulos, validações e estados
   vazios/erro. O chrome da plataforma pode diferir; o comportamento não.
8. **Alpha é descartável.** Até 1.0.0 os bancos são descartáveis: mude o schema direto, recrie os dados
   alpha, não escreva migração.
9. **Inglês no repositório, cópia localizada nos catálogos.** Identificadores, comentários e documentos
   técnicos em inglês; texto de interface apenas nos catálogos de cada plataforma.
10. **Dados abertos e próprios.** Pekwaab consome OSM e dados próprios. Não raspa nem revende dados
    privados de concorrente.

### 1.5 Personas de referência

Personas são arquétipos de teste, **não contas**. Elas derivam cenários de aceitação e roteiros de demo.

| Persona | Contexto | O que valida |
|---|---|---|
| **Ana — elétrica urbana** | MG4, cidade e litoral, bateria no fim do dia | previsão kWh, busca de carregador por conector, custo por kWh |
| **Carlos — flex na estrada** | Kwid 1.0 flex, viagem longa, posto esporádico | consumo por fonte, tanque compartilhado, preço regional vs. posto |
| **Marina — corredor sem sinal** | viagem longa, 3G/roaming, GPS instável | offline, fila de reportes, dado cacheado com timestamp |
| **Rui — passageiro/segundo aparelho** | ETA compartilhado, sem dirigir | compartilhar ETA, leitura sem permissão de localização |

Cenários S/M/L derivam dessas personas e estão na §10.

### 1.6 Escopo da v0.0.1

- **Servidor mínimo (Rust)** atrás de um gateway público: identidade federada, diretório de nós,
  sinalização SDP self-hosted, ICE STUN/TURN Cloudflare e **serviços comunitários independentes**
  always-on, cada um com seu Postgres/Redis.
- **P2P de primeira classe**: perigos, semáforos, trânsito e compartilhamentos viajam em data channels
  WebRTC; os pods do BE são peers duráveis, cobrem todas as regiões e também ingerem fontes externas.
- **Seed estático em S3 somente leitura**: tiles, catálogos e assets; nativo lê direto e PWA via proxy; o
  boot prova que a credencial não escreve.
- **Seed P2P estático**: objetos content-addressed são cacheados e redistribuídos por peers; S3 é
  origem/fallback. Perigo/trânsito/semáforo não vão para o S3.
- **Login obrigatório** (Google, Apple ou Microsoft) para identidade, nó e P2P; só nó autenticado vê
  `peer_ref`/IP de peers. O seed S3 é leitura pública e o modo local continua sem conta.
- **Três clientes que são um produto**: PWA (Bun + TypeScript), Android (Kotlin), iOS (Swift).
- **Um contrato de comportamento** (`spec/`) executado por todos os runtimes em CI.
- **Offline de primeira classe**: reportes enfileirados no momento da captura; mapa/perigos cacheados com
  timestamp; nada de dado velho apresentado como vivo.
- **Sem migração antes de 1.0.0.**
- **Uma escada de entrega** em 9 marcos verticais, cada um com fixture, demo e evidência.

### 1.7 Fora de escopo

| Excluído | Por que espera |
|---|---|
| APIs HTTP de feature no servidor (veículo, rota, previsão, postos, busca, OBD-II, KV, flags) | capacidades de produto vivem no cliente; perigo/semáforo/trânsito são servidos pelos pods comunitários via P2P, não por HTTP. |
| Rede social: amigos, chat, feed, ranking, avatar e pontos | não é necessário para a promessa; a superfície comunitária é reporte e alerta de perigo. |
| Planos pagos, assinatura, anúncio e local patrocinado | sem monetização na v0.0.1; o produto não vende atenção. |
| Tráfego em tempo real do Waze, dados proprietários e feeds raspados | sem licença; não pode ser dependência. |
| Atualização automática de câmbio | o motorista define a taxa manual; refresh automático é `TODO` rastreado (R38). |
| Fallback de conteúdo no servidor quando o P2P falha | o servidor não é proxy de feature; sem peer, o cliente usa dado local/cacheado. |
| API de regiões de interesse no servidor | as regiões são locais; o servidor não guarda interesses/localização. |
| Telemetria OBD-II ao vivo, histórico de viagens e dashboards | previsão e navegação funcionam sem telemetria; OBD-II é posterior. |
| Gestão de frota, despacho e sessão multi-motorista | o produto é um motorista e um veículo ativo por sessão. |
| Geração progressiva de route packs e CDN | cache da área da rota está no escopo; packs progressivos são adiados (PH-6). |
| Conversa com assistente geral/LLM | voz limitada a comandos de navegação e busca. |
| Migração, backfill e shim de compatibilidade | bancos alpha descartáveis até 1.0.0. |

### 1.8 Sinais de sucesso

A v0.0.1 termina quando **um motorista consegue**: abrir o Pekwaab, ver o veículo em um mapa fullscreen,
planejar uma rota consciente de energia, dirigi-la com orientação curva a curva, receber alertas de
perigo e chegar — e repetir o mesmo fluxo na web, no Android e no iPhone, com navegação no Android Auto
e no CarPlay. A evidência S1 prova a rota dirigida e a comparação GPS/velocidade. O owner então valida
0.0.1 como 1.0.0.

Métricas de produto (não de vaidade) para o alpha:

| Sinal | Meta alpha | Como medir |
|---|---|---|
| Previsão com custo conhecido vs. desconhecido | ≥ 80% das rotas S1–S4 com custo conhecido | contador `forecast_unknown_total{source}` e `report.json` |
| Viagem dirigida sem sair da rota | ≤ 5% das amostras off-route em S1 | `report.json` (`off_route_samples`) |
| Reporte offline concluído | 100% dos reportes com ≤ 5 tentativas | log de fila + reconcilição |
| Paridade de fluxos | 3/3 clientes para cada fluxo do marco | checklist em `docs/approvals/` |
| Acessibilidade | 100% dos alvos ≥ 44×44 e nomes acessíveis | teste `ui-web` + auditoria manual |

---

## 2. Decisões e restrições

### 2.1 Decisões do owner (D1–D12)

| ID | Decisão | Consequência prática |
|---|---|---|
| **D1** | **Escopo 0.0.1**: o produto é o Pekwaab 0.0.1 definido neste plano; o domínio é implementado a partir dele. | O plano é a única referência. |
| **D2** | Seguir os marcos estilo Waze, garantindo os requisitos. **Marco 1** = mapa fullscreen, marcador, recentralizar, dia/noite; já prever POIs e Settings com veículos, unidades e visibilidade de POI. | O primeiro slice não é "só mapa": inclui contrato de POI e Settings. |
| **D3** | Regras sincronizadas entre PWA/Android/iPhone; código nativo por plataforma; **Bun workspace** para a web; domínio com testes unitários e adapters fake; UI com propriedades = entradas/valores exibidos e métodos = ações de UI; nomes de domínio são de negócio. | Um domínio por runtime, fixtures compartilhadas, nenhum termo de UI no domínio. |
| **D4** | **Sem Bun API.** Servidor mínimo em **Rust** (auth/directory/signaling). Backend não roda WASM. | `backend/` Rust; `packages/` só PWA; sem domínio WASM compartilhado. |
| **D5** | **Spec + fixtures; domínio nativo por plataforma.** | `spec/` é o contrato; cada runtime implementa e roda as mesmas fixtures; drift falha o CI. |
| **D6** | **Pacote de aprovação coerente**: um pacote por mudança coerente (docs, testes vermelhos, implementação verde, deploy), com todos os caminhos listados; o owner faz o stage. | Sem commit sem o token exato `approved`. |
| **D7** | **MapLibre GL JS + tiles vetoriais** na PWA. | Mapa atrás de `MapPort`; dia/noite são estilos vetoriais; PMTiles no offline. |
| **D8** | **POI no cliente desde o Marco 1**, com extract local/offline; **PostGIS não serve POI**. | Marco 1 usa `PoiProvider` + fake + extract pequeno; o servidor não serve catálogo de POI. |
| **D9** | **Prototype gate**: requirements cria um protótipo PWA descartável + testes Playwright por feature, antes dos programadores; depois programadores implementam PWA + Android + iOS + backend. | Estados `prototype` e `prototype-approved` no board; protótipo nunca entra em `apps/web`. |
| **D10** | Formulário de veículo com **Save explícito + validação + toast**. | Erros no formulário; exclusão continua com confirmação separada. |
| **D11** | Visibilidade de camada de POI **no sheet do mapa e em Settings, um único estado persistido**. | `PoiVisibility` única; duas vistas. |
| **D12** | Tema **Auto / Dia / Noite**. | `map_theme` é enum de três valores; regra automática é o padrão. |
| **D13** | **Login obrigatório** com Google, Apple ou Microsoft para identidade, nó, rendezvous e sinalização. O seed S3 é leitura pública; o modo local usa seed/cache. | OIDC + sessão; a conta é a única identidade que o servidor conhece. |
| **D14** | **P2P WebRTC é o transporte principal; o BE é um conjunto de serviços independentes always-on.** O BE reúne gateway/auth/directory/signaling/turn/seed/admin e os pods hazard/traffic/traffic_signal; não há API HTTP de feature. | Data channels com STUN/TURN; cada pod é um peer e persiste no próprio store. |
| **D15** | **Anonimato de conta:** `peer_ref` rotativo e chave de sessão; IP visível só em conexão direta; TURN Cloudflare esconde o IP do peer. O servidor é o único que liga conta↔nó. | Peers nunca veem conta, e-mail, nome, provedor ou `node_id`; veem IP direto ou o relay. |
| **D16** | **Provedores de feature no cliente.** Tiles, rota, busca e POI são adapters do cliente (provider público/licenciado ou dado local); o servidor não proxia nem armazena. | Chave restrita por plataforma; licença/atribuição no cliente; PostGIS só para comunidade; sem OSRM no servidor. |
| **D17** | **Seed estático em S3 somente leitura.** Tiles, catálogos e assets ficam em buckets S3; nativo lê direto com chave read-only, PWA lê pelo proxy do servidor. | O boot prova que a credencial não escreve; se escrever, o servidor não sobe. |
| **D18** | **Regiões de interesse são locais.** O cliente calcula as células e consulta o rendezvous; o servidor não guarda interesses. | Sem API de regiões; sync entre dispositivos é P2P opcional. |
| **D19** | **Seed estático também trafega por P2P.** S3 é origem/fallback; clientes cacheiam e servem blobs verificados por hash. | Reduz egress do MEGA; P2P-first; servir é opt-in fora de Wi-Fi. |
| **D20** | **Serviços comunitários independentes.** `hazard`, `traffic` e `traffic_signal` são pods always-on, cada um com seu próprio Postgres/Redis; são **apenas mais nós** na rede. | Sem banco compartilhado e sem replicação; clientes pedem snapshot/delta a qualquer peer, sem líder. |
| **D24** | **Database-per-service.** Nenhum serviço lê o store do outro; semáforo usa Postgres para catálogo (URL/ponto/timing) e Redis só para o estado atual. | Pods independentes; se um cair, o cache P2P cobre a janela e não há failover de dados. |
| **D25** | **Cobertura global dos pods.** Cada pod cobre todas as `cell` do seu `topic`; o conjunto cobre todos os `topic`; `radius_m`/`priority` são consulta/ordenação, não partições. | Nenhum pod fica limitado a uma região; o rendezvous o devolve para qualquer célula do seu tópico. |
| **D26** | **Ingestão de fontes externas.** Cada pod responsável baixa/atualiza, valida, normaliza e grava no próprio DB ou no S3 + índice de objetos; depois distribui por WebRTC. | Escrita S3 separada da leitura; falha mantém a última versão válida e marca `stale`. |
| **D21** | **Acesso autenticado e defesa de enumeração.** Só nó autenticado vê `peer_ref`/IP; `peer_ref` inválido repetido sofre backoff exponencial e ban de IP por 24 h. | Sem discovery anônimo; ban por HMAC do IP, com revogação admin. |
| **D22** | **SDP self-hosted; ICE na Cloudflare.** Offer/answer e candidatos passam pelo `signal` próprio; Cloudflare só fornece STUN/TURN. | A Cloudflare não vê SDP nem opera o signaling. |
| **D23** | **IPv6-first.** O cliente prioriza candidatos/pares IPv6; IPv4 e TURN são fallback. | Sem IPv6, cai para IPv4 sem falhar; métricas por família. |

### 2.2 ADRs

| ADR | Decisão | Status no plano |
|---|---|---|
| `0001` | Offline basemap: mapa vetorial/PMTiles próprio; raster OSM pré-baixado não vai para produção (política de uso de tiles). | aceito; implementação em PH-6 |
| `0002` | Swarm P2P para tráfego/perigos: sinalização + política de domínio; sem payload armazenado no servidor. | aceito; conexão direta; **em escopo na v0.0.1** |
| `0003` | Route packs offline: corredor `X km`, download progressivo, detalhe graduado, janela móvel sobre PMTiles. | proposto; implementação em PH-6 |
| `0004` | P2P **WebRTC** com o servidor como seed sempre ligado; STUN/TURN Cloudflare, direto primeiro. | aceito |
| `0005` | Pedágios e preços na rota: base própria, editável pela comunidade, adapters pagos opcionais. | proposto; **fora da v0.0.1** |
| `0006` | Route session: rota principal + sub-rota ativa, paradas ordenadas, alternativas, recálculo 3 min / 3 h. | aceito; implementação nos Marcos 4–5 |
| `0007` | Simulador alpha com "avançar tempo" (+1 h), parando em parada/destino/controle de trânsito. | aceito; alpha only |

### 2.3 Restrições técnicas inegociáveis

1. **Domínio puro.** Nenhum import de framework, banco, HTTP, DOM, plataforma ou pacote de UI em um
   domínio. Rust: só `thiserror` (+ std). TS: `lib: ["ES2022"]`, sem `DOM`.
2. **Sem regra em componente, hook, handler HTTP, SQL, manifesto ou job de import.**
3. **Sem migração/backfill/shim antes de 1.0.0.** `CREATE TABLE IF NOT EXISTS` + fingerprint de schema;
   divergência recria o store alpha.
4. **Sem texto de interface no código.** Só catálogos de localização; chave faltante falha o build.
5. **Sem coordenada crua na UI normal.** Tudo por nome (lugar, endereço, salvo, veículo, posto);
   coordenada só em superfície explícita de debug/simulador.
6. **Sem número inventado.** Preço/taxa/limite/GPS ausente = `unknown`; cache = `cached` com timestamp.
7. **Sem mistura.** Fontes de energia não se somam; moedas não se somam; unidades canônicas dentro,
   display só na borda.
8. **Sem segredo no repositório, no log ou no artefato de CI.** Provider sem variável fica desabilitado.
9. **Determinismo em teste.** Sem relógio de parede, rede, aleatório ou locale implícito; tempo, IDs e
   permissões são entradas explícitas.
10. **Idioma.** Identificadores/comentários/docs técnicos em inglês; texto de usuário nos catálogos. A
    exceção intencional é o vocabulário de reconhecimento de voz (frases localizadas são dado, não ID).
11. **Sem identidade de conta no wire P2P.** O envelope só tem `peer_ref`, chave de sessão e assinatura;
    nada de e-mail, nome, provedor, `account_id` ou `node_id`.
12. **STUN/TURN Cloudflare.** O cliente usa `host`/`srflx` e, quando necessário, `relay`; o servidor não
    descarta candidatos. Em conexão direta o peer vê o IP; em TURN, vê o relay.

### 2.4 Questões abertas (com default para não bloquear)

| ID | Questão | Default | Custo de reversão |
|---|---|---|---|
| `Q1` | P2P é o transporte padrão do conteúdo comunitário? | **sim** (D14); modo local sem conta quando offline | toggle local |
| `Q3` | Chave de assinatura dos envelopes? | **Ed25519 por nó**, rotacionada com `peer_ref` | storage de chave + recuperação |
| `Q4` | Lista demo de amenidades até existir extract próprio? | **não** — provider/extract local no cliente | já decidido (D8/D16) |
| `Q5` | Gerenciador offline em Android/iOS antes do PMTiles? | **sim**, lista/remoção primeiro | adapter de storage |
| `Q6` | Deploy alpha automático a cada push? | **manual** até o Marco 5; depois automático com gate S1 | runner + credencial |
| `Q7` | WebRTC data channels ou libp2p? | **WebRTC** (D14) | reescrever transporte |
| `Q8` | Categorias de pedágio? | **capturada no cadastro do veículo**; moeda segue o país | tabela de preços |
| `A1` | `spec/` na raiz ou em `packages/spec`? | **raiz** `spec/` | mover + 4 runners |
| `A2` | Um crate de adapters/services com módulos, ou um por item? | **um de cada com módulos** | split mecânico |
| `A3` | Persistência iOS: SwiftData ou JSON atrás de `StoragePort`? | **JSON + índice em memória** | trocar um adapter |
| `A4` | Serviços `signal`/`directory` na v0.0.1? | **sim**, parte do servidor mínimo | um serviço + adapters |
| `A5` | Painel KPI/admin no backend ou ferramenta interna? | **ferramenta interna separada** | remover um serviço |
| `INF-1` | Alpha e beta compartilham o data plane de referência? | **sim**, bancos próprios separados | duplicar data plane |
| `INF-2` | Enforce de `NetworkPolicy` com CNI capaz? | **não** na v0.0.1; documentar gap | trocar CNI (downtime) |
| `O4` | Orientação no Marco 1? | **retrato apenas**, nota de paridade | suportar paisagem |
| `O5` | Onde fica a visibilidade de POI em Settings? | **aba própria "Mapa e POI"** | mover painel |
| `O6` | Como apresentar permissão negada? | **cartão inferior + faixa no topo, sem modal** | redesenhar estado |

Qualquer resposta do owner entra em §2.1 (se for decisão de produto) ou §2.2 (se for ADR), com data e
palavras do owner, antes de a implementação mudar.

---

## 3. Arquitetura alvo

### 3.1 Quatro runtimes e um contrato

| Runtime | Linguagem | Pacote de domínio | Superfície | Artefato | Teste de domínio |
|---|---|---|---|---|---|
| Web/PWA | TypeScript strict | `packages/domain` | `packages/ui-domain` + `packages/ui-web` + `apps/web` | bundle estático em CDN | `bun test` |
| Android | Kotlin | `native/android/domain` | `native/android/app` + Android Auto | APK/AAB | JUnit |
| iOS | Swift | `native/ios/Domain` | `native/ios/App` + CarPlay | archive/TestFlight | XCTest |
| Servidor | Rust stable | `backend/crates/domain` (auth, peer policy, community, ingest, seed) | `backend/crates/services` (auth, directory, signaling, turn, hazard, traffic, traffic_signal, ingest, seed) | imagem por role | `cargo test` |
| Contrato | JSON + Gherkin | — | `spec/` | nenhum (dado) | todos rodam |

**Um produto** significa comportamento compartilhado, **não código compartilhado**. Nenhum runtime importa
o domínio de outro. A sincronização é comportamental: as mesmas fixtures produzem os mesmos valores em
todos os lugares.

### 3.2 Regra de dependência

```text
backend                                    PWA
┌──────────────────┐              ┌──────────────────────────┐
│ app (binário)    │              │ apps/web  (wiring)       │
│  services (axum) │              │  ui-web   (React, DOM)   │
│   adapters (I/O) │              │   adapters-web (browser) │
│    domain (puro) │◄─ ports ──    │    ui-domain (estado)    │
└──────────────────┘              │     domain (puro)        │
                                  └──────────────────────────┘
            Android / iOS
      views ── ui-domain ── domain (puro)
                 ▲
           ports implementados por adapters de plataforma
```

Setas apontam **para dentro**. O domínio não tem aresta de saída para adapter, framework, banco, UI ou
plataforma. Portas são declaradas pelo domínio e implementadas para fora — essa inversão é o que permite
trocar e falsificar adapters.

| De | Pode depender de | Não pode depender de |
|---|---|---|
| `backend/crates/domain` | `thiserror` + std | axum, tokio, sqlx, reqwest, serde, adapter/service/app |
| `backend/crates/adapters` | domain, sqlx/reqwest/parsers, tokio | services, app |
| `backend/crates/services` | domain, axum, tower, serde | sqlx, reqwest, módulo de adapter |
| `backend/crates/app` | todos acima | — |
| `packages/domain` | nada do workspace | React, DOM/Node, fetch, IndexedDB, `Date`, `Math.random`, adapters |
| `packages/adapters-fake` | domain | React, pacotes de UI |
| `packages/adapters-web` | domain | React, ui-domain, ui-web |
| `packages/ui-domain` | domain | React, DOM, adapters reais |
| `packages/ui-web` | ui-domain, domain (só tipos) | implementação de adapter no import; portas vêm por contexto |
| `apps/web` | todos acima | outro app |
| `native/*/domain` | bibliotecas base da plataforma | frameworks de UI, módulo app |

**Como é imposto:** teste de dependência no Rust + `cargo tree`; `tsconfig` sem `DOM` + ESLint
`no-restricted-imports`/`no-restricted-globals` + dependency-cruiser; Gradle module boundary + teste
estilo ArchUnit/detekt; SwiftPM target graph. Falha = build vermelho.

### 3.3 Construção adapter-first

Toda capacidade, em todo runtime, é construída nesta ordem. Um passo não começa antes do anterior existir:

1. **Porta** com doc comment: entradas, saídas, unidades, erros, invariantes, ordenação.
2. **Fake + contract test** determinístico (relógio manual, IDs sequenciais). O teste é escrito uma vez e
   invocado pelo fake e pelo adapter real.
3. **Use case** dependendo só da porta.
4. **Adapter real** passando o mesmo contract test.
5. **UI/transporte** chamando o use case; sem regra.

Nenhum use case sem porta e fake. Nenhum adapter real sem contract test. Nenhum estado de UI sem UI port
e fake. Isso mantém o produto testável sem banco, tela, rede ou motorista.

### 3.4 Estrutura de repositório alvo

```text
pekwaab/
├─ backend/
│  ├─ Cargo.toml                  [workspace] resolver = "2"
│  ├─ rust-toolchain.toml
│  └─ crates/
│     ├─ domain/                  entidades, value objects, use cases, ports, policies, errors
│     ├─ adapters/                oidc, postgres/postgis, redis, s3, s3-writer, source-http, cloudflare-turn, webrtc, clock, ids
│     ├─ services/                gateway, auth, directory, signaling, turn, hazard, traffic, traffic_signal, ingest, seed, admin, http
│     └─ app/                     main.rs, config.rs, wiring.rs, role.rs
├─ packages/
│  ├─ domain/                     @pekwaab/domain
│  ├─ adapters-fake/              @pekwaab/adapters-fake
│  ├─ adapters-web/               @pekwaab/adapters-web
│  ├─ ui-domain/                  @pekwaab/ui-domain
│  └─ ui-web/                     @pekwaab/ui-web
├─ apps/web/                      @pekwaab/web (shell, SW, manifest)
├─ native/
│  ├─ android/                    domain (Kotlin) + app + Android Auto
│  └─ ios/                        Domain (Swift) + App + CarPlay
├─ spec/
│  ├─ behavior/                   requirements.md, rules.json, fixture.schema.json, tolerance.md
│  ├─ fixtures/                   shared/, client/, server/
│  ├─ scenarios/                  Gherkin de fluxos visíveis
│  └─ tools/                      lint.ts, verify.ts
├─ docs/                          produto, arquitetura, UX, infra, aprovações
├─ assets/                        ícones e dados estáticos
├─ brand/                         marca
├─ .agents/                       skills dos papéis
├─ prototypes/                    protótipos descartáveis (D9)
└─ artifacts/                     evidência de teste/aceitação (git-ignored)
```

### 3.5 Fronteiras de confiança

| ID | Fronteira | O que cruza | Controle |
|---|---|---|---|
| TB1 | Dispositivo | entrada, GPS, relógio, storage | entrada do cliente é não confiável; GPS/heading/speed são advisory; relógio local só como `captured_at_ms`; servidor carimba o próprio tempo. |
| TB2 | Borda pública | JSON/WS sobre TLS | só o gateway é exposto; CORS/Origin restritos; limite de tamanho/rate; sessão OIDC é a credencial; cookie HttpOnly + CSRF ou Bearer. |
| TB3 | Serviços internos | JSON HTTP no cluster | nenhum serviço interno publicado; erro de downstream preserva status; erro de transporte vira `502`. |
| TB4 | Provedores terceiros | OIDC (Google/Apple/Microsoft), Cloudflare STUN/TURN | validar `iss`/`aud`/`exp`/`nonce`; nunca confiar em e-mail; Cloudflare só ICE, nunca SDP; credencial efêmera; erro vira `502`/`503` sem payload. |
| TB5 | Peer (P2P) | SDP + data channels + envelopes assinados | `peer_ref`/chave de sessão e IP (IPv6/IPv4 direto) ou relay TURN; verificar Ed25519 e forma; bloqueio local por peer. |
| TB6 | Admin | abuso, revogação, saúde | `x-admin-token`, DNS interno; rotas admin não passam pelo gateway; sem conteúdo de feature. |
| TB7 | Segredos | credenciais de provedor | só variável de ambiente; sem segredo em código/fixture/imagem/log; provider sem variável fica desabilitado. |
| TB8 | Seed S3 | estático (tiles/catálogo/assets) | credencial **read-only**; boot prova que não escreve; proxy só `GET`/`HEAD`; chave nunca no browser; sem dado comunitário. |
| TB9 | Pods comunitários | envelopes + store próprio | cada pod valida Ed25519/regra antes de gravar; dedupe `(key,id)`; TTL; sem conta no payload; sem leitura cruzada de banco. |
| TB10 | Fontes externas | HTTP/arquivo do provedor | baixar com timeout/limite; validar schema/licença; nunca executar conteúdo; falha mantém última versão válida. |

### 3.6 Configuração

Seleção por ambiente; ausência significa **feature desabilitada** ou adapter demo determinístico, e a
resposta diz isso (rota demo, lugares demo) em vez de fingir dados de estrada.

| Variável | Papel | Ausente |
|---|---|---|
| `PEKWAAB_ROLE` | `gateway`, `auth`, `directory`, `signaling`, `turn`, `hazard`, `traffic`, `traffic_signal`, `ingest`, `seed`, `all` | `all` |
| `PORT` / `*_PORT` | porta de um role | 8080–8089 |
| `AUTH_DATABASE_URL` | contas/sessões | auth não sobe |
| `DIRECTORY_REDIS_URL` | nós/presença | directory não sobe |
| `SIGNALING_REDIS_URL` | presença de sinalização | signaling não sobe |
| `HAZARD_DATABASE_URL` / `HAZARD_REDIS_URL` | store do pod hazard | pod não sobe |
| `TRAFFIC_DATABASE_URL` / `TRAFFIC_REDIS_URL` | store do pod traffic | pod não sobe |
| `TRAFFIC_SIGNAL_DATABASE_URL` / `TRAFFIC_SIGNAL_REDIS_URL` | catálogo (PG) + estado (Redis) | pod não sobe |
| `SOURCE_*` / `INGEST_INTERVAL_S` | fontes externas e periodicidade | ingestão desabilitada |
| `S3_WRITE_*` | publisher de objetos (ingestão) | S3 write desabilitado |
| `SEED_INDEX_DATABASE_URL` | índice de objetos do seed | seed/proxy sem índice |
| `SERVICE_TOKEN` | autentica pods comunitários como serviço | pod não sobe |
| `ABUSE_REDIS_URL` | rate limit/banimento | fallback em memória (alpha) |
| `OIDC_GOOGLE_CLIENT_ID` / `_SECRET` | login Google | provedor desabilitado |
| `OIDC_APPLE_*` | login Apple (team/key/private key) | provedor desabilitado |
| `OIDC_MICROSOFT_*` | login Microsoft | provedor desabilitado |
| `SESSION_SECRET` | hash/rotação de sessão | startup falha |
| `PEER_REF_SECRET` | HMAC de `peer_ref` | startup falha |
| `IP_HASH_SECRET` | HMAC do IP no banimento | startup falha |
| `ABUSE_WINDOW_S` / `ABUSE_BAN_THRESHOLD` / `ABUSE_BAN_TTL_S` | 600 s / 5 / 86400 s | padrão seguro |
| `CLOUDFLARE_TURN_KEY_ID` / `_API_TOKEN` | credencial do TURN Cloudflare | login/nó ainda funcionam; TURN desabilitado |
| `IPV6_FIRST` / `ICE_CANDIDATE_POLICY` | `true` / `ipv6-first`; fallback IPv4 | padrão |
| `TURN_TTL_S` / `TURN_CACHE_SKEW_S` | TTL e margem (600/60) | padrão |
| `ALLOWED_ORIGINS` | CORS/WS | nenhuma origem (falha fechada) |
| `S3_ENDPOINT` / `S3_REGION` | endpoint S3-compatible | seed desabilitado |
| `S3_READONLY_ACCESS_KEY` / `_SECRET` | credencial read-only | seed desabilitado |
| `S3_DATASETS` | mapa `dataset=bucket` (tiles/catalog/assets) | proxy responde `503` |
| `S3_PROBE_OBJECT` | objeto para o boot | startup falha |
| `RUST_LOG` | filtro | `info` |

Startup falha rápido e nomeia o caminho/variável quando um store não abre. Nunca cai para memória depois
de configuração inválida, porque isso perderia estado silenciosamente. Shutdown: para de aceitar, drena
requisições em voo, faz flush do WAL, sai non-zero se um listener não subiu.

### 3.7 Observabilidade

| Sinal | Forma | Regra |
|---|---|---|
| Logs | JSON: `ts`, `level`, `service`, `version`, `request_id`, `event`, campos | sem payload P2P/SDP, sem token, sem cookie, sem e-mail/nome, sem IP completo; `account_id` pseudônimo |
| Traces | um span por requisição, filho por chamada de porta, provedor como atributo | latência de OIDC/ICE separável do domínio |
| Métricas | `http_requests_total{route,status}`, `nodes_online`, `signals_relayed_total{outcome}`, `p2p_ice_failures_total`, `auth_failures_total{provider}`, `invalid_peer_ref_total`, `ip_bans_total`, `community_snapshot_p2p_total`, `community_snapshot_be_total`, `turn_credentials_total`, `ice_selected_pair_family_total{family}` | sinal de produto: peers conectados e sessões ativas, não conteúdo |
| Health | `GET /health` → `{"status","version"}`; mapa `services` opcional no gateway | readiness = porta aberta e stores abertos |
| Aceitação | `artifacts/S1/*` | evidência antes de qualquer deploy |

### 3.8 Falha e degradação

| Falha | Detectada por | Comportamento | Motorista vê |
|---|---|---|---|
| Sem rede | `NetworkPort`, erro de request | serve cache local; fila P2P espera; sem fallback de servidor | selo offline + "dados cacheados" |
| Sem sessão | `AuthPort` | modo local (mapa, veículo, settings); não vira nó, não descobre peer | "entre para conectar" |
| Provedor OIDC fora | 5xx/timeout no login | sessão existente continua; novo login `502 provider_error` | "não foi possível entrar agora" |
| Sinalização fora | WS fechado | data channels existentes sobrevivem; sem novos peers | "sem novos peers" |
| NAT/firewall bloqueia ICE | timeout de `peer_unreachable` | tenta TURN Cloudflare; se falhar, tenta outro peer/cache | "não foi possível conectar" |
| TURN indisponível | `503 turn_unavailable` | direto IPv6/IPv4 continua; cache local; retry | "conexão segura limitada" |
| IPv6 indisponível | ICE sem candidato IPv6 | prefere IPv4; TURN como fallback; sem erro fatal | silencioso |
| Peer saiu | `peer_unavailable` | tenta outro peer da célula; senão local | silencioso / "peer indisponível" |
| Nó expirado | `410 node_expired` | recria nó e reassina | silencioso |
| Rate limit | `429` + `Retry-After` | backoff exponencial | silencioso; diagnóstico |
| `peer_ref` inválido | tentativa em `to`/época/célula | 429 com backoff 1,2,4,8,16 s; 5 em 10 min → 403 `ip_banned` por 24 h | genérico |
| IP banido | `ban:ip:<hmac>` no Redis | 403 `ip_banned` + `retry_after_s`; admin revoga | genérico |
| Conta revogada | `401` | limpa sessão, volta ao modo local | "sessão encerrada" |
| Envelope inválido | assinatura/forma | descarta e registra métrica local | nada muda |
| Envelope duplicado | `(key,id)` | ignora | nada muda |
| GPS sem fix | timeout de `GeolocationPort` | mantém última posição, marca stale | "aguardando GPS" |
| S3 indisponível | erro do adapter S3 | proxy `502/503 seed_unavailable`; nativo usa cache | "seed indisponível" |
| Credencial S3 escreve | boot `PutObject`/`DeleteObject` aceito | aborta com `s3_not_read_only`; não sobe | erro de operação |
| Objeto de seed ausente | `404` do S3 | proxy `404`; cliente trata como ausente | estado vazio |
| Store do pod indisponível | erro do adapter DB/Redis | o pod para de servir; os demais peers e o cache continuam | "comunidade indisponível" |
| Fonte externa fora | timeout/5xx do provedor | mantém a última versão válida, marca `stale` e faz backoff | "dados podem estar atrasados" |
| Ingestão inválida | schema/limite/licença | rejeita o lote inteiro, loga e mantém o anterior | nada muda |
| Pod fora | heartbeat/health | rendezvous não o anuncia; os demais peers/cache assumem | "sem novos dados" |
| Chave S3 nativa ausente | config de build | nativo usa cache/PWA proxy; sem escrita | "seed offline" |

Degradação é explícita e tipada. Um domínio nunca devolve zero fabricado, sucesso vazio ou valor
silenciosamente limitado.

## 4. Contrato de comportamento

### 4.1 O que é compartilhado

`spec/` é a **fonte da verdade do comportamento**, não um runtime. Os runtimes do escopo implementam a regra
no próprio domínio e rodam a mesma fixture. Não existe biblioteca de runtime compartilhada.

```text
spec/behavior/requirements.md      o que o produto deve fazer (REQ-*)
spec/behavior/rules.json           registry: escopo, autoridade, binding por runtime
spec/behavior/fixture.schema.json  schema de toda fixture
spec/behavior/tolerance.md         arredondamento e comparação de float
spec/fixtures/{shared,community,client,server}/<rule>/<case>.json
spec/scenarios/*.feature           Gherkin dos fluxos visíveis
spec/tools/{lint,verify}.ts        lint e orquestrador (sem rede, sem dependência de produto)
```

O registry completo, o schema, as tolerâncias e o formato de relatório estão em
[`CONTRACT.md`](CONTRACT.md). Ele é normativo e deve ser lido antes de escrever qualquer regra.

### 4.2 Escopo e autoridade

| Escopo | Quem implementa | Quem **não** implementa |
|---|---|---|
| `shared` | os três clientes | regra de produto que precisa ser idêntica em PWA/Android/iOS |
| `community` | pods comunitários + três clientes | perigo/semáforo/trânsito persistidos e servidos |
| `client` | PWA, Android, iOS | backend não reimplementa |
| `server` | só Rust | auth, nó, rendezvous e sinalização; clientes consomem a API |

Autoridades possíveis: `shared-rule`, `server-rule`, `display-rule`. A linha divisória: **regra de catálogo,
rota e POI é do cliente; perigo/semáforo/trânsito roda nos pods comunitários e nos clientes; regra de
identidade, nó, descoberta e sinalização é do servidor. O servidor não tem API HTTP de feature.**

### 4.3 Regra de adição (obrigatória)

1. Escrever `REQ-<AREA>-<NNN>` em `spec/behavior/requirements.md` (uma frase + portas necessárias).
2. Registrar em `spec/behavior/rules.json` com `scope`, `authority` e `bindings`.
3. Escrever fixtures: um caminho feliz, um caso de borda (ausente/zero/limite) e, quando a regra falha,
   um caso de erro.
4. Adicionar cenário Gherkin se a regra for visível ao motorista.
5. Implementar no domínio TypeScript com teste unitário por fake; rodar `bun run spec:ts` e `spec:lint`.
6. **Parar para aprovação** do pacote spec + domínio (diff + evidência vermelho/verde).
7. Após aprovação, implementar em Kotlin, Swift e (para `shared`/`server`) Rust; adicionar bindings.
8. Ligar a UI: comando em `ui-domain` + método de porta se necessário. A ação de UI é traduzida **uma vez**.
9. Provar paridade: `bun run spec:verify`, anexar `artifacts/spec/verify.json`, andar o checklist da §4.5.

### 4.4 Drift e CI

- **Sem skip silencioso**: runtime que não reporta uma fixture do seu escopo falha o gate.
- **Sem binding ausente**: `spec:lint` confere arquivo e símbolo declarado; stub que lança é `error`.
- **Sem contrabando de escopo**: fixture `server` não pode ter binding de cliente.
- **Sem mutação de fixture no mesmo commit da implementação** sem pacote de aprovação visível ao owner.
- **Determinismo**: `now_ms`, IDs e permissões são entradas; runner que lê relógio/rede é corrigido, não
  repetido.
- **A matriz é a evidência**: `verify.json` + comentário no PR anexados ao relatório de QA.

`bun run spec:verify` roda `spec:lint`, cada runner e mescla os relatórios em `artifacts/spec/verify.json`.
Um hook pré-push roda o mesmo comando; o gate real é o CI.

### 4.5 Paridade e exceções

Checklist obrigatório antes de declarar mudança cross-platform pronta (versão completa em `CONTRACT.md`):

- [ ] Regra registrada com escopo/autoridade corretos; fixtures válidas pelo schema.
- [ ] Todo runtime do escopo reporta `pass`; nenhum `missing`/`error`.
- [ ] Casos incluem borda e, quando aplicável, erro.
- [ ] Dinheiro comparado como inteiro; nenhuma igualdade de float em dinheiro.
- [ ] Floats dentro da tolerância; nenhuma tolerância alargada localmente.
- [ ] Ordenação e desempate iguais (fila, alertas, paradas).
- [ ] `unknown` tem a mesma forma (custo nulo, `price_source: "unknown"`), nunca zero.
- [ ] Mesma validação produz a mesma **chave** de mensagem e o mesmo caminho de campo.
- [ ] Unidades canônicas dentro; conversão de display só na borda.
- [ ] ID do requisito no comentário/teste que implementa.
- [ ] Tela, rótulos e estados vazio/erro/offline/permissão nos três clientes.
- [ ] Chaves i18n em todos os locales; nenhuma cópia literal.
- [ ] Ação de UI mapeia para o mesmo comando de negócio nos três clientes.
- [ ] Android Auto/CarPlay expõem a superfície equivalente ou há exceção registrada.
- [ ] Offline idêntico: ordem da fila, teto de tentativas, faixa de cache.
- [ ] Telemetria e permissões degradam para os mesmos estados documentados.
- [ ] Dia/noite, redução de movimento e mínimos de acessibilidade em todos.
- [ ] Cenário de aceitação re-rodado quando o fluxo dirigido muda.
- [ ] `bun run spec:verify` e gates por runtime verdes, com evidência anexada.
- [ ] Owner aprovou o pacote spec + domínio antes de adapters e UI.

**Exceções de plataforma aceitas** (qualquer outra coisa é drift):

| ID | Plataforma | Restrição real | Diferença permitida | Continua obrigatório |
|---|---|---|---|---|
| `PX-1` | Android Auto | template proíbe overlay de mapa e lista livre | lista de perigos limitada ao template; sem toggle de camada no carro | mesmos alertas, ordem e voz |
| `PX-2` | CarPlay | sem digitação livre em movimento | destino por lista, recentes, salvos ou voz | mesmos resultados e validação |
| `PX-3` | Web | sem localização em background com aba fechada | orientação pausa; sem keep-alive falso | estado "orientação pausada" |
| `PX-4` | Web | reconhecimento de voz varia por browser | `speechAvailable: false` mostra caminho por texto/lista | mesma resolução após o texto |
| `PX-5` | iOS | limites de execução em background | posição pode ficar esparsa | stale marcado, nunca ao vivo |
| `PX-6` | Todos | hardware OBD-II pode faltar | porta reporta `unsupported` | entrada manual de nível sempre disponível |

### 4.6 Protótipo não é runtime (D9)

O protótipo de requirements:

- fica em `prototypes/<work-id>/`, **nunca** entra em `apps/web`;
- não é a quarta implementação do comportamento e não recebe binding no `spec/`;
- valida interação, estados e critérios antes de programar;
- produz testes Playwright que viram o contrato de UI para PWA, Android e iOS.

Se o protótipo revelar mudança de regra, a regra volta ao ciclo spec + fixture + aprovação. O protótipo
nunca vira fonte da verdade.

---

## 5. Features por marco

Os nove marcos são **fatias verticais**, não fases de um desenho grande. Cada um segue o mesmo ciclo de
entrega (§11.2) e a mesma definição de pronto (§12.4).

### 5.1 Marco 1 — Mapa e posição

**Objetivo.** Provar que a árvore nova renderiza o mapa, segue uma posição roteirizada, troca de tema e
persiste as configurações de que os marcos seguintes dependem. **Não** inclui busca, rota ou navegação.

**Pré-requisitos.** Portas + fakes; `PoiProvider` real lendo extract/provider local (D8/D16); Settings com
veículos/unidades/POI; tema auto/dia/noite (D12); visibilidade em mapa e Settings (D11).

#### Features

| ID | Feature | Entrega |
|---|---|---|
| `F1-01` | Mapa fullscreen | mapa preenche o viewport, sem barra de título, respeita safe areas; câmera guarda centro/zoom/bearing; pan, pinça, rotação e reset norte |
| `F1-02` | Marcador do veículo | ícone do veículo ativo, rumo, círculo de precisão; vem de `LocationPort`, nunca de chamada direta ao GPS; interpola entre leituras; sem fix = oculto/cinza |
| `F1-03` | Recentralizar | aparece só após pan; retorna ao veículo e retoma follow; no-op se já seguindo; reduced motion = transição instantânea |
| `F1-04` | Dia/noite | segue pôr do sol local; escolha Auto/Dia/Noite; troca de tokens, não de layout; transição respeita reduced motion |
| `F1-05` | Camadas de POI | registry de categorias (posto, carregador, estacionamento, comida, semáforo, perigo…), toggle por categoria; só camadas ligadas desenham; vazio ≠ erro |
| `F1-06` | Fonte de POI | `PoiProvider` real lê extract/provider local no cliente; fake nos testes; servidor não serve POI |
| `F1-07` | Settings — Geral | idioma (primeiro passo), unidades de distância e consumo, moeda de referência, tema, corredor offline |
| `F1-08` | Settings — Veículos | listar, selecionar ativo, adicionar, editar, remover; Save explícito + validação + toast (D10) |
| `F1-09` | Settings — Mapa e POI | uma linha por categoria com toggle; mesmo estado do sheet do mapa (D11) |
| `F1-10` | Permissão de localização | pré-pergunta explicativa, negação recuperável, "abrir configurações", nunca botão desabilitado sem explicação |
| `F1-11` | Estados degradados | aguardando GPS, offline, camada stale, storage cheio — todos com faixa e timestamp |
| `F1-12` | Acessibilidade base | alvos ≥ 44×44, foco visível, nome acessível, contraste dia/noite, ordem de foco |

#### Comportamento e estados

Máquina de estados do Marco 1 (detalhe em `CONTRACT.md` §7):

```text
BOOT
 ├─ permission granted ─────────────────────────► HOME_READY
 ├─ permission undetermined ─► PERMISSION_EXPLAIN ─► OS_PERMISSION ─grant─► HOME_READY
 │                                                └─deny──► HOME_NO_PERMISSION
 └─ permission denied ───────────────────────────► HOME_NO_PERMISSION ─► PERMISSION_RECOVERY ─► HOME_READY
```

Sobre `HOME_READY` existem **flags ortogonais** (não novas telas): `position` (fresh/stale/none),
`network` (online/offline), `theme` (day/night), `garage` (empty/active), `layers`, `camera`
(following/free). Overlays possíveis: `LAYERS_SHEET`, `VEHICLE_PICKER`, `SETTINGS_SHEET` (painéis
`GENERAL`, `VEHICLES`, `VEHICLE_EDIT`, `POI_VISIBILITY`), `PERMISSION_SHEET`, `CONFIRM`.

Invariantes (valem em todo estado):

1. No máximo **um veículo ativo**, ou nenhum. Remover o ativo escolhe substituto na mesma transação.
2. Frescor de posição é explícito; nada renderiza stale como vivo.
3. O mapa nunca é bloqueado; nenhum overlay remove pan, zoom ou recentralizar.
4. Preferência persiste ao mudar; só formulários (veículo, idioma) têm commit explícito.
5. Unidade é display; valor canônico é armazenado.
6. Camada oculta continua conhecida; religar restaura exatamente o estado anterior.
7. Todo modo degradado é recuperável sem reiniciar.
8. Tema é derivado; `AUTO` resolve no render, `DAY`/`NIGHT` são override.
9. Nenhuma transição depende de toast ou animação terminar.
10. "Voltar" tem significado definido em todo estado; ação destrutiva nunca acontece com um único back.

Estados de tela obrigatórios (todos desenhados, não improvisados): vazio, carregando, erro, offline,
permissão negada, sem GPS, cache stale, storage cheio.

#### Regras e fixtures (escopo `client`, salvo indicado)

| Regra | O que fixa |
|---|---|
| `M1-THEME-001` | escolha dia/noite por hora local, pôr do sol e histerese; override manual |
| `M1-UNITS-001` | conversão de distância canônica para display (km/mi/auto) |
| `M1-UNITS-002` | conversão de consumo para display (L/100 km, L/km, km/L, mi/100 mi) |
| `M1-POI-001` | retornar só POIs de camada habilitada dentro de bbox/zoom |
| `M1-POI-002` | declutter determinístico por zoom, prioridade de camada e id estável |
| `M1-POI-003` | query de POI exige bbox/zoom/limite; vazio devolve cobertura, não ponto fabricado (`client`) |
| `M1-VEHICLE-001` | validar perfil: ≥ 1 fonte, consumo ≥ 0, nível 0–100, capacidades e conectores (`shared`, 3 clientes) |
| `M1-VEHICLE-002` | tanque compartilhado (flex): capacidade do grupo e divisão por uso (`shared`) |
| `M1-CAMERA-001` | recentralizar retoma follow; no-op se já seguindo |
| `M1-LOC-001` | classificação fresh/stale/absent com limiares explícitos |
| `M1-SETTINGS-001` | normalização de settings (corredor 1–50, enums, fallback de idioma) |

#### Critérios de aceite

- [ ] Fixtures de conversão de unidade, visibilidade de POI, decisão dia/noite e validação de veículo passam.
- [ ] Contrato de `PoiProvider` passa no fake **e** no extract local semeado (pequeno).
- [ ] Testes de UI com fake cobrem regra de recentralizar, transição de tema, permissão negada, GPS ausente
      e dado offline cacheado.
- [ ] Demo mock mostra marcador andando em trilha roteirizada, recentralizar aparecendo após pan, dia e
      noite, cada toggle de POI e adicionar/editar/selecionar veículo.
- [ ] Nenhum deploy antes de S1 ser executável (§10).
- [ ] Nenhuma coordenada crua na UI normal.

#### Testes obrigatórios

| Nível | O que |
|---|---|
| Domínio (fake) | tema, unidades, validação de veículo, frescor, declutter, settings |
| Contrato de porta | `PoiProvider` (fake + extract local), `StorageStore`, `GeolocationPort`, `Clock`, `NetworkProbe` |
| `ui-domain` | transições de estado, ordem de efeitos, view models |
| `ui-web` | nomes acessíveis, fluxo de teclado, estados vazio/erro/offline, tema sem mudança de layout |
| Fixtures | `M1-*` nos 3 clientes (e Rust nos `shared`) |
| Manual/demo | protótipo Playwright aprovado (D9) + demo de 3 linhas |

#### Riscos do marco

- Extract local grande demais pode atrasar o esqueleto; mitigar com extract mínimo e contrato antes do
  adapter.
- Declutter pode virar regra de UI; mantê-lo no domínio com fixture.
- Mapa/WebGL pode quebrar em device antigo; detectar e cair para raster atrás da mesma `MapPort`.

---

### 5.2 Marco 2 — Busca

**Objetivo.** Encontrar um destino **por nome**, sem coordenada, com Casa/Trabalho, recentes, favoritos,
categorias e "escolher no mapa".

**Pré-requisitos.** Marco 1 verde; provider de busca no cliente (Nominatim/índice local) atrás de
`PlaceSearchProvider`.

#### Features

| ID | Feature | Entrega |
|---|---|---|
| `F2-01` | Tela de busca | fullscreen, campo com foco automático, limpar, teclado com ação Buscar |
| `F2-02` | Casa e Trabalho | linhas fixas; "Definir" quando vazio; salvar com toast; toque vai direto à prévia |
| `F2-03` | Recentes | últimos 20, deduplicados, swipe para apagar, long-press para favoritar |
| `F2-04` | Favoritos | lista com nome e endereço; editar/remover |
| `F2-05` | Categorias rápidas | chips (posto, comida, café, estacionamento, mercado, farmácia, hospital, hotel, banco, shopping) |
| `F2-06` | Autocomplete | debounce 250 ms, mínimo 2 caracteres, cancela request antigo, ordena por relevância × proximidade × histórico |
| `F2-07` | Escolher no mapa | mapa com mira central e botão Selecionar |
| `F2-08` | Estados | vazio, carregando (skeleton), sem resultado, erro de rede, offline limitado a salvos/recentes |
| `F2-09` | Entrada rica | aceita endereço, nome, CEP, `lat, lng` e Plus Code (coordenada só como entrada explícita de busca, nunca exibida) |

**Fora do Marco 2:** voz (Marco 7), rota (Marco 3), paradas (Marco 4).

#### Regras

| Regra | Escopo | O que fixa |
|---|---|---|
| `M2-SEARCH-001` | `shared` | `q` 2–120, `limit` 1–20, bbox opcional lon-first; ranking relevância × proximidade × histórico; resultado vazio é vazio, nunca lugar fabricado |
| `M2-SEARCH-002` | `shared` | normalização de query (trim, caixa, acentos) e aceitação de coordenada/Plus Code |
| `M2-RECENT-001` | `client` | ordenação por `used_at_ms` desc, dedupe por lugar, poda em 20 |
| `M2-SAVED-001` | `client` | rótulo 1–40, `kind` home/work/custom, ponto válido, soft delete |

#### Critérios de aceite

- [ ] Busca por nome de cidade, rua e posto retorna resultados ordenados e localizados.
- [ ] Casa/Trabalho persistem e aparecem na home; sem cadastro, mostram "Definir".
- [ ] Recentes sobrevivem a restart, deduplicam e podam em 20.
- [ ] Autocomplete cancela resposta obsoleta (teste com resposta atrasada fora de ordem).
- [ ] Nenhum resultado inventado quando o provedor falha; estado de erro com "tentar de novo".
- [ ] Nenhuma coordenada crua exibida no fluxo normal.
- [ ] Playwright do protótipo cobre busca feliz, sem resultado, offline e teclado.

#### Testes

| Nível | O que |
|---|---|
| Domínio | normalização, ranking (fixture), recentes, validação de salvo |
| Contrato | `PlaceSearchProvider` (fake + real), `StorageStore` de `places`/`recents` |
| Provider | `PlaceSearchProvider` (fake + real): ranking, vazio, erro/timeout, sem coordenada |
| UI | foco, teclado, aria, lista, swipe, estados |
| Fixtures | `M2-*` |

---

### 5.3 Marco 3 — Pré-visualização de rota

**Objetivo.** Escolher destino e ver **alternativas com tempo, distância, energia por fonte e custo
aproximado**, com botão Ir e opções de rota reais.

**Pré-requisitos.** Marco 2 verde; `RoutingProvider` no cliente (OSRM/provider licenciado ou local);
catálogo de postos/preços no cliente; elevação local/provider.

#### Features

| ID | Feature | Entrega |
|---|---|---|
| `F3-01` | Cálculo de rota | origem = posição atual, destino, até 3 alternativas, trânsito atual, preferências |
| `F3-02` | Mapa da prévia | câmera enquadra origem+destino com padding (80 topo, 280 base); linhas desenham animadas |
| `F3-03` | Bolhas de tempo | pílula no ponto médio de cada rota; selecionada azul; outras com delta "+4 min" |
| `F3-04` | Cartão inferior | 3 alturas (colapsado/médio/expandido); tempo grande, distância, hora de chegada, lista de alternativas |
| `F3-05` | Seleção de alternativa | tocar linha ou bolha troca seleção em 200 ms sem mover câmera |
| `F3-06` | Opções de rota | evitar pedágio/rodovia/balsa/estrada de terra; recálculo imediato; só oferecer o que o adapter honra |
| `F3-07` | Previsão | uma linha por fonte: quantidade, unidade, preço unitário, custo, `price_source` |
| `F3-08` | Custo e moeda | custo total na moeda de referência via taxa manual; desconhecido quando faltar dado |
| `F3-09` | Mapa offline da rota | opção que cacheia a área de cobertura (bbox + corredor) e informa o tamanho |
| `F3-10` | Ir | inicia navegação (Marco 5); até lá, botão presente e gate explícito |
| `F3-11` | Estados de erro | sem rota, destino distante, sem internet, GPS fraco, parada fora da malha |
| `F3-12` | Sair depois / chegar às | seletor de horário + gráfico de duração por horário; salva viagem planejada |

#### Regras

| Regra | Escopo | O que fixa |
|---|---|---|
| `M3-ROUTE-001` | `shared` | waypoints válidos e normalizados; rota tem distância/duração ≥ 0, bounds e provider |
| `M3-ALT-001` | `client` | rótulos e diferenças de alternativa (mais rápida, mais curta, sem pedágio, delta) |
| `M3-ENERGY-001` | `shared` | energia por perna/fonte com ganho e perda de altitude (road-load + grade) |
| `M3-PRICE-001` | `shared` | posto na rota → média regional → `unknown`; moeda conhecida; nunca zero |
| `M3-FORECAST-001` | `shared` | monta linhas por fonte, conjunto `unknown`, custo total; distância/tempo independentes de preço |
| `M3-CURRENCY-001` | `shared` | conversão para moeda de referência; ausente/stale = desconhecido |
| `M3-COST-001` | `shared` | custo = quantidade × preço em micros, arredondamento único half-away-from-zero |
| `M3-TRAFFIC-001` | `client` | razão trânsito/livre → leve (<1,15), moderado (1,15–1,40), pesado (>1,40) e cor |
| `M3-ETA-001` | `client` | ETA = agora + duração restante (com trânsito) + dwell de paradas futuras |
| `M3-COVERAGE-001` | `shared` | bbox da rota + corredor de 3 km (configurável 1–50) |
| `M3-PLANNED-001` | `client` | validação de "sair às"/"chegar às" e janela de partida |

#### Critérios de aceite

- [ ] Prévia mostra 1–3 alternativas; trocar seleção atualiza cartão sem mover câmera.
- [ ] Previsão tem **uma linha por fonte**; custo desconhecido aparece como "desconhecido", nunca `0`.
- [ ] Preço de posto vence média regional; sem ambos, desconhecido.
- [ ] Moeda estrangeira sem taxa não é convertida a 1,0 nem somada com BRL.
- [ ] Opções só aparecem quando o adapter as honra; "evitar estrada de terra" desabilitada com tooltip.
- [ ] Nenhuma coordenada crua no cabeçalho; origem e destino por nome.
- [ ] Estados de erro cobrem as 5 situações da tabela e oferecem ação.
- [ ] Fixtures de energia/altitude e custo passam nos 3 clientes.

#### Testes

| Nível | O que |
|---|---|
| Domínio | energia com grade, precedência de preço, conversão, arredondamento, ETA, cobertura |
| Contrato | `RoutingProvider`, `StationCatalog`, `RegionPriceCatalog`, `ElevationProvider` |
| Provider | `RoutingProvider`/`StationCatalog`/`ElevationProvider` (fake + real): alternativas, erro, timeout, sem rota fabricada |
| UI | bolhas, sheet 3 alturas, seleção, erro, offline, números tabulares |
| Fixtures | `M3-*`; `FX-*` de energia e câmbio |

---

### 5.4 Marco 4 — Paradas

**Objetivo.** Adicionar, reordenar e remover paradas durante a prévia e durante a viagem, recomputando
pernas sem perder a rota principal.

**Pré-requisitos.** Marco 3 verde; `RouteSession` no domínio do cliente; recálculo por perna.

#### Features

| ID | Feature | Entrega |
|---|---|---|
| `F4-01` | Adicionar parada | busca em modo parada; "ao longo da rota" com desvio em min/km; cartão com Adicionar |
| `F4-02` | Lista ordenada | origem fixa, paradas numeradas na ordem de visita, destino fixo |
| `F4-03` | Reordenar | alça ≡, arrastar com feedback háptico, recálculo ao soltar |
| `F4-04` | Remover | ✕ ou swipe; remover a última parada não cancela a rota |
| `F4-05` | Pernas e totais | total em destaque (tempo, distância, chegada); cada perna calculada separadamente |
| `F4-06` | Dwell | tempo de parada 0/5/10/15/30 min entra no ETA |
| `F4-07` | Otimizar ordem | vizinho mais próximo + 2-opt até 5 pontos; mostra "economiza X min" antes de aplicar |
| `F4-08` | Parada atingida | ~40 m ou parado ≥ 20 s dentro de 100 m; cartão Continuar/Encerrar; auto-continua em 15 s |
| `F4-09` | Inserir durante a viagem | insere após a parada atual, recalcula sem sair da navegação |
| `F4-10` | Limite | máximo de 5 paradas; toast ao atingir |
| `F4-11` | Próximas paradas | até 4 recomendações por distância na categoria do veículo (carga ou combustível), hospedagem, comida e banheiro; a parada planejada é sempre mantida |

#### Regras

| Regra | Escopo | O que fixa |
|---|---|---|
| `M4-STOPS-001` | `shared` | origem/destino fixos; ordem estável; máximo; mover/remover não corrompe índices |
| `M4-STOPS-002` | `client` | adicionar insere após a parada atual e preserva a rota principal |
| `M4-DWELL-001` | `client` | dwell soma no ETA e no total; ETA por perna não antecipa parada futura |
| `M4-OPTIMIZE-001` | `client` | 2-opt determinístico com desempate por id; só até 5 pontos |
| `M4-REACH-001` | `client` | detecta parada atingida e aplica auto-continue de 15 s |

#### Critérios de aceite

- [ ] Adicionar parada recalcula a rota passando por ela e mantém o destino.
- [ ] Reordenar recalcula as pernas afetadas, não a rota inteira a partir do zero.
- [ ] Remover todas as paradas mantém origem→destino.
- [ ] Dwell muda o ETA final; teste com 3 dwells diferentes.
- [ ] Otimização é determinística (mesma entrada → mesma ordem) e mostra a economia antes de aplicar.
- [ ] Parada atingida: 40 m dispara; 20 s parado dentro de 100 m dispara; ignorar continua em 15 s.
- [ ] Limite de 5 com mensagem clara.
- [ ] Inserir durante a navegação não encerra a sessão.

#### Testes

| Nível | O que |
|---|---|
| Domínio | invariantes de ordem, legs, dwell, optimizador, detecção de parada |
| Contrato | `RoutingProvider` para replanejamento; `Clock` para os 15 s |
| UI | arrastar, háptico, lista, cartão de parada, confirmação |
| Fixtures | `M4-*` |
| E2E | fluxo completo da prévia até a inserção em navegação (protótipo) |

### 5.5 Marco 5 — Navegação

**Objetivo.** Dirigir a rota ativa com banner de manobra, faixas, barra de ETA, câmera em direção de
movimento e recálculo ao desviar. É o marco em que **S1 se torna executável**.

**Pré-requisitos.** Marco 4 verde; `RouteSession`; progresso e map-matching no domínio; `AutomationPort`
para o simulador alpha.

#### Features

| ID | Feature | Entrega |
|---|---|---|
| `F5-01` | Banner de manobra | seta 48 dp, distância grande, nome da via, barra de progresso; pulso < 100 m; troca animada |
| `F5-02` | Mini-banner | "Depois: ↰ 1,2 km" quando a próxima manobra está a < 500 m |
| `F5-03` | Faixas e saída | faixas corretas em branco, demais a 40%; placa verde de saída quando houver dado |
| `F5-04` | Barra de ETA | X encerrar protegido, hora de chegada, tempo/distância, próxima parada |
| `F5-05` | Painel expandido | visão geral, compartilhar, adicionar parada, alternativas, evitar trecho, detalhes, som, reportar, encerrar |
| `F5-06` | Câmera | direção para cima com rotação suavizada, pitch 45–60°, veículo a ~35% da base, zoom por velocidade |
| `F5-07` | Linha de rota | azul sobre a frente, trecho percorrido some, trânsito pintado dentro da linha |
| `F5-08` | Seguir e recentralizar | arrastar pausa follow e mostra recentralizar; volta automático em 10 s durante navegação |
| `F5-09` | Progresso | encaixe na polilinha quando erro < 25 m; interpolação a 60 fps; nunca "pula" |
| `F5-10` | Recálculo | desvio > 40 m por > 3 s (ou 60 m de corredor); alvo = próxima parada; cadência 3 min / 3 h (ADR 0006) |
| `F5-11` | Wake lock | mantém tela acesa enquanto navega; libera ao encerrar/chegar |
| `F5-12` | Chegada próxima | a ~300 m banner vira "Destino à direita" com bandeira |

#### Regras

| Regra | Escopo | O que fixa |
|---|---|---|
| `M5-PROGRESS-001` | `shared` | progresso na rota, distância restante, limiar de off-route e map-matching |
| `M5-REROUTE-001` | `shared` | alvo (próxima parada vs. rota principal), cadência 3 min/3 h e bypass manual |
| `M5-MANEUVER-001` | `shared` | escolha da próxima manobra e da instrução (sem texto de UI) |
| `M5-ARRIVE-001` | `shared` | chegada a < 50 m ou parado dentro de 100 m |
| `M5-CAMERA-001` | `client` | zoom por faixa de velocidade (0–20→18, 20–60→17, 60–90→16, >90→15) e aproximação de manobra |
| `M5-ETA-002` | `client` | ETA restante com trânsito e dwell, atualizado a cada 60 s e em evento |

#### Critérios de aceite

- [ ] Banner mostra manobra, distância e via; mini-banner aparece no momento certo.
- [ ] Faixas e placa de saída só aparecem quando há dado; sem dado, nada de placeholder inventado.
- [ ] Câmera acompanha em heading-up sem tremer; pan pausa follow; recentralizar retoma.
- [ ] Desvio de 40 m por 3 s dispara recálculo; antes disso, não.
- [ ] Recálculo para a próxima parada mantém a rota principal para depois.
- [ ] Wake lock é adquirido e liberado nos momentos certos.
- [ ] Fixtures de progresso/off-route/manobra passam; primeira execução de S1 registrada.
- [ ] Trilha roteirizada move o marcador e o progresso sem pular.

#### Testes

| Nível | O que |
|---|---|
| Domínio | progresso, off-route, seleção de manobra, ETA, chegada, cadência |
| Contrato | `MapPort` (camera/overlay), `GeolocationPort`, `AutomationPort`, `Clock`, `WakeLock` |
| `ui-domain` | estado `Navigating`, efeitos de câmera/áudio/wake lock em ordem |
| E2E | S1 com simulador; vídeo mostra a jornada (ver §10.4) |
| Fixtures | `M5-*` |

#### Riscos

- Map-matching ingênuo gera falso off-route; fixture com ruído de GPS.
- Risco P0: o recorder de vídeo pode capturar só a primeira tela; o harness deve filmar a jornada.
- Provedor demo de rota não pode ser apresentado como estrada real (`is_demo`).

---

### 5.6 Marco 6 — Velocímetro e limite

**Objetivo.** Mostrar velocidade e limite com estados de excesso corretos, tolerância configurável e
som/háptico — sem nunca inventar limite.

**Pré-requisitos.** Marco 5 verde; fonte de limite (`maxspeed`) no provider/extract local.

#### Features

| ID | Feature | Entrega |
|---|---|---|
| `F6-01` | Velocímetro | velocidade do GPS com média móvel de 3 leituras, inteiro, 0 abaixo de 3 km/h; fonte tabular |
| `F6-02` | Placa de limite | estilo BR/EU (círculo branco, aro vermelho) ou US; desconhecido = oculta |
| `F6-03` | Estados | normal, atenção (L < v ≤ L+T), excesso (v > L+T), excesso severo (v > L+20), sem limite |
| `F6-04` | Tolerância | 0, 5, 10 km/h ou 10%; padrão 5 km/h |
| `F6-05` | Transições | entra após 2 s acima; sai após 1 s abaixo; carência de 5 s quando o limite cai |
| `F6-06` | Som | bip duplo ~1 kHz; repete a cada 10 s (severo: 3 s); para imediatamente ao voltar |
| `F6-07` | Háptico | uma vibração média ao entrar em excesso |
| `F6-08` | Radar + excesso | cartão de radar também fica vermelho e a voz avisa (com Marco 7) |

#### Regras

| Regra | Escopo | O que fixa |
|---|---|---|
| `M6-SPEED-001` | `shared` | suavização, arredondamento e piso de 3 km/h |
| `M6-SPEED-002` | `shared` | máquina de estados de excesso (2 s/1 s, tolerância, severo) |
| `M6-SPEED-003` | `client` | limite desconhecido nunca fica vermelho nem toca som |
| `M6-SPEED-004` | `shared` | carência de 5 s após redução de limite |

#### Critérios de aceite

- [ ] Tabela de estados implementada e coberta por fixture, incluindo histerese.
- [ ] Limite desconhecido: placa oculta, velocímetro branco, nenhum som.
- [ ] Tolerância 0/5/10/10% muda o ponto de entrada como esperado.
- [ ] Queda de limite não alerta nos primeiros 5 s.
- [ ] Som respeita modo (mudo não toca; só alertas toca).
- [ ] S1 re-rodado.

#### Testes

| Nível | O que |
|---|---|
| Domínio | estados, histerese, unidades mph, sem limite |
| UI | placa, pulso, cor, acessibilidade (não depender só de cor) |
| Áudio | padrão de bip e cancelamento |
| Fixtures | `M6-*` |

---

### 5.7 Marco 7 — Voz e sons

**Objetivo.** Instruções por distância/tempo, sons curtos, modos de som, ducking e busca por voz.

**Pré-requisitos.** Marco 6 verde; `AudioPort`/`SpeechPort`; catálogo de frases localizado.

#### Features

| ID | Feature | Entrega |
|---|---|---|
| `F7-01` | Instruções | gatilho por tempo (~30 s, 12 s, 4 s antes) convertido em distância pela velocidade |
| `F7-02` | Frases | modelos curtos (≤ ~12 palavras) localizados; nome da via no 1º aviso, não no 2º |
| `F7-03` | Fila de fala | uma voz por vez; prioridade recalculando > manobra > radar/perigo > excesso > rota rápida > informativo |
| `F7-04` | Descarte | fala obsoleta (> 5 s e manobra já passou) é descartada |
| `F7-05` | Sons | `go`, `ping`, `ping_up`, `ping_down`, `alert_soft`, `alert_radar`, `reroute`, `route_better`, `stop_reached`, `arrive`, `speeding`, `toggle` |
| `F7-06` | Modos | Normal / Só alertas / Mudo com toast de 1,5 s |
| `F7-07` | Ducking | abaixa música em 70% durante voz/alerta e restaura em 400 ms; sons < 300 ms não abaixam |
| `F7-08` | Busca por voz | overlay com onda, "Pode falar…", transcrição, comandos ("ir para casa", "posto mais próximo") |
| `F7-09` | Disponibilidade | sem reconhecimento, caminho por texto/lista (PX-4) |

#### Regras

| Regra | Escopo | O que fixa |
|---|---|---|
| `M7-VOICE-001` | `shared` | seleção de instrução por tempo/distância e prioridade |
| `M7-VOICE-002` | `shared` | filtragem por modo de som |
| `M7-VOICE-003` | `client` | política de ducking e restauração |
| `M7-VOICE-004` | `shared` | descarte de fala obsoleta |

#### Critérios de aceite

- [ ] Instrução dispara nos 3 pontos esperados para cada faixa de velocidade.
- [ ] Duas falas nunca se sobrepõem; prioridade maior interrompe menor.
- [ ] Mudo silencia voz e sons; Só alertas mantém radar/perigo/excesso.
- [ ] Ducking abaixa e restaura no tempo; som curto não abaixa.
- [ ] Busca por voz resolve "casa", "trabalho" e "posto mais próximo" em pt-BR.
- [ ] Sem `speechAvailable`, o microfone some e o caminho alternativo funciona.
- [ ] S1 re-rodado.

#### Testes

| Nível | O que |
|---|---|
| Domínio | seleção de instrução, prioridade, descarte, modo |
| Contrato | `AudioPort` (uma instrução por vez; mute não perde a fila), `SpeechPort` |
| UI | overlay, transcrição, permissão de microfone |
| Fixtures | `M7-*` |

---

### 5.8 Marco 8 — Perigos e popups

**Objetivo.** Reportar perigos, alertar por proximidade, confirmar "ainda está lá?", priorizar popups e
capturar offline com upload idempotente.

**Pré-requisitos.** Marco 7 verde; sessão + nó; contrato P2P de perigos; fila offline; política de popups.

#### Features

| ID | Feature | Entrega |
|---|---|---|
| `F8-01` | Grade de reporte | 3×3 (trânsito, polícia, acidente, perigo, radar, via fechada, problema no mapa, posto/preço, clima) |
| `F8-02` | Subtipos | segunda grade por categoria (ex.: perigo → objeto, buraco, animal, carro parado, pista escorregadia, semáforo quebrado) |
| `F8-03` | Captura | grava tipo + posição + rumo + hora; fecha com animação; toast "Obrigado!"; desfazer 5 s |
| `F8-04` | Alerta de proximidade | 800 m, cone de 60°, máximo 5, mais próximo primeiro; cartão com distância regressiva |
| `F8-05` | "Ainda está lá?" | ao passar a < 300 m; 6 s; sim/não; voto atualiza confiança |
| `F8-06` | Radar | 500/300/150 m; ícone pisca; cartão fica vermelho se acima do limite |
| `F8-07` | Popups | um por vez, fila por prioridade, nunca cobre banner/velocímetro/limite, no máximo 3 em 30 s |
| `F8-08` | Ação padrão segura | expirar mantém a rota atual; nunca confirma ação destrutiva sozinho |
| `F8-09` | Offline | captura gera `Idempotency-Key` na hora; fila sobe do mais antigo; máx. 5 tentativas; retry/descartar manual |
| `F8-10` | Rota mais rápida | oferta quando economiza ≥ 2 min ou ≥ 5%; expira mantendo a rota |
| `F8-11` | Trânsito pesado | entrada em trecho vermelho à frente com "+X min" e "ver alternativas" |

#### Taxonomia de reporte na v0.0.1

O domínio só representa o que o contrato P2P consegue criar de forma idempotente. A grade da UI mapeia para
estes tipos:

| Item da grade | Tipo de domínio | Observação |
|---|---|---|
| Polícia (visível/escondida/do outro lado) | `police` | subtipo é atributo de UI; o tipo enviado é `police` |
| Acidente (leve/grave/do outro lado) | `accident` | — |
| Perigo: objeto, buraco, animal, carro parado, pista escorregadia, semáforo quebrado | `pothole`, `animal`, `stopped_vehicle`, `hazard` | os subtipos mapeiam para o tipo mais próximo |
| Radar (fixo/móvel/lombada/sinal vermelho) | `speed_camera` | alerta e ícone de câmera |
| Via fechada | `road_closure` | — |
| Obra | `construction` | — |
| Alagamento, detritos | `flooding`, `debris` | — |
| Trânsito (moderado/pesado/parado) | **não cria `Hazard`** | trânsito é `TrafficIncident` do provedor; reporte de trânsito fica **fora da v0.0.1** |
| Problema no mapa, posto/preço, chuva/clima | **fora da v0.0.1** | a UI mostra o item desabilitado com explicação; não finge sucesso |

Essa tabela é a fonte da verdade da taxonomia. Um item não suportado aparece desabilitado, com motivo — nunca
cria um registro genérico que o peer não sabe interpretar.

#### Regras

| Regra | Escopo | O que fixa |
|---|---|---|
| `M8-HAZARD-001` | `community` | TTL por tipo (tabela em `DATA_MODEL.md`) |
| `M8-HAZARD-002` | `community` | duplicata: mesmo tipo, ≤ 50 m, ativo, criado há ≤ 10 min → vira confirmação |
| `M8-HAZARD-003` | `community` | confiança e remoção (desempate e limites) |
| `M8-ALERT-001` | `shared` | geometria do alerta, look-ahead, cone, máximo 5, ordem |
| `M8-QUEUE-001` | `shared` | ordenação por `captured_at_ms`, desempate por id, tentativas, teto, retry manual |
| `M8-IDEMPOTENCY-001` | `community` | mesmo envelope (`key,id`) não cria segundo perigo nem soma confirmação |
| `M8-VOTE-001` | `community` | confirmar/negar atualiza contadores e confiança |
| `M8-POPUP-001` | `client` | prioridade, fila, expiração, ação padrão e teto de 3/30 s |
| `M8-STILL-001` | `client` | gatilho de passagem e janela de 6 s |
| `M8-RADAR-001` | `client` | distâncias de aviso e acoplamento com excesso |
| `M8-FASTER-001` | `client` | limiar de oferta e ação padrão ao expirar |
| `M8-REPORT-001` | `shared` | validação do reporte (tipo, ponto, rumo, hora, tamanho de nota) |

#### Critérios de aceite

- [ ] Reporte online publica envelope assinado; peers recebem; offline enfileira e publica depois, sem duplicar.
- [ ] Replay do mesmo envelope (`key,id`) é ignorado e não conta confirmação.
- [ ] Duplicata a ≤ 50 m em 10 min vira confirmação; a 60 m cria novo.
- [ ] Alerta respeita 800 m/60°/5 e ordena por distância.
- [ ] Popups nunca cobrem banner/velocímetro/limite; prioridade maior interrompe menor.
- [ ] "Ainda está lá?" aparece ao passar e expira em 6 s sem votar.
- [ ] Radar avisa em 3 distâncias e fica vermelho quando em excesso.
- [ ] Rota mais rápida expira mantendo a rota; aceitar redesenha e atualiza ETA.
- [ ] Fila para após 5 falhas e oferece retry/descartar.
- [ ] S1 re-rodado.

#### Testes

| Nível | O que |
|---|---|
| Domínio | TTL, dedupe, confiança, cone, fila, popups |
| Contrato | `HazardSource`, `StorageStore` de fila, `P2PTransport` com erros/assinatura |
| P2P | envelope assinado, dedupe `(key,id)`, rate, peer offline, conexão direta |
| UI | grade, subtipos, toast/undo, banner de alerta, popup |
| Fixtures | `M8-*`, incluindo erro e replay |
| E2E | dois dispositivos: reporte em A, alerta em B (alpha/beta conforme §10) |

---

### 5.9 Marco 9 — Chegada, compartilhar, viagens planejadas e Settings

**Objetivo.** Encerrar a navegação com dignidade, compartilhar ETA, planejar saída e consolidar Settings —
fechando o pacote de validação do owner.

**Pré-requisitos.** Marcos 1–8 verdes; notificações; deep link/URL de compartilhamento.

#### Features

| ID | Feature | Entrega |
|---|---|---|
| `F9-01` | Chegada | banner "Você chegou!", bandeira animada, cartão Concluir / Procurar estacionamento / Compartilhar |
| `F9-02` | Retorno | concluir volta ao mapa, norte para cima, zoom 16, estado `HOME` |
| `F9-03` | Resumo | 3 linhas: tempo, distância, velocidade média/máxima |
| `F9-04` | Compartilhar ETA | link/texto com destino e ETA ao vivo |
| `F9-05` | Viagens planejadas | "sair às" / "chegar às"; lista; notificação "hora de sair" |
| `F9-06` | Settings expandido | som, tolerância, corredor offline, privacidade, diagnóstico avançado |
| `F9-07` | Encerrar | confirmação destrutiva, sem timeout, exige toque |
| `F9-08` | Pacote do owner | evidência de demo nos 3 clientes + S1 aprovado + checklist de 1.0.0 |

#### Regras

| Regra | Escopo | O que fixa |
|---|---|---|
| `M9-ARRIVAL-001` | `client` | transição para `Arrived` e encerramento limpo |
| `M9-SHARE-001` | `client` | conteúdo e validade do link de ETA |
| `M9-PLANNED-002` | `client` | antecedência da notificação = duração atualizada + margem (padrão 10 min) |
| `M9-SUMMARY-001` | `client` | métricas do resumo e arredondamento |

#### Critérios de aceite

- [ ] Chegada muda o banner, mostra cartão e encerra sem deixar timers/wake lock.
- [ ] Compartilhar gera link válido com ETA; abrir o link mostra o destino e a chegada.
- [ ] Viagem planejada salva, aparece na lista e notifica no horário.
- [ ] Settings expandido persiste tudo; diagnóstico só em superfície explícita.
- [ ] Encerrar exige confirmação; back uma vez não encerra.
- [ ] Demo end-to-end nos 3 clientes gravada; S1 aprovado pelo owner.

#### Testes

| Nível | O que |
|---|---|
| Domínio | chegada, resumo, janela de partida |
| Contrato | `NavigationPort`, `AudioPort`, `NotificationPort` |
| UI | cartão de chegada, share sheet, settings |
| Fixtures | `M9-*` |
| E2E | demo cross-client + S1 |

---

### 5.10 Marcos e dependências

```text
M1 Mapa/posição
 └─► M2 Busca
      └─► M3 Prévia + previsão
           └─► M4 Paradas
                └─► M5 Navegação  ◄── S1 executável
                     ├─► M6 Velocidade/limite
                     ├─► M7 Voz/sons
                     └─► M8 Perigos/popups
                          └─► M9 Chegada/share/planejadas/Settings ◄── 1.0
```

Dependências técnicas transversais: providers no cliente (M1–M3), auth/sinalização/ICE (M8), fila P2P
(M8), notificações (M9). Um marco pode ter partes adiantadas, mas **não pode ser declarado pronto** antes do anterior.

## 6. Features transversais

Estas capacidades atravessam marcos e **não podem ser tratadas como "depois"**. Cada uma tem regra,
fixture e testes próprios.

### 6.1 Veículos

**Modelo.** Um perfil tem `id`, `name` (1–40), `carriers` (1–4 fontes únicas), `connectors`, `mass_kg`
(100 < x ≤ 40.000), `drag_area_m2` (0,2 < x ≤ 3,0), `icon` (car/truck/bus/motorcycle), `colour` (token,
não hex cru), `toll_category`, timestamps.

**Fonte de energia (`carrier`).** `source` (electric, gasoline, ethanol, diesel, cng), `capacity`,
`level`, `consumption_per_100km` (0 < x < 100), `tank_group` opcional. `kind`
(electric/combustion/hybrid) é **derivado**, nunca armazenado.

**Regras.**
- Energia é calculada por fonte e **nunca somada entre fontes**.
- Tanque compartilhado (flex): a capacidade é do grupo; a divisão por fonte é por uso.
- Telemetria define `level = percent × capacity / 100`, arredondado na resolução canônica.
- Validação roda no cliente antes de persistir/publicar; inválido retorna `Validation`, nunca valor
  limitado silenciosamente. O servidor não grava perfil de veículo.
- Um veículo ativo por sessão; remover o ativo escolhe substituto na mesma transação.
- Formulário: modelo escolhido permanece visível, nome editável, glifos SVG gratuitos, nível por fonte,
  rótulos distinguem consumo de nível atual. Save explícito (D10).

**Catálogo de referência.** JSON com `id`, `make`, `model`, `year`, `kind`, `battery_kwh`, `wh_per_km`,
`l_per_100km`, `tank_l`, `mass_kg`, `cda`, `connectors`, nota de proveniência ("figuras de referência").
Dados de referência não são promessa de consumo real.

**Fixtures.** `M1-VEHICLE-001`, `M1-VEHICLE-002`, `X-TELEMETRY-001`.

### 6.2 Unidades e dinheiro

| Quantidade | Canônico | Wire | Display (só cliente) |
|---|---|---|---|
| Posição | graus WGS84 | `lat`, `lon` (7 casas) | nome/endereço |
| Distância | metro (`f64`) | `distance_m` (0,1 m) | km/mi/auto |
| Duração | segundo (`f64`) | `duration_s` (0,1 s) | min/h |
| Velocidade | m/s (`f64`) | `speed_mps` | km/h, mph |
| Energia elétrica | kWh (`f64`, 0,001) | `kwh` | kWh, Wh |
| Combustível | litro (`f64`, 0,01) | `l` | L, gal |
| GNV | kg (`f64`, 0,01) | `kg` | kg |
| Consumo | por 100 km (`f64`) | `per_100km` | L/100 km, L/km, km/L, mi/100 mi |
| Dinheiro | unidade menor inteira (`i64`) | `amount_minor` | moeda local |
| Preço unitário | micros da unidade maior (`i64`) | `unit_price_micros` | moeda por kWh/L/kg |
| Câmbio | unidades destino por 1 origem × 1e6 | `rate_micros` | razão |
| Confiança | pontos-base 0–10000 | `confidence_bp` | — |
| Tempo | ms desde epoch UTC (`i64`) | `*_ms` | local |
| Moeda | ISO 4217 maiúsculo | `currency` | símbolo/locale |

**Regras de dinheiro.**
- `Money = { amount_minor: i64, currency }`. Sem float; sem soma entre moedas.
- Preço unitário em micros para representar BRL 0,679/kWh exatamente.
- Custo = `round_half_away(quantity × price_micros / (1e6 × minor_per_major))`, com multiplicação inteira
  antes da divisão.
- Câmbio = `round_half_away(amount_minor × rate_micros / 1e6)`.
- Só o domínio arredonda. Adapter passa; componente formata e **nunca re-arredonda para storage**.
- Moedas de referência alpha: BRL + USD, EUR, GBP, ARS, CLP, PYG, UYU, BOB, PEN, COP. Adicionar código é
  dado, não código.
- Taxa ausente/velha = custo desconhecido. Custo convertido zero é defeito.

**Unidades de display.** Distância (auto, km, mi) e consumo (L/100 km, L/km, km/L) em Settings; o mesmo
conjunto em Android e iOS. Conversão só na borda.

### 6.3 Offline e sincronização

1. Todo reporte recebe `id` de envelope e chave de assinatura **na captura**, antes de qualquer rede; nunca
   são regerados no retry.
2. Pendentes publicam do mais antigo para o mais novo; sucesso sai da fila; falha incrementa `attempts`;
   após `MAX_UPLOAD_ATTEMPTS = 5` para o retry automático e a UI oferece retry/descartar.
3. Antes de uma rota, o cliente cacheia a cobertura (bbox da rota + corredor de 3 km, configurável 1–50)
   mais o último snapshot P2P recebido, e mostra o timestamp. Tiles/catálogos vêm do cache P2P ou do seed
   S3 versionado; o manifesto valida `sha256`/assinatura antes do uso.
4. Toda tela offline diz que está mostrando dado cacheado; stale nunca é apresentado como vivo.
5. Janelas de frescor: perigos 60 s, trânsito 120 s, tiles até evicção.
6. Nenhuma escrita some em silêncio: o que não alcança um peer fica na fila ou marcado como pendente.
7. Storage expõe `fetched_at_ms`; cache sem timestamp é inválido.
8. Soft delete em dado do usuário (`deleted_at_ms`), purga após 30 dias; item de fila é hard delete em
   sucesso/descarte. O servidor não tem cache de feature para limpar.

#### 6.3.1 Gerenciador offline (R13)

A biblioteca de downloads mostra, por pack:

| Campo | Regra |
|---|---|
| Nome/área | rótulo legível (rota, região), nunca coordenada |
| Descrição | o que está incluído: mapa, perigos, trânsito |
| Tamanho | bytes baixados e total; progresso visível |
| Último uso | timestamp local |
| Dependências | o que o pack cobre e quais rotas/recursos dependem dele |
| Status | planned, downloading, ready, stale, failed |
| Total | soma de bytes de todos os packs e quota disponível |

Regras:

- Remover exige confirmação que nomeia o que será perdido e as rotas afetadas.
- Pack nunca é removido em silêncio por falta de espaço; o app avisa e oferece escolha.
- Offline "stale" aparece com a idade e a ação de atualizar.
- Estados vazio, carregando, erro e offline são desenhados.
- O mesmo conjunto de campos e rótulos nos três clientes (apps entram junto com a paridade, §11.4).
- O gerenciador lê de `StoragePort`/`CoverageRegion`; a regra de cobertura é `M3-COVERAGE-001`.

### 6.4 Localização e GPS

- `GeolocationPort` entrega fix com `lat`, `lon`, `accuracy`, `heading`, `speed`, `altitude`, `atMs`.
- Frescor: `fresh` dentro da janela, `stale` depois, `absent` sem fix. A janela é regra com fixture
  (`M1-LOC-001`), não constante de componente.
- Sem permissão: explicação acionável + recuperação; sem fix: faixa "aguardando GPS"; posição nunca é
  inventada.
- Precisão é desenhada como círculo; sem precisão informada, círculo ausente (não zero).
- Dead reckoning do Waze é opcional; se implementado, é estado explícito e expira (≤ 30 s).
- Coordenada só aparece em superfície explícita de debug/simulador — nunca no fluxo normal (P0).

### 6.5 Localização (i18n) e acessibilidade

**Idiomas alpha:** pt-BR (referência de produto), en (referência de catálogo), es, fr, de, nl, ru, zh.
O idioma inicial segue o sistema/browser com fallback para inglês; a escolha é a **primeira ação** de um
novo motorista, antes do onboarding de veículo.

**Seletor:** mostra só bandeira; o menu mostra bandeira + endônimo + nome no idioma atual.

**Regras.**
- Toda string de interface vive no catálogo da plataforma (`en.json`, `pt-BR.json`, …); chave semântica
  (`route.preview.go`, `hazard.alert.pothole`). Chave faltante falha `bun run lint`.
- Números, durações, distâncias e dinheiro usam `Intl` com locale e time zone explícitos; `toLocaleString()`
  nu é proibido.
- Texto nunca é comparado em fixture; compara-se chave e código.

**Acessibilidade mínima.**

- Alvo ≥ 44×44 CSS px, com 56 dp recomendado em navegação.
- Nome acessível em todo elemento interativo; foco visível; ordem de foco coerente.
- Contraste ≥ 4,5:1 para texto e ≥ 3:1 para elemento semântico sobre o mapa.
- Cor nunca é o único código (categoria de POI e estado de excesso usam forma/pulso/rótulo).
- `prefers-reduced-motion`: pulsos e loops viram mudança estática; transições instantâneas.
- `aria-live` só para alerta relevante à direção.
- O mapa nunca bloqueia leitor de tela: controles têm equivalentes acessíveis.

**Atenção do motorista.**

- Uma ação primária por superfície, dentro da zona alcançável com uma mão.
- Nenhuma digitação em movimento: o caminho é voz ou lista de recentes/salvos.
- Se o motorista tentar digitar acima de ~15 km/h, perguntar "Você é o passageiro?" com
  **[Sou passageiro]** / **[Cancelar]**; só depois liberar o teclado. A resposta vale para a sessão.
- Ação destrutiva sempre exige confirmação e nunca acontece com um único back.
- Nenhum popup cobre banner de manobra, velocímetro ou placa de limite.

### 6.6 Áudio, voz e hápticos

- Dois canais lógicos: **voz** (TTS) e **efeitos** (sons curtos), com volume próprio.
- Modos: Normal, Só alertas, Mudo (toast de 1,5 s ao trocar).
- Uma fala por vez; prioridade: recalculando > manobra iminente > radar/perigo > excesso > rota rápida >
  informativo. Fala em andamento só é interrompida por prioridade maior; fala velha é descartada.
- Frases curtas (≤ ~12 palavras), pt-BR, velocidade 1,0–1,1×.
- Gatilhos por tempo (~30 s, 12 s, 4 s), convertidos em distância pela velocidade atual.
- Ducking: música −70% durante voz/alerta; restaura em 400 ms; sons < 300 ms não abaixam.
- Hápticos: manobra iminente, excesso (80 ms), radar (2 pulsos), reporte (1 toque), arrastar parada
  (tique), chegada (padrão ascendente). Desligável em Settings.
- Sons são gerados (Web Audio ou WAV mono 44,1 kHz, ≤ 600 ms, pico −3 dB); não copiar assets de terceiros.

### 6.7 Telemetria OBD-II

- `TelemetryPort` entrega amostra (`speed`, `level_percent`, `rpm`, `voltage`, `atMs`, `source`).
- Só o último sample é mantido em memória; o nível atual do veículo é persistido; **sem histórico de
  localização** e **nada de telemetria sai do device na v0.0.1**.
- Amostra inválida é rejeitada com erro tipado e **não** muta o último valor válido.
- Bluetooth pode faltar (PX-6): entrada manual de nível sempre disponível.
- Parsing ELM327/PID é regra compartilhada com fixture; PIDs de SoC específicos são dado do perfil.
- OBD-II informa energia e rastreio; **não** é ferramenta de oficina nem console de frota.

### 6.8 Configuração local e experimentos

Não há flags nem KV no servidor. O servidor só conhece conta, sessão, nó e sinalização.

- **Feature flags** são build-time (variável de build) ou locais por device; não dependem de rede e não
  são usadas para autorização.
- **KV pessoal** é storage local (IndexedDB/DataStore/arquivos), atrás de `StoragePort`, com quota local
  definida no adapter. Não há sync de KV na v0.0.1.
- Configuração que precisa variar por conta (ex.: idioma, unidades) vive no device; se um dia precisar de
  sync, entra como envelope P2P assinado, não como endpoint de KV.
- Painel/admin de flags sai da v0.0.1. O admin do servidor cobre só abuso/revogação.

### 6.9 P2P (transporte principal)

Decisão: D14 + D15 + D17 + D19 + D20 + D24 + ADR 0002. O servidor é seed de rede/rendezvous, origem S3
estática e **pods comunitários independentes**; dados e seed cacheado viajam em data channels WebRTC.

- **Descoberta:** `GET /v1/rendezvous` por `cell` geohash 5–6 e `topic` (`hazard`, `traffic`, `signal`,
  `route`, `seed`); resposta só com `peer_ref`, chave pública, capacidades e TTL. Sem conta, `node_id` ou
  coordenada; o IP aparece no ICE da conexão direta.
- **Sinalização SDP:** WebSocket self-hosted encaminha offer/answer e candidatos; não guarda payload, não faz fila offline, não retransmite. Cloudflare não participa.
- **Transporte:** WebRTC data channels; um canal por tópico; DTLS; SDP self-hosted, ICE com `host`/`srflx`/`relay` Cloudflare e preferência IPv6.
- **Autenticidade:** envelope JSON canônico assinado com Ed25519; o receptor verifica contra a chave do
  `peer_ref` recebida na sinalização; assinatura inválida é descartada.
- **Anonimato de conta:** `peer_ref` e chave pública rotacionam por época (10 min) e por célula; peers
  nunca veem conta, e-mail, nome ou `node_id`. Em conexão direta veem o IP; em TURN veem o relay. Só nó
  autenticado entra no rendezvous/sinalização; não há lista anônima de peers.
- **Pods comunitários:** `hazard`, `traffic` e `traffic_signal` são peers `seed: true` always-on; cada pod
  cobre todas as `cell` do seu `topic`, valida, deduplica e persiste no próprio store. São apenas mais nós: clientes
  pedem `snapshot`/`delta` a qualquer peer elegível, sem líder ou prioridade. Sem o seu store, o pod para de
  servir e os clientes continuam no P2P/cache; não há réplica entre pods.
- **Ingestão externa:** cada pod baixa/valida a fonte, grava no próprio DB ou S3 + índice e publica
  `delta`/`snapshot` via WebRTC; falha preserva a versão anterior e marca `stale`.
- **Sem peers e sem BE:** o cliente usa dado local/cacheado; o servidor não tem API HTTP de feature.
- **Seed P2P estático:** objetos de seed (tiles, catálogo, assets) são content-addressed (`sha256`), transferidos
  em chunks de 16 KiB, verificados contra manifesto assinado e cacheados; o cliente tenta peers antes do
  S3 e cai para o S3 após 2 falhas/timeout de 2 s. Servir fora de Wi-Fi é opt-in.
- **Nativos:** WebRTC (não libp2p); mesma descoberta/sinalização.
- **Abuso:** rate limit, bloqueio local por peer e `POST /v1/abuse` com hash de evidência. `peer_ref`
  inválido repetido sofre backoff exponencial e ban de IP por 24 h; sem moderação central de conteúdo.
- **Limites conhecidos:** Sybil/análise de tráfego; reputação é local e não global.

### 6.10 Trânsito, sinais e pedágios

**Trânsito (v0.0.1, exibição).** `TrafficIncident` com `kind` (jam, accident, construction,
road_closure, hazard, weather), `severity` 1–3, `delay_s`, timestamps, `source`. O snapshot chega por
P2P (`traffic.snapshot`) e é persistido pelo pod `traffic`; provider local também pode alimentar.
Expirado nunca é retornado.
`source` viaja no envelope/payload para atribuição/licença. Trânsito classificado por razão
`duracao_com_transito / duracao_livre` (`M3-TRAFFIC-001`).

**Sinais.** `SignalCatalog` (ponto/URL/timing) no Postgres e `SignalState` (cor atual) no Redis do pod
`traffic_signal`; próximos semáforos e status dentro de corredor (ex.: 80 m) quando houver dado; sem dado, nada.

**Pedágios (fora da v0.0.1, ADR 0005).** `TollPlaza` com tabela por categoria de veículo e moeda do país;
base própria editável, sincronização P2P assinada, adapters pagos opcionais. Custo de pedágio desconhecido
é `unknown`, nunca zero.

### 6.11 Android Auto e CarPlay

Superfícies de primeira classe, não espelho. O contrato de comportamento é o mesmo; o template nativo
manda no layout.

- Navegação: banner de manobra, próxima manobra, ETA, alerta e voz.
- Destino: lista, recentes, salvos ou voz (sem digitação livre em CarPlay, PX-2).
- Perigos: lista limitada ao template (PX-1), mesma ordem e mesmos alertas.
- Sem toggle de camada no carro; Settings é no telefone.
- Entitlements: CarPlay Maps exige aprovação Apple e provisioning correspondente; Play automotive tem
  revisão própria.
- Teste: template scriptado via `CarSurfacePort` fake + checklist manual em device quando disponível.

### 6.12 Simulador (alpha)

`AutomationPort` com `mode` (real/simulated), `scenarioId`, `simulatedSpeedKmh`, `simulatedNowMs`,
`isPaused`, `isFastForwardAvailable`. Ações: avançar tempo, definir velocidade, pausar/retomar, rodar,
resetar.

- "Avançar +1 h" **para** em parada, destino ou controle de trânsito (ADR 0007).
- Ao parar numa parada, velocidade = 0.
- Simulador só aparece em alpha; **nunca** em beta/produção.
- É a base do harness de aceitação; o vídeo precisa mostrar a jornada, não só a tela de planejamento.
- Sem aceleração/frenagem modeladas na v1; documentar como limitação.

### 6.13 Segurança e privacidade (v0.0.1)

- **Conta só no servidor.** OIDC Google/Apple/Microsoft; `account_id` opaco; sem e-mail, nome ou foto.
  O servidor é o único que liga conta ↔ nó.
- **Sem identidade de conta no peer.** `peer_ref` rotativo + chave de sessão; nenhum identificador de
  conta, e-mail, nome, provedor ou `node_id` no wire P2P. O IP é visível por design na conexão direta.
- **SDP self-hosted + ICE Cloudflare.** Offer/answer e candidatos ficam no `signal` próprio; Cloudflare só
  STUN/TURN. IPv6 primeiro, IPv4 e TURN como fallback; se o TURN falhar, resta o cache local.
- **Acesso autenticado.** Só nó com sessão vê `peer_ref`/IP de peers; o rendezvous não devolve IP; o IP
  aparece no ICE da conexão. Visitante não enumera peers.
- **Defesa de enumeração.** `peer_ref` inválido (formato/época/célula/inexistente): backoff 1,2,4,8,16 s;
  5 violações em 10 min → `403 ip_banned` por 24 h, chave `HMAC(IP_HASH_SECRET, ip)`, revogável no admin.
  Peer válido offline é `peer_unavailable` e não conta para ban.
- Dado pessoal no dispositivo: settings, veículo, fila, salvos, amostras de telemetria. Rótulo digitado é
  dado do usuário e fica local.
- Sem histórico de localização do motorista; cada pod guarda o **ponto do evento comunitário** (perigo/semáforo/trânsito) e a `cell` grosseira, com TTL.
- Cada pod guarda o seu tópico e o envelope assinado no próprio store; rota privada, telemetria, settings e fila não vão ao BE. Logs sem payload, SDP, token, e-mail ou IP completo.
- Retenção: conta/sessão/nó enquanto ativos; IP por 24 h para rate limit/abuso; depois agregado.
- Exclusão: `DELETE /v1/auth/account` apaga conta, sessões, nós e chave pública; relatos comunitários não são ligados à conta e seguem o TTL.
- Retenção comunitária: perigo 30 min–7 dias, semáforo 10 min (estado) e 24 h (histórico curto), trânsito 5–60 min; job de expiração no pod.
- Segredos só em ambiente; provedor sem credencial fica desabilitado, não degradado em silêncio.
- Limites conhecidos: servidor confiável para disponibilidade, mapping conta↔nó e dados comunitários; não decifra DTLS. Sybil, timing e análise de tráfego continuam possíveis e são documentados.

---

## 7. Modelo de dados

O detalhe normativo está em [`DATA_MODEL.md`](DATA_MODEL.md). Resumo das entidades:

| Entidade | Papel | Autoridade |
|---|---|---|
| `Account` / `Session` | identidade OIDC e sessão do servidor | servidor |
| `SeedDataset` / `SeedObject` | objeto estático publicado em S3 (tiles, catálogo, assets) e manifesto | S3 read-only (pipeline) |
| `SeedCacheEntry` | objeto verificado no cache local e peers que o anunciam | cliente (local) |
| `InterestRegion` | célula/tópico que o motorista acompanha | cliente (local) |
| `Node` / `PeerRef` | instância online, identificador efêmero e chave de sessão | servidor (privado) |
| `IceServer` | STUN/TURN Cloudflare com credencial efêmera e URLs IPv6/IPv4 | broker do servidor |
| `CommunityNode` | pod WebRTC always-on de `hazard`/`traffic`/`traffic_signal`, com store próprio | servidor |
| `P2PEnvelope` | mensagem assinada entre peers | peer (autor) / receptor |
| `Source` | provedor externo, licença, URL, intervalo e último sucesso | pod que ingere |
| `IngestRun` | fonte, início/fim, status, contagens, erro | pod que ingere |
| `ObjectIndex` | `dataset`, `key`, `sha256`, `bytes`, `version`, `bbox/cell`, `source`, `license`, `fetched_at`, `expires_at` | Postgres do serviço `seed` |
| `Vehicle` / `EnergyCarrier` | perfil de planejamento, fontes, consumo, nível, conectores | cliente (local-first) |
| `Station` / `StationPrice` | posto e preço por unidade/moeda | cliente (provedor local) |
| `Place` / `SavedPlace` | resultado de busca; Casa/Trabalho/favorito | cliente (provedor local) / cliente (salvo) |
| `Route` / `Step` | geometria, pernas, manobras, distância, duração | cliente (provedor local) |
| `RouteSession` / `Stop` | rota principal + ativa, paradas ordenadas, alternativas | cliente |
| `Hazard` / `HazardVote` | perigo comunitário, votos e confiança | Postgres do pod `hazard` + autor assinado |
| `SignalCatalog` | ponto/URL/timing do semáforo | Postgres do pod `traffic_signal` |
| `SignalState` | cor atual, fonte, confiança e validade | Redis do pod `traffic_signal` (TTL 10 min) |
| `TrafficIncident` | incidente com severidade, atraso e expiração | store do pod `traffic` + autor assinado |
| `OfflineReport` | fila local de publicação P2P | cliente |
| `TripForecast` / `EnergyEstimate` | previsão por fonte, custo, `unknown` | cliente |
| `CoverageRegion` / `CacheEntry` | área offline e cache com timestamp | cliente |
| `TelemetrySample` | última amostra OBD-II | cliente (memória) |
| `FeatureFlag` / `KvEntry` | configuração local de build/device | cliente |
| `Settings` | idioma, unidades, moeda, corredor, tema, visibilidade | cliente (local-first) |

Princípios: domínio define a forma; unidade canônica dentro e display fora; ausente é estado; sem mistura
de unidade/moeda; aritmética determinística; local-first onde o dado é do motorista; o servidor guarda identidade, nó, sinalização e **dados
comunitários** (perigo/semáforo/trânsito) nos stores dos pods; alpha descartável.

---

## 8. API

O contrato detalhado está em [`API.md`](API.md). Superfície v0.0.1 (gateway `:8080`):

| Método | Caminho | Papel |
|---|---|---|
| GET | `/health` | status + versão (público) |
| GET | `/v1/auth/providers` | provedores OIDC habilitados (público) |
| POST | `/v1/auth/start` | inicia login (PKCE/state) |
| GET | `/v1/auth/callback/{provider}` | callback OIDC → `login_code` |
| POST | `/v1/auth/exchange` | troca `login_code` por sessão |
| GET | `/v1/auth/session` | conta, expiração e `csrf_token` |
| POST | `/v1/auth/refresh` | rotaciona a sessão |
| POST | `/v1/auth/logout` | revoga sessão e nós |
| DELETE | `/v1/auth/account` | apaga conta e metadados |
| POST | `/v1/nodes` | registra nó de usuário ou serviço (seed), `peer_ref` e chave |
| PATCH | `/v1/nodes/{node_id}` | atualiza `cell`/capacidades |
| POST | `/v1/nodes/{node_id}/heartbeat` | renova TTL e época |
| DELETE | `/v1/nodes/{node_id}` | encerra o nó |
| GET | `/v1/rendezvous` | peers da célula por `cell` + `topic` |
| WS | `/v1/signal` | SDP self-hosted + candidatos ICE |
| POST | `/v1/turn` | credenciais STUN/TURN Cloudflare |
| POST | `/v1/abuse` | reporta peer por `peer_ref` + hash |
| GET/HEAD | `/v1/seed/{dataset}/{key}` | proxy público read-only dos datasets S3 estáticos (PWA) |

Os pods comunitários não expõem rota HTTP: entram no rendezvous como `kind=seed`, `seed: true`, cada um
com sua capacidade, e servem `snapshot`/`delta` por data channel. A ingestão de fontes externas é job
interno; não há endpoint HTTP de feature para disparar ou ler lote.

Regras gerais: JSON; erro `{"error": "...", "code": "...", "request_id": "..."}` (o `code` é aditivo);
sessão OIDC obrigatória fora de `/health`, `/auth/providers` e `/v1/seed/*`; escrita por cookie exige CSRF; `peer_ref`
rotativo e `node_id` nunca vão a peers; STUN/TURN Cloudflare; sem API HTTP de feature; os pods comunitários
cada pod guarda o seu tópico e serve via P2P; payload efêmero de rota/telemetria não vai ao BE;
ausência é estado (`404`/`410`/`peer_unavailable`), não erro genérico; 400 validação, 401 sessão, 403
permissão, 409 conflito, 409 `peer_unreachable` (NAT/firewall), 429 rate limit, 502 provedor.

---

## 9. Estratégia de testes

### 9.1 Pirâmide

| Nível | Onde | Usa | Prova |
|---|---|---|---|
| Unitário de domínio | `*/domain/**/*_test.*` | fakes | a regra, bordas e erros |
| Contrato de porta | `domain/ports/contract` + `adapters/tests` | fake **e** adapter real | o adapter cumpre a porta |
| `ui-domain` | `packages/ui-domain/**/*.test.ts` (e equivalentes) | UI ports fake | transições, view models, ordem de efeitos |
| Serviço HTTP | `backend/crates/services/**` com `oneshot` | fakes de domínio, sem listener | mapeamento HTTP, DTO, status |
| Fixtures compartilhadas | runners dos runtimes do escopo | JSON de `spec/` | acordo entre runtimes |
| Componente/UI | `ui-web/**/*.test.tsx`, testes nativos | view model renderizado | aria, teclado, estados |
| E2E | PWA + Playwright | browser real | protótipo e S1 |
| Aceitação | harness + containers | imagens reais | a jornada inteira (S1) |

**Regra de ouro:** nenhum teste de UI prova uma regra; nenhuma regra é provada por teste de UI. Quando a
regra importa, existe teste de domínio **e** fixture.

### 9.2 Testes de domínio

Receita:

1. Monte o use case com fakes.
2. Arranje o estado do fake explicitamente (sem defaults que escondem o caso).
3. Execute.
4. Verifique o valor retornado **e** as chamadas registradas (ordem e argumentos), porque ordenação faz
   parte do contrato.
5. Um teste por modo de falha documentado na porta.

Proibido em teste unitário: ler relógio de parede, dormir/depender de timing, abrir socket/banco/env, usar
aleatório sem seed, afirmar sobre ordem de `HashMap`, alargar tolerância para o float passar.

Cobertura mínima por use case: caminho feliz + cada borda (ausente, zero, limite) + cada erro tipado.
Foco especial nas cinco famílias historicamente propensas a drift: energia com altitude, compatibilidade de
carregador, precedência de preço, TTL/dedupe/alerta de perigo e parsing OBD-II.

### 9.3 Contract tests

Uma função genérica por porta, escrita uma vez, chamada duas vezes:

```rust
#[test]
fn sqlite_vehicle_repository_satisfies_the_contract() {
    vehicle_repository_contract(|| SqliteVehicleRepository::new_in_memory());
}
```

O contrato declara unidades, nulabilidade, ordenação e falha. Exemplos de asserção:

| Porta | Asserção |
|---|---|
| `StorageStore` | write→read round-trip; erro de quota tipado, não `throw` genérico |
| `GeolocationPort` | fix tem todos os campos com unidade; negação é estado, não exceção |
| `MapPort` | visibilidade por camada sobrevive a mudança de câmera |
| `PoiSourcePort` | query devolve só camada habilitada; cache stale marcado com timestamp |
| `AudioPort` | uma instrução por vez; mute suprime sem perder a fila |
| `AutomationPort` | fast-forward para em parada/destino/controle |
| `TelemetryPort` | amostra inválida rejeitada e não muta o último valor |
| `CarSurfacePort` | template não excede `maxListItems`; banner não bloqueia |
| `ApiTransport` | erro HTTP vira `DomainError` tipado, sem vazar `fetch` |

### 9.4 Fixtures compartilhadas

Formato (detalhe em `CONTRACT.md`):

```json
{
  "fixture_id": "FX-HAZ-004-cone-60deg-in-range",
  "requirement": "REQ-HZ-004",
  "rule": "EvaluateHazardAlerts",
  "scope": "shared",
  "authority": "shared-rule",
  "input": { "driver": { "point": { "lat": -4.16, "lon": -38.10 }, "heading_deg": 90, "speed_mps": 13.0 },
             "hazards": [ { "id": "h1", "kind": "pothole", "point": { "lat": -4.16, "lon": -38.098 }, "confidence_bp": 6000 } ],
             "now_ms": 1730000000000 },
  "expected": { "alerts": [ { "hazard_id": "h1", "distance_m": 222.4, "bearing_deg": 90.0, "eta_s": 17.1 } ] },
  "tolerance": { "distance_m": 0.5, "eta_s": 0.5, "bearing_deg": 0.2 },
  "unordered": ["alerts"],
  "notes": "h2 atrás do cone não alerta."
}
```

**Tolerâncias máximas:** distância 0,5 m; duração 0,5 s; velocidade 0,05 m/s; bearing 0,2°; energia
0,001 kWh; combustível 0,01 L/kg; dinheiro e preço **exatos** (inteiros). Alargar tolerância dentro de um
teste é defeito, não correção.

**Proibições:** fixture que lê relógio/rede/locale/aleatório; secret, dado pessoal ou coordenada privada;
comparar texto formatado; renumerar caso existente.

### 9.5 Testes de UI e `ui-domain`

- `ui-domain`: máquina de estados, view model puro, ordem de efeitos, guards e mensagens de erro por chave.
- `ui-web`/nativo: nome acessível, foco, teclado, alvos, estados vazio/carregando/erro/offline/permissão.
- Snapshot asserta **estrutura e acessibilidade**, nunca pixel; mudança de token não quebra a suíte.
- Teste de componente não calcula regra: recebe view model pronto.
- Playwright do protótipo (D9) vira o contrato de UI e é reutilizado pelo QA.

### 9.6 Testes de serviço HTTP

- `tower::ServiceExt::oneshot` com fakes de domínio, sem listener; cada pod usa repositório fake, sem Postgres/Redis real.
- Cobrir: status, shape do DTO, `code` de erro, headers (`Idempotency-Key`, `X-Node-Id`, CSRF), rate
  limit, callback OIDC (state/nonce/PKCE), expiração de nó, rendezvous e sinalização.
- **Privacidade:** asserção explícita de que rendezvous/WS não devolvem `account_id`, `node_id`, e-mail,
  IP ou coordenada; `signal` não é logado com payload.
- **Seed S3 estático:** boot com credencial que escreve falha `s3_not_read_only`; proxy aceita só
  `GET`/`HEAD`, range e allowlist de dataset; nenhum verbo de escrita; sem perigo/trânsito.
- **Stores independentes:** nenhum pod lê o store do outro; semáforo catálogo no Postgres e estado no Redis;
  sem réplica/failover; pod fora → cache P2P.
- **Ingestão externa:** fonte válida grava DB/S3 + índice; lote inválido é rejeitado inteiro; falha preserva
  a versão anterior e marca `stale`; `source`/`license` viajam com o dado.
- **Pods comunitários:** envelope válido grava; assinatura inválida e duplicata `(key,id)` são rejeitadas;
  TTL remove; `snapshot`/`delta` refletem o DB; sem peers o nó responde; DB fora → `community_unavailable`.
- **Regiões:** o cliente calcula células; nenhum endpoint recebe lista de interesses.
- **Seed P2P:** `announce`/`want`/`chunk`/`done`, chunk 16 KiB, verificação `sha256` e fallback S3.
- **Abuso de `peer_ref`:** inválido não encaminha; backoff 1,2,4,8,16 s; 5/10 min → `ip_banned` 24 h;
  válido offline é `peer_unavailable`; ban por HMAC do IP, revogável.
- **SDP/ICE:** SDP só no `signal` self-hosted; Cloudflare só STUN/TURN; IPv6-first com fallback IPv4;
  credencial Cloudflare com TTL/cache/rate limit e `503 turn_unavailable`; nenhum relay próprio.
- Gateway: preserva método/path/query/status, remove hop-by-hop, recomputa `Host`/`Content-Length`, 502 em
  erro de transporte, 404 em path desconhecido, CORS/Origin só na borda.

### 9.7 E2E e aceitação

- **Protótipo (D9):** cada feature tem protótipo PWA descartável + Playwright, aprovado antes de programar.
- **S1:** simulador dirige a rota real; vídeo + `.log` + `.txt` + `report.json` devem retratar a mesma
  execução. Só S1 habilitado até aprovação.
- **Cross-client:** demo manual/roteirizada nos 3 clientes para cada marco; evidência no pacote.
- **Dois dispositivos:** reporte em A e alerta em B (alpha/beta), quando a infraestrutura permitir.
- **Flaky:** teste que depende de tempo real é corrigido com relógio fake, não repetido.

### 9.8 Acessibilidade

Checklist automatizado + manual por marco:

- [ ] Todo controle tem nome acessível e papel correto.
- [ ] Alvos ≥ 44×44; espaçamento não sobrepõe alvos.
- [ ] Foco visível e ordem lógica; armadilha de foco inexistente.
- [ ] Contraste de texto e de elemento semântico conforme tokens.
- [ ] Cor não é o único canal (categoria, excesso, alerta).
- [ ] Reduced motion respeitado em todas as animações/loops.
- [ ] Leitor de tela anuncia alerta relevante sem interromper demais.
- [ ] Zoom de texto sem quebra de layout nas telas críticas.

### 9.9 Orçamentos de performance

| Item | Meta alpha | Observação |
|---|---|---|
| Map frames | 60 fps em device médio; 30 fps no resto | loops limitados à tela ativa |
| Interação | feedback < 100 ms | toque → mudança visível |
| Cold start PWA | < 2,5 s em 4G médio | bundle + cache |
| Previsão (cliente) | p95 ≤ 100 ms após a rota | §3.2 |
| Rota (provider) | p95 ≤ 1,5 s com provider saudável | depende do provider |
| Perigos P2P | p95 ≤ 150 ms do cache local | índice local por bbox/tipo |
| Gateway | disponibilidade 99,5% alpha; 99,9% alvo 1.0 | medida, não alegada |
| Bateria | sem loop de animação fora da tela ativa | reduzir a 30 fps fora do velocímetro |

### 9.10 Dados e proibições em teste

- Sem dado real de usuário, localização privada, token ou PII.
- Coordenadas de teste são públicas e documentadas; usar as mesmas em todas as fixtures.
- Fixtures são pequenas: 2–8 casos por regra, um comportamento por arquivo.
- Relatórios de aceitação podem conter coordenadas de rota pública; logs de produto não.
- Nenhum teste depende de ordem de `HashMap`/dicionário.

### 9.11 Matriz de cobertura por feature

| Área | Domínio | Contrato | Fixtures | UI | E2E/S1 |
|---|---|---|---|---|---|
| Tema, unidades, settings | ✅ | — | ✅ | ✅ | demo |
| Veículo | ✅ | ✅ storage | ✅ | ✅ | demo |
| POI/layers | ✅ | ✅ `PoiSource` | ✅ | ✅ | demo |
| Busca/salvos/recentes | ✅ | ✅ search/storage | ✅ | ✅ | demo |
| Rota/alternativas | ✅ | ✅ routing | ✅ | ✅ | S1 |
| Previsão/energia/preço | ✅ | ✅ catálogos | ✅ | ✅ | S1 |
| Paradas/route session | ✅ | ✅ routing | ✅ | ✅ | M1/M4 |
| Navegação/recálculo | ✅ | ✅ map/geo/clock | ✅ | ✅ | S1 |
| Velocidade/limite | ✅ | ✅ clock | ✅ | ✅ | S1 |
| Voz/sons | ✅ | ✅ audio/speech | ✅ | ✅ | S1 |
| Perigos/fila/popups | ✅ | ✅ hazard/storage | ✅ | ✅ | S1 + 2 devices |
| Chegada/share/planejadas | ✅ | ✅ nav/notify | ✅ | ✅ | demo |
| OBD-II | ✅ | ✅ telemetry | ✅ | ✅ | device/manual |
| Flags/KV | ✅ | ✅ storage local | ✅ | ✅ | local |
| P2P (auth/nó/sinalização) | ✅ | ✅ WebRTC direto | ✅ | ✅ | M8 |
| Pedágios | adiado | adiado | adiado | adiado | adiado |

### 9.12 Gates de CI

```text
job lint          cargo fmt --check · clippy -D warnings · bun run lint · spec:lint
job test-rust     cargo test --workspace
job test-ts       bun test
job test-native   ./gradlew :domain:test · swift test
job spec          os runtimes do escopo → artifacts/spec/<runtime>.json
job spec-gate     bun run spec:verify --reports-only  (falha em fail/missing/error)
job build-web     bun run build
job e2e           Playwright do protótipo; S1 antes de deploy
job a11y          axe/checagens de aria + contratos de componente
```

### 9.13 Comandos de qualidade

```bash
# Backend
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# PWA (Bun)
bun install --frozen-lockfile
bun run lint
bun test
bun run build

# Contrato compartilhado
bun run spec:lint
bun run spec:verify

# Aceitação (antes de qualquer push/deploy)
bun run acceptance -- --scenario S1
```

---

## 10. Aceitação e evidências

### 10.1 S1 — única habilitada

| Item | Definição |
|---|---|
| Rota | Praia das Fontes → Morro Branco, Beberibe-CE, mesmo país |
| Veículo | `car-mg4` (elétrico), bateria cheia, sem paradas |
| Extensão de referência | ~2,6 km |
| Prova | vídeo **da jornada**, `.log`, `.txt` e `report.json` coerentes |
| Gate | nenhum push/deploy sem S1 verde |

S1 prova rota, previsão de energia e execução dirigida, incluindo comparação de GPS e velocidade.
Limite histórico a não repetir: vídeo mostrando só a tela de planejamento. **Aceitação exige que os quatro
artefatos contem a mesma execução.**

### 10.2 Escada de cenários

| ID | Cenário | Complexidade | O que prova |
|---|---|---|---|
| **S1** | Praia das Fontes → Morro Branco, MG4 cheio, sem parada | simples | rota, energia, execução, GPS/velocidade |
| S2 | mesmo corredor, uma parada de carga | simples | planejamento de carga e ETA com dwell |
| S3 | carro a combustão, tanque cheio, sem parada | simples | energia em litros e consumo |
| S4 | carro flex, checagem de consumo e preço | simples | tanque compartilhado, preço por fonte |
| M1 | uma parada planejada | médio | inserção/ordenação de parada |
| M2 | praça de pedágio na rota | médio | pedágio e custo adicional |
| M3 | rota transfronteiriça com troca de moeda | médio | moeda por país, sem somar moedas |
| M4 | bateria baixa + conector específico | médio | compatibilidade e plano de carga |
| L1 | Umuarama → Parati → Niterói, elétrico + flex, dois carros | grande | múltiplos veículos e paradas |
| L2 | múltiplas paradas, perigos, pedágios e moedas | grande | integração completa |

S2–S4, M1–M4 e L1–L2 estão **planejados e desabilitados**. Só entram depois que o owner aprovar S1, um por
vez. As rotas e veículos de S2–L2 ainda têm detalhes a definir; quando definidos, entram aqui e no harness
antes de rodar.

### 10.3 Artefatos e `report.json`

Por execução, em `artifacts/<CENARIO>/` (arquivos achatados por carro):

```text
artifacts/S1/car-mg4.webm      vídeo da jornada
artifacts/S1/car-mg4.log       log estruturado (JSONL)
artifacts/S1/car-mg4.txt       transcrição legível (texto)
artifacts/S1/report.json       comparação GPS/velocidade e resultado
artifacts/last-run/            execução anterior (apenas uma)
```

Schema mínimo do relatório (chaves estáveis; adicionar é permitido, renomear não):

```json
{
  "scenario": "S1",
  "run_id": "uuid",
  "started_at_ms": 1730000000000,
  "finished_at_ms": 1730000120000,
  "ok": true,
  "provider": "simulator",
  "cars": [
    {
      "car": "car-mg4",
      "vehicle_profile_id": "mg4-urban-luxury",
      "route_km": 2.6,
      "progress_km": 2.6,
      "avg_deviation_m": 4.2,
      "max_deviation_m": 5.0,
      "off_route_samples": 0,
      "planned_duration_s": 104.0,
      "simulated_duration_s": 104.0,
      "avg_speed_kmh": 90.0,
      "stopped_s": 0,
      "stops": [],
      "controls_seen": 0,
      "artifacts": {
        "video": "S1/car-mg4.webm",
        "log": "S1/car-mg4.log",
        "text": "S1/car-mg4.txt"
      }
    }
  ]
}
```

Critérios de aprovação do relatório:

- `ok: true` **somente** se vídeo, log, texto e números contarem a mesma história.
- `off_route_samples` e desvio máximo dentro do tolerado; qualquer amostra off-route precisa explicação.
- `simulated_duration_s` comparável a `planned_duration_s`; divergência grande é investigada, não escondida.
- `progress_km` ≈ `route_km` ao final.
- Vídeo cobre planejamento **e** execução (progresso, velocidade, comparação de GPS) ou um dashboard de
  teste alimentado pelo controlador.

### 10.4 Regras do harness

- Um comando roda um cenário e produz os quatro artefatos.
- Antes de novo run, move o anterior para `artifacts/last-run/`; mantém **apenas um**.
- Carros são `car-mg4` e `car-kwid`; o container do carro só sobe quando o cenário precisa.
- O harness tem portas próprias: `SimulatorPort`, `RecorderPort`, `MetricsPort` — testável sem Docker.
- Falha do harness sai non-zero e não publica relatório `ok: true`.
- Golden schema do relatório + um relatório de falha vivem em `spec/fixtures/` como fixture do harness.
- Nunca habilitar S2–L2 no mesmo change que declara S1 pronto.

### 10.5 Aprovação do owner

O owner aprova a evidência S1 antes de habilitar qualquer outro cenário. O pacote de aprovação contém:
vídeo, `.log`, `.txt`, `report.json`, diff do harness e confirmação de que os runtimes do escopo concordam. A aprovação
é registrada em `docs/approvals/<id>.md` com o token exato `approved`.

---

## 11. Plano de entrega

### 11.1 Fases de infraestrutura

| ID | Fase | Conteúdo do marco | Infra necessária |
|---|---|---|---|
| `PH-1` | Esqueleto | Marco 1 | local: Bun + Rust workspaces, `spec/`, auth/directory/signaling/turn local (ICE Cloudflare stub), pods hazard/traffic/traffic_signal + stores próprios + ingestão fake, seed S3 read-only + índice + proxy, providers no cliente, tiles dev. Sem OSRM/Nominatim no servidor. |
| `PH-2` | Busca e prévia | Marcos 2–3 | providers de busca/rota no cliente (fake + real) + fixtures; nenhum serviço `search`/`routing` no backend. |
| `PH-3` | Paradas e navegação | Marcos 4–5 | primeiro deploy real: alpha, TLS, ingress, PWA hosting, gateway + auth + directory + signaling + turn + hazard + traffic + traffic_signal + seed, stores por pod, health probe, logs, dashboard. |
| `PH-4` | Velocidade, voz, perigos | Marcos 6–8 | P2P hardening: rate limits, STUN/TURN/NAT, pods comunitários, TTL/vacuum, abuso, job de aceitação S1/S2, alerta de 5xx. |
| `PH-5` | Chegada e settings | Marco 9 | buckets de objeto (tiles/packs), backup + primeiro restore drill, beta, TLS beta, builds nativos. |
| `PH-6` | Offline maps | PMTiles/route packs em 3 clientes | pipeline de tiles, CDN com CORS/Range, versionamento, orçamento de egress, UX de download. |
| `PH-7` | 1.0 | validação do owner | produção, dados persistentes, **primeira migração**, alertas/on-call, drill com RPO/RTO medidos, revisão de capacidade/custo. |

Gates: nenhum deploy antes de QA + S1 + `approved`; nenhum histórico/dump no git; nenhum dado/custo de
produção antes de PH-7; status `implemented` só com evidência.

### 11.2 Ciclo de entrega de um marco

1. **Spec:** requisitos, regras e fixtures (`spec/`), aprovados pelo owner.
2. **Protótipo:** requirements cria PWA descartável + Playwright; owner aprova o comportamento (D9).
3. **Contratos:** portas com doc comment + fakes + contract tests.
4. **Domínio:** use cases em TS (primeiro), testes verdes.
5. **Servidor:** auth, nó, rendezvous, sinalização, TURN Cloudflare, pods comunitários com stores próprios e
   ingestão de fontes externas com testes
   de contrato/serviço — só quando o marco toca o servidor; nenhuma API HTTP de feature.
6. **Nativo:** Kotlin e Swift implementam as mesmas fixtures.
7. **UI:** PWA, Android, iOS; estados completos; a11y.
8. **Demo:** gravação de 3 linhas + evidência; QA assina.
9. **Aceitação:** S1 verde quando o marco afeta fluxo dirigido.
10. **Aprovação e commit:** pacote coerente, owner faz stage, token `approved`.

### 11.3 Bootstrap do branch novo

O branch novo começa **vazio de código** e com este plano. Ordem recomendada:

```bash
# 1. Criar o branch sem histórico anterior
git switch --orphan rebuild/0.0.1
git rm -r --cached . 2>/dev/null || true

# 2. Copiar o plano para a raiz do repositório
cp -R /caminho/para/plan ./plan
git add plan
git commit -m "docs(plan): add unified SPECs for the 0.0.1 rebuild"

# 3. Criar a estrutura mínima
mkdir -p backend/crates packages apps/web native/android native/ios spec/{behavior,fixtures,scenarios,tools} docs/approvals
```

Sequência de construção:

1. `backend/` (workspace Rust) com auth, directory, signaling, turn, hazard, traffic, traffic_signal,
   ingest e seed (S3 + índice) + stores por pod + `spec/` com as fixtures do Marco 1.
2. `packages/domain` (TS), `packages/adapters-fake`, `packages/ui-domain`, `packages/ui-web`, `apps/web`;
   transporte P2P WebRTC atrás de porta, com fake e contract test.
3. `native/android/domain` e `native/ios/Domain` com o mesmo runner de fixtures e WebRTC nativo.
4. `backend/crates/{domain,adapters,services,app}` para auth, nó, rendezvous, sinalização e comunidade —
   **sem** regra de feature de rota/POI/telemetria.
5. Marco 1 completo: mapa, marcador, recentralizar, dia/noite, POI, Settings.
6. Login + nó + rendezvous + pods comunitários antes de qualquer feature comunitária (Marco 8).
7. Só então a escada S1.

Regra de ouro do bootstrap: **spec e domínio antes de adapter e UI; fixture antes de implementação.**

### 11.4 Backlog priorizado

**P0 — bloqueia validação ou correção**

1. Vídeo S1 cobre só a primeira página → recorder/orquestrador deve filmar a jornada.
2. Latitude/longitude cruas na UI normal → remover; tudo por nome; coordenada só em debug/simulador.
3. S1 precisa de aprovação do owner antes de habilitar qualquer outro cenário.
4. Moeda correta na previsão → converter pela `currency` retornada ou marcar desconhecido; nunca somar.
5. Preço de combustível ainda regional → importar `fuel:*`/preço por posto com moeda; posto antes da média.

**P1 — escopo v0.0.1**

- Escada S2, S3, S4, M1, M2, M3, M4, L1, L2 (uma por vez, após S1).
- Opções de rota "evitar rodovia/pedágio/balsa" honradas pelo adapter; "evitar estrada de terra"
  desabilitada até existir dataset de superfície.
- Estado de combustível por fonte no HUD e em todo planejamento; flex compartilha um tanque.
- Unidades configuradas aplicadas a todo rótulo e apresentação de API.
- Largura de corredor configurada; "mapa offline da rota" ligado a PMTiles/route pack real.
- Busca durante a viagem (voz/toque, ordenação por desvio, sem obstruir mapa).
- PMTiles/route packs: geração, download progressivo, janela móvel, limites, CDN.
- Tiles/packs vêm de objeto versionado (S3-compatível) com cache-busting, nunca de um mirror fixo.
- Importar pedágios reais e preços editáveis; troca P2P assinada.
- P2P: WebRTC nos três clientes, envelopes Ed25519, STUN/TURN Cloudflare, sem fallback de conteúdo no backend.
- Validar o provedor de objeto escolhido (ex.: S3/MEGA S4) quanto a CORS, Range e CDN para mapas.
- Backup/restore e evidência de agendamento do importer no alpha.
- Paridade Android/iOS de todo fluxo do Marco 1–9: idioma primeiro, seletor por bandeira, planner
  compacto por nome, paradas, opções, settings em abas, veículo, moeda/unidades, cartão de previsão,
  badge de conexão, remoção de coordenadas, estados de carregamento/vazio/erro.
- Android Auto/CarPlay com superfícies equivalentes de rota/voz.
- Builds/testes Android/iOS no gate regular + teste de paridade cross-client.
- Artefatos de loja (APK/AAB, archive iOS), tag de imagem, rollout e releases assinados.
- Política de privacidade/metadados de loja e validação final de 0.0.1.

**P2 — depois**

- Tracker/telemetria em aba de viagem dedicada (PWA/Android/iOS).
- Foto/URL de veículo → ícone gerado por LLM, mantendo a foto local por padrão.
- Expandir catálogo de veículos e dados de modelo.
- Painéis de analytics/KPI adicionais e ferramentas de admin.

### 11.5 Riscos

| Risco | Impacto | Mitigação |
|---|---|---|
| Provider de feature no cliente (chave/limite) | atrasa o esqueleto ou quebra offline | extract/provider mínimo, contrato antes do adapter, chave restrita |
| Chave S3 nativa extraída | leitura indevida de seed | chave read-only, bucket policy, rotação por plataforma, rate limit |
| Boot probe S3 inconclusivo | servidor sobe com escrita | probe `PutObject`/`DeleteObject` obrigatório; abortar em dúvida |
| P2P de seed sobrecarregar upload/rede | consumo de dados do motorista | cache local, limites de upload, opt-in fora de Wi-Fi e medição de bytes |
| Objeto de seed envenenado | dado inválido | `sha256` + manifesto assinado; descartar e cair no S3 |
| Drift entre clientes/servidor | produto inconsistente | fixtures + `spec:verify` no CI + paridade obrigatória |
| Map-matching/GPS ruidoso | falso off-route | fixture com ruído; histerese; E2E com trilha realista |
| Provedor de rota demo confundido com real | confiança quebrada | `is_demo` no payload e aviso na UI |
| Vídeo de aceitação fraco | validação sem prova | harness com dashboard; gate que compara artefatos |
| Custo de tiles/egress | surpresa financeira | CDN, orçamento, packs pequenos, cache |
| Complexidade nativa (Auto/CarPlay) | atraso de paridade | exceções PX documentadas; portas e fakes |
| Migração adiada virar dívida | dor no 1.0 | fingerprints e recriação alpha explícitos; plano de migração só no PH-7 |
| Dados de preço esparsos | custo desconhecido demais | importar por posto; média regional como fallback honesto |
| NAT/firewall bloquear P2P | conexão direta falha | TURN Cloudflare como fallback; se falhar, cache local/seed S3 |
| TURN Cloudflare indisponível | conexão relay falha | direto IPv6/IPv4 continua; cache local; alerta e retry |
| IPv6 quebrado no cliente/rede | ICE falha ou cai para IPv4 | detecção, fallback IPv4 e métrica por família |
| Fonte externa muda schema/limite | ingestão falha ou corrompe | validação por schema, rejeição do lote inteiro, última versão válida |
| Ingestão escrever no S3 errado | dado inconsistente | credencial de escrita separada, prefixo/dataset allowlist e índice transacional |
| Store de um pod crescer/ficar lento | perda de atualidade naquele tópico | TTL/vacuum, índices, volume/backup do pod e alerta de tamanho |
| Pod cair e seus dados ficarem indisponíveis | região sem aquele tópico | sem réplica por design; cache P2P cobre e o pod recupera do volume ao voltar |
| Localização comunitária no DB | privacidade | só ponto do evento, `reporter_ref`, TTL; sem histórico do motorista |
| Banimento por IP afetar NAT compartilhado | usuários legítimos bloqueados | contador por IP + conta, janela curta, revisão/revogação admin e métrica de falso positivo |
| Falso positivo de `peer_ref` inválido | ban indevido | peer válido offline é `peer_unavailable`; só formato/época/célula/inexistente conta; revisão admin |

### 11.6 Critérios de 1.0.0

- S1 aprovado e S2–L2 executados conforme a escada acordada.
- Fluxos completos nos 3 clientes, com Android Auto e CarPlay nas superfícies equivalentes.
- Offline real: cobertura, fila, timestamps e limites.
- Previsão honesta: custo conhecido quando há dado; `unknown` quando não há.
- Gates verdes: fmt, clippy, testes, lint, build, `spec:verify`, a11y e performance.
- Pacote de evidência do owner revisado.
- Plano de migração versionada aprovado (primeira migração permitida).

---

## 12. Como trabalhar

### 12.1 Papéis e skills

Papéis em `.agents/skills/`: `pekwaab-context` (ler primeiro), `pekwaab-architect`,
`pekwaab-project-manager`, `pekwaab-requirements`, `pekwaab-programmer`, `pekwaab-qa`, `pekwaab-devops`,
`pekwaab-waze-domain`, `pekwaab-legacy-analyst`. Referências curadas: clean architecture, TDD, Playwright,
Rust, frontend design, UX heuristics, system design, documentação.

### 12.2 Gate de aprovação (inegociável)

Um agente **nunca** roda `git add`, `git commit` ou `git push` antes de o owner:

1. revisar o pacote com todos os caminhos listados;
2. fazer o stage manualmente;
3. escrever exatamente **`approved`**.

`ok`, `lgtm`, joinha ou silêncio **não** são aprovação. Toda aprovação é registrada em
`docs/approvals/<id>.md` com data, pacote, comandos e o token.

### 12.3 Branches e worktrees

- Trabalho em `feat/`, `fix/`, `docs/` ou `chore/`; **nunca** direto em `main`.
- Uma feature por worktree em `.worktrees/`.
- O branch novo deste plano: `rebuild/0.0.1` (órfão) ou o nome que o owner definir.
- Commit message em inglês, escopo curto, corpo com o porquê.

### 12.4 Definição de pronto (DoD)

Um item só está pronto quando **todos** valem:

- [ ] Requisito/regra registrados; fixture criada ou atualizada.
- [ ] Domínio implementado com testes de fake; bordas e erros cobertos.
- [ ] Contract test da porta passa no fake **e** no adapter real.
- [ ] Fixtures passam em todos os runtimes do escopo (`spec:verify`).
- [ ] UI implementada nos três clientes (ou exceção `PX`/TODO registrado).
- [ ] Estados vazio/carregando/erro/offline/permissão desenhados e testados.
- [ ] Strings nos catálogos; nenhuma cópia literal; chaves presentes em todos os locales.
- [ ] Acessibilidade verificada (alvos, nome, foco, contraste, reduced motion).
- [ ] Sem regra em componente/hook/handler/SQL/manifesto.
- [ ] Sem `any`, sem `unwrap` em biblioteca, sem `Date`/`Math.random`/`fetch` fora de adapter.
- [ ] Logs sem coordenada/token/texto de usuário; telemetria sem histórico.
- [ ] Gates: fmt, clippy, testes, lint, build, spec, a11y.
- [ ] S1 verde quando o fluxo dirigido mudou.
- [ ] Demo de 3 linhas gravada e QA assinou.
- [ ] Pacote de aprovação preparado; owner aprovou com `approved`.

### 12.5 Idioma e estilo

- Documentos, identificadores, comentários, commits e revisão em **inglês**; este plano e a comunicação com
  o owner em **português do Brasil**.
- Texto de interface só em catálogo, com chave semântica.
- Termos de domínio são de negócio (`PlanTrip`, `SelectDestination`, `SetVehicle`), nunca de UI
  (`click`, `openModal`).
- Use "driver", não "user"; "trip" para a jornada e "route" para o caminho; "stop" só para waypoint
  intermediário; "energy" como supertipo e "fuel" só para líquidos/GNV.
- Escreva `unknown` quando o dado falta; nunca zero, vazio ou offline.
- Toda quantia de dinheiro vem com moeda.

### 12.6 Board e status

Status: `proposed` → `design-approved` → `prototype` → `prototype-approved` → `implementation` →
`tests-green` → `qa-passed` → `deployed`. Estados laterais: `blocked`, `rejected`, `failed`,
`rolled-back`. Só trabalho aprovado passa de `design-approved`; o board é do project manager.

---

## 13. Apêndices

### 13.A Requisitos de produto (R1–R47)

| ID | Requisito (resumo) | Onde vive no plano |
|---|---|---|
| R1 | Servidor Rust mínimo (auth/directory/signaling/turn + pods comunitários) com stores próprios | §3 |
| R2 | Frontend web (TS) com rastreio GPS do browser | §5.1 |
| R3 | App Android nativo com Android Auto e voz | §5, §6.11 |
| R4 | App iPhone com CarPlay | §5, §6.11 |
| R5 | Suporte a OBD-II Bluetooth | §6.7 |
| R6 | Altimetria no consumo de combustível/bateria | §5.3 |
| R7 | Regra spec-first e build para recém-chegados | §12, §11.3 |
| R8 | Fontes de ícone gratuitas | §6.5, `DESIGN_TOKENS.md` |
| R9 | Versão 0.0.1 até o owner validar como v1 | §11.6 |
| R10 | Identificadores e documentação em inglês | §12.5 |
| R11 | Ambiente alpha pós-push | §11.1 |
| R12 | Experimentos locais/build-time (sem flags no servidor) | §6.8 |
| R13 | Gerenciador offline: descrição, tamanho, último uso, dependências, aviso, total | §6.3, PH-6 |
| R14 | HTTPS para os quatro domínios | PH-3/PH-5 |
| R15 | Próximas paradas estilo Sygic (máx. 4, por distância, toque insere sem limpar rota) | §5.4 |
| R16 | Alerta de perigo por proximidade com aviso falado | §5.8, §6.6 |
| R17 | KV pessoal local com quotas (sem servidor) | §6.8 |
| R18 | Persistência durável | §7, `DATA_MODEL.md` |
| R19 | P2P WebRTC com descoberta e sinalização direta | §6.9 (núcleo da v1) |
| R20 | Botão de localização explica falha e ajuda a conceder | §5.1, §6.4 |
| R21 | Lugares salvos validados e locais (sem sync de servidor) | §5.2 |
| R22 | Anonimato de conta (peer_ref rotativo; IP visível; sem conta/node_id) | §6.9 / D15 |
| R23 | Canal beta com namespace, hosts, TLS e artefatos assinados | PH-5 |
| R24 | Preparação de loja (Play interno, TestFlight, política, data safety) | §11.4 |
| R25 | Route packs offline com corredor X km, download progressivo | §6.3, PH-6 |
| R26 | Pedágios e preços na rota, base própria + adapters opcionais | §6.10 (fora da v1) |
| R27 | Painel interno de saúde/abuso (sem conteúdo) | `A5`, PH-5 |
| R28 | Benchmark E2E do alpha | coberto por S1 |
| R29 | Sessão de rota: principal + sub-rota, paradas, alternativas, 3 min/3 h | §5.4, §5.5 |
| R30 | Simulador alpha com avanço de tempo | §6.12 |
| R31 | (não usado) | — |
| R32 | Previsão no cliente com distância, tempo, energia por fonte e custo | §5.3 |
| R33 | Consumo médio por fonte no veículo | §6.1 |
| R34 | Preço por posto no cliente com fallback regional e moeda | §5.3, §6.2 |
| R35 | Sem migração antes de 1.0.0 | §2.3, §7 |
| R36 | Moeda de referência + taxa manual | §6.2 |
| R37 | Custo aproximado sempre na moeda de referência | §6.2 |
| R38 | Atualização automática da taxa | backlog P2/P1 |
| R39 | Unidades de distância e consumo | §6.2 |
| R40 | Idioma primeiro, seletor por bandeira, badge de conexão | §6.5, §5.1 |
| R41 | Planner compacto por nome | §5.2, §5.3 |
| R42 | Settings em abas + gestão de veículos | §5.1 |
| R43 | Formulário de veículo (modelo, nome, glifo, estado por fonte) | §6.1 |
| R44 | Só S1 habilitado | §10.1 |
| R45 | Nomenclatura S/M/L | §10.2 |
| R46 | webm/log/txt/report por execução | §10.3 |
| R47 | `last-run`, perfis de carro, subida preguiçosa do container | §10.4 |
| R48 | Seed S3 read-only; nativo direto, PWA via proxy; boot prova que não escreve | §8 / D17 |
| R49 | Regiões de interesse locais, sem API de regiões | §6.9 / D18 |
| R50 | Seed P2P estático: S3 origem/fallback, cache e chunks verificados | §8 / D19 |
| R51 | Pods comunitários independentes, stores próprios e sem API HTTP de feature | §9 / D20 |
| R52 | Acesso autenticado; `peer_ref` inválido com backoff e ban de IP 24 h | §6.13 / D21 |
| R53 | STUN/TURN Cloudflare com credencial efêmera; BE é apenas mais um nó | §7 / D20 |
| R54 | SDP self-hosted; Cloudflare só ICE STUN/TURN | §6 / D22 |
| R55 | IPv6-first com fallback IPv4 e TURN | §7 / D23 |
| R56 | Database-per-service; semáforo catálogo no PG e estado no Redis; sem replicação | §9 / D24 |
| R57 | Pods cobrem todas as `cell`/`topic`; cobertura global | §9 / D25 |
| R58 | Ingestão de fontes externas grava DB/S3 + índice e distribui via WebRTC | §9.2 / D26 |

### 13.B Telas e estados

| Estado | Tela/overlay | Marco |
|---|---|---|
| `BOOT` | última moldura ou fundo sólido | 1 |
| `PERMISSION_EXPLAIN` | cartão explicativo | 1 |
| `OS_PERMISSION` | diálogo do sistema | 1 |
| `HOME_READY` | mapa fullscreen | 1 |
| `HOME_NO_PERMISSION` | mapa sem posição + faixa + sheet de recuperação | 1 |
| `HOME_WAITING_GPS` | flag na home | 1 |
| `HOME_OFFLINE` | flag na home | 1 |
| `LAYERS_SHEET` | sheet de camadas | 1 |
| `VEHICLE_PICKER` | sheet de veículo | 1 |
| `SETTINGS_SHEET` | sheet com abas | 1 |
| `SETTINGS_VEHICLES` | lista de veículos | 1 |
| `VEHICLE_EDIT` | formulário de veículo | 1 |
| `POI_VISIBILITY` | painel de camadas | 1 |
| `CONFIRM` | diálogo de descarte/remoção | 1 |
| `SEARCH` | tela cheia | 2 |
| `ROUTE_PREVIEW` | mapa + sheet | 3 |
| `ROUTE_OPTIONS` | sheet | 3 |
| `LEAVE_LATER` | sheet com abas | 3 |
| `STOP_SEARCH` | busca em modo parada | 4 |
| `NAVIGATING` | tela de navegação | 5 |
| `REROUTING` | faixa sobre navegação | 5 |
| `REPORT_GRID` | grade 3×3 sobre o mapa | 8 |
| `POPUP_QUEUE` | cartões acima da barra de ETA | 8 |
| `ARRIVED` | cartão de chegada | 9 |
| `TRIP_SUMMARY` | resumo de 3 linhas | 9 |
| `PLANNED_TRIPS` | lista | 9 |

### 13.C Códigos de erro

| `code` | HTTP | Quando |
|---|---|---|
| `validation_failed` | 400 | entrada inválida (campo e motivo) |
| `unauthorized` | 401 | sessão ausente, expirada ou revogada |
| `forbidden` | 403 | conta sem permissão para o nó/recurso |
| `not_found` | 404 | nó, peer ou recurso ausente/expirado |
| `conflict` | 409 | nó já registrado ou estado incompatível |
| `rate_limited` | 429 | limite por conta/nó/IP; `Retry-After` |
| `node_expired` | 410 | nó passou do TTL; recrie o nó |
| `peer_unavailable` | 404/409 | peer saiu, expirou ou não está na célula/tópico |
| `peer_unreachable` | 409 | ICE não conectou mesmo com TURN; sem caminho de rede |
| `turn_unavailable` | 503 | Cloudflare TURN indisponível; direto ainda possível |
| `ip_banned` | 403 | IP banido 24 h por `peer_ref` inválido repetido; `retry_after_s` |
| `not_configured` | 503 | serviço sem configuração (ex.: banco ausente) |
| `community_unavailable` | 503 | store/pod comunitário indisponível |
| `provider_error` | 502 | OIDC falhou; sem payload do provedor |
| `internal` | 500 | erro não tratado |

O corpo mantém `{"error": "mensagem"}`; `code` é aditivo e é o que o cliente usa para localizar a
mensagem. Mensagem de provedor, SQL, caminho de arquivo e stack nunca chegam ao cliente — vão para o log
com `request_id`.

### 13.D Constantes de referência

| Constante | Valor | Onde |
|---|---|---|
| Corredor de cobertura | 3 km (1–50 configurável) | `M3-COVERAGE-001` |
| Off-route | 40 m por 3 s; corredor 60 m | `M5-PROGRESS-001` |
| Alerta de perigo | 800 m; cone 60°; máx. 5 | `M8-ALERT-001` |
| "Ainda está lá?" | < 300 m; 6 s | `M8-STILL-001` |
| Dedupe de perigo | 50 m; 10 min | `M8-HAZARD-002` |
| TTL de perigo | 30 min a 7 dias por tipo | `M8-HAZARD-001` |
| Tentativas de upload | 5 | `M8-QUEUE-001` |
| Frescor | perigo 60 s; trânsito 120 s | §6.3 |
| Excesso | entra 2 s; sai 1 s; severo +20 km/h; carência 5 s | `M6-SPEED-002/004` |
| Tolerância padrão | 5 km/h | `M6-SPEED-002` |
| Recálculo | 3 min (perna) / 3 h (principal) | `M5-REROUTE-001` |
| Voz | ~30 s, 12 s, 4 s antes da manobra | `M7-VOICE-001` |
| Popups | máx. 3 em 30 s; expira com ação segura | `M8-POPUP-001` |
| Rota mais rápida | ≥ 2 min ou ≥ 5% | `M8-FASTER-001` |
| Paradas | máx. 5 | `M4-STOPS-001` |
| Nó | TTL 120 s; heartbeat 30 s; máx. 5/conta | `SRV-NODE-001` |
| `peer_ref` | época 10 min; chave rotaciona junto | `SRV-PEER-001` |
| Conexão WebRTC | `host`/`srflx` direto; TURN Cloudflare fallback | `P2P-ICE-001` |
| Abuso de `peer_ref` | backoff 1,2,4,8,16 s; 5/10 min → ban 24 h | `SRV-ABUSE-001` |
| TURN | credencial Cloudflare 600 s; direto primeiro | `SRV-TURN-001` |
| IPv6 | preferir `host`/`srflx`/`relay` IPv6; fallback IPv4 | `P2P-ICE-002` |
| Seed P2P | chunk 16 KiB; fallback S3 após 2 falhas/2 s | `P2P-SEED-001` |
| Busca | `q` 2–120; `limit` 1–20 | `M2-SEARCH-001` |
| Paradas futuras | máx. 4, ordenadas por distância | R15 |
| Tolerâncias de fixture | distância 0,5 m; duração 0,5 s; velocidade 0,05 m/s; bearing 0,2°; energia 0,001 kWh; combustível 0,01 L/kg | §9.4 |

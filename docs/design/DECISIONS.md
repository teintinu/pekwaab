# Decisions

Owner decisions are recorded here with the date, the owner's words, and the impact. `proposed`
means the architect is waiting; `decided` means the owner answered.

## D1 — Refactor strategy

**Status:** decided (2026-12-03)
**Answer:** **Big-bang**. Delete everything except `docs/`, `assets/`, `brand/` (and `.agents/`,
which is the new tooling), after the `pre-reset-0.0.1` tag and archive branch exist on `origin`.
Rebuild from zero.

**Owner words:** "Big-bang".

**Impact:** `crates/`, `web/`, `android/`, `ios/`, `deploy/`, `scripts/`, `dist/`, `target/` are
candidates for removal. The Rust domain is **not** kept as-is. The Waze-style docs and the acceptance
knowledge in `docs/` are the product references that survive; the backend is rebuilt in Rust.

## D2 — First milestone and walking skeleton

**Status:** decided (2026-12-03)
**Answer:** Follow the Waze specification milestones and rebuild step by step, but guarantee the
application requirements. **Marco 1** is the first: fullscreen map, vehicle marker, recenter,
day/night. At the same time, already plan how additional map resources (POIs) are layered, and let
Settings include vehicle registration/edit, units, and POI types with show/hide toggles (traffic
lights, hazards, etc.).

**Owner words:** "Siga as recomendações de test na pasta claude. garanta os requisitos da aplicação
mas vá reconstruindo passo a passo. Por exemplo, no primeiro passo `Marco 1 – Mapa + posição: mapa
fullscreen, marcador do veículo, recentralizar, dia/noite.`. Já veja como colocar no mapa os recursos
adicionais como POIs, o settings já pode ter o cadastro/edicao de carros, unidades e até tipos de POIs
que a pessoa quer ver no mapa com opção para mostrar esconder informaçoes como semáforos, perigos,
etc..."

**Impact:** the first slice is not only a map: it includes the POI layer contract and the Settings
surface for vehicles/units/POI visibility, all testable with fakes before real map rendering.

## D3 — Frontend logic and cross-platform shape

**Status:** decided (2026-12-03)
**Answer:**
- Rules must stay synchronized across PWA, Android and iPhone.
- Prefer native code per platform, organized like separate packages.
- Use a **Bun workspace** instead of Node/npm for local workspace work (web/PWA packages).
- The domain (adapters + use cases) has its own unit tests, with fake adapters, fast; no UI tests for
  the domain.
- All calculations and business rules are tested before implementation.
- UI adapters model **properties as inputs or displayed values**, plus properties/methods for the
  other adapters they communicate with. UI methods are **UI actions** (e.g. a tap).
- The domain must not use generic UI terms (`click`); every domain term must be business-related
  (`PlanTrip`, `SelectDestination`, `SetVehicle`).

**Owner words:** "acho que precisaremos criar e manter sincronizado as regras nas versões PWA, Android
e Iphone. Eu prefiro que isso fique tudo em código nativo, como se fossem packages separados. Use
workspace bun ao invés de node/npm para ficar mais fácil trabalhar com workspace local. Então o domain
(adapters+use case) deve ter seus próprios testes unitários também-nao precisa testar UI para domain,
com adapters fake para que tests unitários possam rodar rapidamente. Mas a ideia é que todos os
cálculos e regras de negócio sejam testadas antes de se implementar. Os adapters de UI devem funcionar
num modelo em que as propriedades funcionam como inputs ou valores exibidos. E teremos também
propriedades relacionadas ao outros adapters com que precisa se comunicar de forma que os métodos da
UI sejam como acoes da UI, tipo um click por exemplo. Mas o domain não deve ter termos genéricos
(clique por exemplo é um termo genérico), tudo nos domains devem estar relacionados às regras de
negócio (planejar viagem por exemplo é um termo relacionado ao negócio)"

**Impact:** a shared behavior spec + contract fixtures; a Bun workspace for the PWA; native domain
packages for Android (Kotlin) and iOS (Swift); domain terms are business terms, and UI actions are
translated at the adapter boundary.

## D4 — Runtime/backend shape after the big-bang

**Status:** decided (2026-12-03)
**Answer:** **No Bun API.** The backend is rebuilt as **Rust services**. The backend runs Rust, not
WASM. All services and UIs are rebuilt from scratch, following the skills.

**Owner words:** "não vai ter Bun API, todo o backend deve em serviços Rust. O backend não vai rodar
WASM vai rodar Rust. Eu quero que você refaça tudo, todos os services e UIs, mas respeite o que te
falei sobre os SKILLs."

**Impact:** Rust workspace for backend services/adapters; Bun workspace only for web/PWA; native
packages for Android/iOS. The old Rust code is not reused as-is; it is rebuilt clean. The shared
behavior spec covers the client rules; the backend has its own Rust domain and tests for server
rules (pricing, stations, routing, hazards sync).

## D5 — How to keep PWA/Android/iOS rules synchronized

**Status:** decided (2026-12-03)
**Answer:** **Spec + fixtures; native domain package per platform.** One behavior contract with
fixtures and expected outputs; each platform implements its own native domain (TypeScript, Kotlin,
Swift) and CI runs the same fixtures against all three, reporting divergence.

**Owner words:** selected "Spec + fixtures, domain nativo por plataforma".

**Impact:** a shared `spec/` or `contracts/` package with JSON fixtures and expected outputs; a runner
per domain package; drift is a failing test, not a code review opinion.

## D6 — Approval packet granularity

**Status:** decided (2026-12-03)
**Answer:** **One packet per coherent change set** — docs round, red tests, green implementation,
deploy; every path listed; owner stages all.

**Owner words:** selected "Mudança coerente".

**Impact:** `docs/approvals/<id>.md` records the packet; no commit without the exact token.

## D7 — Map engine for the PWA

**Status:** decided (2026-12-03)
**Answer:** **MapLibre GL JS + vector tiles**.
**Owner words:** selected "MapLibre GL + vector tiles".

**Impact:** the PWA map adapter uses MapLibre; day/night themes are vector styles; PMTiles is the
offline path. The map engine stays behind `MapPort`.

## D8 — POI source for Marco 1

**Status:** decided (2026-12-03)
**Answer:** **Self-hosted PostGIS from the beginning**.
**Owner words:** selected "PostGIS self-hosted desde o início".

**Impact:** Marco 1 is no longer "zero infrastructure": it needs a PostGIS instance, an OSM import,
and a Rust POI service/adapter from the first slice. The client still uses a `PoiProvider` port and a
fake for fast tests; the real adapter reads the self-hosted PostGIS. The infra plan must move the
PostGIS/OSM phase into Marco 1.

## D9 — Requirements prototype before programming

**Status:** decided (2026-12-03)
**Answer:** The **requirements** role creates a **prototype for every feature** and runs **Playwright
UI tests** against it, so the feature idea is validated before programmers. The requirements phase is
PWA-first. When programmers implement, they implement **all three UIs (PWA, Android, iOS) and the
backend services**.

**Owner words:** "Coloque para que o agente/skill de gerencia de requisitos crie um protótipo para cada
feature. Desta forma é possível testar a ideia da feature antes de encaminhar para os programadores.
Neste conceito o gerencia de requisitos já vai criar essa de protótipo e será criar e rodar testes
também de UI (playwirght) para garantir que o feature está funcionando no protótipo. Ou seja, na etapa
em que passa pela gerencia de requisitos teremos o PWA primeiro mas quando os programadores forem
implementar eles vão implementar as 3 UIs e os serviços de backend."

**Impact:** a new prototype gate between `design-approved` and `implementation`:
`prototype` -> `prototype-approved`. The prototype is throwaway PWA code with fake data, not the
production implementation. Playwright tests become the feature's UI contract and are reused by QA.
Programming covers PWA + Android + iOS + Rust services in the same work item.

## D10 — Vehicle edit save model

**Status:** decided (2026-12-03)
**Answer:** **Explicit Save with validation and a toast.**
**Owner words:** selected "Salvar explícito + validação".
**Impact:** the vehicle form has a Save action; validation errors are shown in the form; delete remains
a separate confirmation. `M1-VEHICLE-001` covers validation.

## D11 — POI layer visibility entry points

**Status:** decided (2026-12-03)
**Answer:** **Both the map layer sheet and Settings, sharing one persisted state.**
**Owner words:** selected "Mapa + Settings, estado único".
**Impact:** one `PoiVisibility` state; two views; the map sheet is the driving action, Settings is the
discoverable place. `M1-POI-001` filters the visible layers.

## D12 — Day/night override

**Status:** decided (2026-12-03)
**Answer:** **Auto / Day / Night selector.**
**Owner words:** selected "Auto / Dia / Noite".
**Impact:** `map_theme` is an enum with three values; the auto rule remains the default and is pinned
by `M1-THEME-001`.

## Answered decisions

| ID | Date | Answer | Owner words |
|---|---|---|---|
| D1 | 2026-12-03 | Big-bang | "Big-bang" |
| D2 | 2026-12-03 | Waze milestones, Marco 1 + POIs/settings | "Siga as recomendações de test na pasta claude..." |
| D3 | 2026-12-03 | Native packages per platform, Bun workspace, fake-adapter domain tests, business-named UI actions | "acho que precisaremos criar e manter sincronizado..." |
| D4 | 2026-12-03 | Rust backend services, no Bun API, no WASM backend; rebuild all services and UIs | "não vai ter Bun API..." |
| D5 | 2026-12-03 | Spec + fixtures; native domain per platform | selected option A |
| D6 | 2026-12-03 | Coherent approval packet | selected option A |
| D7 | 2026-12-03 | MapLibre GL + vector tiles | selected option A |
| D8 | 2026-12-03 | Self-hosted PostGIS POIs from Marco 1 | selected option C |
| D9 | 2026-12-03 | Requirements prototype + Playwright, then PWA + Android + iOS + backend | "Coloque para que o agente/skill de gerencia de requisitos crie um protótipo..." |
| D10 | 2026-12-03 | Explicit Save with validation for the vehicle form | selected option A |
| D11 | 2026-12-03 | Layer visibility in map sheet + Settings, one state | selected option A |
| D12 | 2026-12-03 | Auto / Day / Night theme selector | selected option A |

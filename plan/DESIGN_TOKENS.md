# Design tokens

**Anexo de [`SPECs.md`](SPECs.md).** Valores visuais normativos para PWA, Android e iOS. A **semântica**
dos tokens é compartilhada; o **valor** pode variar por plataforma quando a plataforma exige.

Regras gerais:

- Componente referencia token, **nunca** hex cru.
- Dia/noite é troca de token, não de layout, espaçamento ou hierarquia.
- Cor nunca é o único código de categoria/estado (WCAG 1.4.1).
- Contraste de texto ≥ 4,5:1; elemento semântico sobre mapa ≥ 3:1.
- Toda animação respeita `prefers-reduced-motion` / setting equivalente.

Arquivos de marca e ícones: [`assets/`](assets/).

---

## 1. Marca

| Elemento | Valor | Uso |
|---|---|---|
| Areia (`brand.sand`) | `#F4F2EC` | fundo de app, superfície clara |
| Verde profundo (`brand.green`) | `#1B4D3E` | marca, ação primária no dia, texto de destaque |
| Terracota (`brand.terracotta`) | `#C86D44` | **decoração** (ponto, traço, ícone de marca), nunca texto/fundo de controle rotulado |

O logo é o símbolo do "p" com o ponto terracota. Formas:

| Arquivo | Uso |
|---|---|
| [`assets/brand/logo.svg`](assets/brand/logo.svg) | lockup horizontal: marca + wordmark "Pekwaab" (Montserrat 700) |
| [`assets/brand/icon.svg`](assets/brand/icon.svg) | ícone transparente, cabeçalho, favicon |
| [`assets/brand/icon-square.svg`](assets/brand/icon-square.svg) | ícone quadrado com fundo areia e cantos 112/512 |
| [`assets/brand/icon-maskable.svg`](assets/brand/icon-maskable.svg) | PWA maskable, margem de segurança |
| [`assets/brand/icon-app.svg`](assets/brand/icon-app.svg) | ícone de app/loja |

**Wordmark.** "Pekwaab" em Montserrat 700/800, caixa alta/baixa como no lockup, sem esticar, contornar ou
recolorir fora dos tokens. O `<text>` do `logo.svg` depende da fonte; se Montserrat não estiver disponível,
o fallback é Inter/Helvetica e o desenho da marca **não** muda. Para material de loja, gere PNG/SVG com a
fonte embarcada no build.

**Não** recolorir, distorcer, adicionar sombra/contorno, rotacionar ou trocar o ponto terracota. Área de
respiro mínima: 25% da altura do símbolo em todos os lados.

---

## 2. Cor — tema claro (dia)

| Token | Hex | Papel | Contraste |
|---|---|---|---|
| `color.bg.app` | `#F4F2EC` | fundo de página/sheet atrás dos cartões (areia) | — |
| `color.bg.surface` | `#FFFFFF` | barras, sheets, cartões, popups | — |
| `color.bg.subtle` | `#E3ECE8` | linha selecionada, chip, campo embutido | texto 13,28 |
| `color.bg.inverse` | `#113329` | toast, tooltip, snackbar | texto inverso 12,27 |
| `color.bg.scrim` | `#0F1715` 40% | escurecer atrás de sheet/gaveta | — |
| `color.text.primary` | `#182420` | corpo e títulos | 16,01 sobre surface |
| `color.text.secondary` | `#3F4A47` | texto de apoio, sub-rótulo | 9,20 |
| `color.text.muted` | `#5A6662` | metadado, unidade, timestamp | 5,98 surface · 5,34 areia |
| `color.text.on-inverse` | `#F4F2EC` | texto sobre `bg.inverse` | 12,27 |
| `color.text.disabled` | `#8A9490` | rótulo desabilitado (≥ 3:1) | 3,13 |
| `color.text.accent` | `#1B4D3E` | link, rótulo selecionado | 9,64 |
| `color.border.hairline` | `#DCD8CE` | divisor decorativo | 1,42 |
| `color.border.strong` | `#7C8783` | borda de input, trilho de switch desligado | 3,72 |
| `color.border.focus` | `#1B4D3E` | anel de foco 2 px + offset 2 px | 9,64 |
| `color.action.primary.bg` | `#1B4D3E` | botão primário preenchido | 9,64 (texto branco) |
| `color.action.primary.fg` | `#FFFFFF` | rótulo/ícone no primário | 9,64 |
| `color.action.primary.pressed` | `#113329` | primário pressionado | 13,73 |
| `color.action.secondary.bg` | `#FFFFFF` | botão outline/quiet | — |
| `color.action.secondary.fg` | `#1B4D3E` | rótulo no secundário | 9,64 |
| `color.action.report.bg` | `#A9502C` | botão de reporte (terracota acessível) | 5,43 (branco) |
| `color.action.report.pressed` | `#9E4A28` | reporte pressionado | 6,06 |
| `color.state.success.fg` | `#2E7D5B` | salvo, online, concedido | 5,00 |
| `color.state.success.bg` | `#E6F2EC` | superfície de sucesso | texto 13,93 |
| `color.state.warning.fg` | `#B45309` | atenção, cache, GPS fraco | 5,02 |
| `color.state.warning.bg` | `#FBF0E1` | superfície de atenção | texto 14,22 |
| `color.state.danger.fg` | `#B02A2A` | erro, excesso, destrutivo | 6,54 |
| `color.state.danger.bg` | `#FBE9E9` | superfície de erro | texto 13,67 |
| `color.state.info.fg` | `#1D4ED8` | informativo, link de timestamp | 6,70 |
| `color.state.info.bg` | `#E8EFFD` | superfície informativa | texto 13,87 |

O terracota de marca `#C86D44` é **decoração**: 3,67 contra branco, reprova como texto. Por isso o botão de
reporte usa `#A9502C`, que passa com glifo e rótulo brancos.

---

## 3. Cor — tema escuro (noite)

Noite **não** é dia invertido. Superfícies sobem de tom ao flutuar; texto esquenta para reduzir halation;
preenchimentos saturados dão lugar a tom médio com rótulo escuro.

| Token | Hex | Papel | Contraste |
|---|---|---|---|
| `color.bg.app` | `#0F1715` | fundo (asfalto molhado) | — |
| `color.bg.surface` | `#182421` | barras, sheets, cartões | — |
| `color.bg.subtle` | `#1F332D` | selecionado, chip, campo | texto 11,95 |
| `color.bg.inverse` | `#F4F2EC` | toast/tooltip (invertido à noite) | texto inverso 16,26 |
| `color.bg.scrim` | `#000000` 55% | escurecer sheet | — |
| `color.text.primary` | `#F4F2EC` | corpo e título | 14,29 |
| `color.text.secondary` | `#C6D0CC` | apoio | 10,12 |
| `color.text.muted` | `#9AA8A3` | metadado | 6,48 surface · 7,22 mapa |
| `color.text.on-inverse` | `#0F1715` | texto sobre inverso | 16,26 |
| `color.text.disabled` | `#5E6F69` | desabilitado (≥ 3:1) | 3,01 |
| `color.text.accent` | `#7FCFB4` | link/selecionado | 8,75 |
| `color.border.hairline` | `#263833` | divisor | 1,29 |
| `color.border.strong` | `#6B7D77` | borda de input | 3,67 |
| `color.border.focus` | `#7FCFB4` | anel de foco | 8,75 |
| `color.action.primary.bg` | `#3D997D` | primário | 5,24 (**rótulo escuro**) |
| `color.action.primary.fg` | `#0F1715` | rótulo no primário noturno | 5,24 |
| `color.action.primary.pressed` | `#4DB394` | pressionado | 7,10 |
| `color.action.secondary.bg` | `#182421` | quiet | — |
| `color.action.secondary.fg` | `#7FCFB4` | rótulo | 8,75 |
| `color.action.report.bg` | `#E07D52` | reporte noturno | 6,26 (**rótulo escuro**) |
| `color.action.report.pressed` | `#E58C63` | pressionado | 7,16 |
| `color.state.success.fg` | `#45A87D` | sucesso | 5,45 |
| `color.state.warning.fg` | `#EDA042` | atenção | 7,39 |
| `color.state.danger.fg` | `#F26D6D` | erro/excesso | 5,47 |
| `color.state.info.fg` | `#63B3ED` | informativo | 7,82 |

**Regra noturna que é fácil errar:** rótulo branco sobre `#3D997D` dá 3,47:1 e reprova. Primário e reporte
noturnos usam `color.action.*.fg` escuro. O par de tokens existe para ninguém precisar lembrar disso.

---

## 4. Cartografia do mapa

Estilo do mapa é token set: o mesmo hex existe no style JSON de cada cliente.

| Token | Dia | Noite | Nota |
|---|---|---|---|
| `map.land` | `#EFEDE6` | `#121917` | base, levemente mais escura que `bg.app` |
| `map.water` | `#AFCBD4` | `#16303A` | plano, sem gradiente (bateria) |
| `map.park` | `#D8E6CE` | `#1A2A22` | verde dessaturado, nunca o verde da marca |
| `map.building` | `#E4E0D6` | `#1B2622` | só zoom ≥ 16 |
| `map.road.major` | `#FFFFFF` | `#3A4743` | 4–8 px por zoom |
| `map.road.minor` | `#F7F5F0` | `#2A3532` | 2–4 px |
| `map.road.casing` | `#D9D4C7` | `#0C1210` | separa via do terreno |
| `map.label` | `#4C5754` | `#B9C6C1` | 7,50 / 10,12 sobre via |
| `map.label.halo` | `#FFFFFF` 80% | `#0F1715` 70% | legibilidade sobre qualquer fill |

Nota honesta: a cartografia usa degraus tonais abaixo de 3:1 (`water` vs `land` 1,46; `road` vs `land`
1,17). Isso é aceitável porque o mapa é ilustração contínua e a estrutura vem de contorno/casing. O que
**obriga** 3:1 é todo overlay interativo/semântico (marcador, círculo de precisão, pino, linha de trânsito,
linha de rota, placa).

---

## 5. POI e perigos

POIs são `map.poi.*`. Cada categoria tem fill e glifo; o glifo é branco no dia e escuro à noite. O fill
atinge 3:1 contra `map.land` e o glifo 3:1 contra o fill.

| Categoria | Fill dia | Fill noite | Glifo | Dia vs land |
|---|---|---|---|---|
| `map.poi.fuel` | `#1B4D3E` | `#4FD1C5` | branco / escuro | 8,23 |
| `map.poi.charging` | `#1D4ED8` | `#63B3ED` | branco / escuro | 5,72 |
| `map.poi.parking` | `#6D28D9` | `#B794F4` | branco / escuro | 6,07 |
| `map.poi.food` | `#A9502C` | `#F6AD55` | branco / escuro | 4,63 |
| `map.poi.hazard` | `#B02A2A` | `#FEB2B2` | branco / escuro | 5,58 |
| `map.poi.police` | `#1E3A8A` | `#93C5FD` | branco / escuro | 8,84 |
| `map.poi.camera` | `#7F1D1D` | `#FCA5A5` | branco / escuro | 8,55 |
| `map.poi.traffic_light` | `#8A6D00` | `#E5C158` | branco / escuro | 4,20 |
| `map.poi.neutral` | `#4C5754` | `#9AA8A3` | branco / escuro | 6,41 |

Fills noturnos foram escolhidos para ≥ 3:1 contra `map.land` `#121917` e usam glifo escuro quando o fill é
claro. **Nunca** use cor como único código: cada pino tem glifo próprio e, quando duas categorias são
parecidas (perigo vs polícia), contorno de peso distinto.

---

## 6. Rota e trânsito

Definidos desde o Marco 1 para o estilo do mapa ficar estável; renderizados a partir do Marco 3.

| Token | Dia | Noite | Contraste |
|---|---|---|---|
| `map.route` | `#2F6FEB` | `#5AA2FF` | 3,90 vs land dia · 6,84 noite |
| `map.route.casing` | `#FFFFFF` 90% | `#0F1715` 80% | separação de borda, não significado |
| `map.route.alternative` | `#A9B8CC` | `#5B6B82` | 2,1 — sempre com bolha de tempo |
| `map.route.travelled` | `#9AA8A3` 60% | `#5E6F69` 60% | some atrás do veículo |
| `map.traffic.slow` | `#B45309` | `#F6AD55` | 4,29 · 9,37 |
| `map.traffic.heavy` | `#A83232` | `#FF8787` | 5,66 · 7,70 |
| `map.traffic.stopped` | `#7F1D1D` | `#C53030` | 8,55 · 3,26 |

Trânsito usa **largura e tracejado** como segundo canal (tracejado para parado), para daltônico.

**Classificação da rota** (razão = duração com trânsito ÷ duração livre): < 1,15 leve (verde/azul);
1,15–1,40 moderado (laranja); > 1,40 pesado (vermelho). Por trecho: < 60% da velocidade livre = laranja;
< 35% = vermelho; < 15% = vermelho-escuro.

---

## 7. Marcador, precisão e velocidade

| Token | Dia | Noite | Nota |
|---|---|---|---|
| `map.vehicle.fill` | `#1B4D3E` | `#7FCFB4` | ícone do veículo ativo |
| `map.vehicle.stroke` | `#FFFFFF` | `#0F1715` | contorno para separar do mapa |
| `map.accuracy.fill` | `#1D4ED8` 18% | `#63B3ED` 22% | círculo de precisão |
| `map.accuracy.stroke` | `#1D4ED8` 55% | `#63B3ED` 60% | borda |
| `speed.normal.bg` | `#FFFFFF` | `#182421` | velocímetro |
| `speed.normal.fg` | `#182420` | `#F4F2EC` | número |
| `speed.warning.fg` | `#B45309` | `#EDA042` | atenção (L < v ≤ L+T) |
| `speed.over.bg` | `#E02424` | `#F05252` | excesso |
| `speed.over.fg` | `#FFFFFF` | `#0F1715` | número no excesso |
| `speed.limit.plate` | `#FFFFFF` | `#F4F2EC` | placa (aro vermelho) |
| `speed.limit.ring` | `#B02A2A` | `#F26D6D` | aro |
| `speed.limit.text` | `#182420` | `#0F1715` | número |

Estados do velocímetro: **normal** (v ≤ L), **atenção** (L < v ≤ L+T, número laranja/âmbar), **excesso**
(v > L+T, fundo vermelho, pulso 600 ms), **severo** (v > L+20, pulso 400 ms e borda pulsante), **sem
limite** (placa oculta, nunca vermelho). Entrada após 2 s; saída após 1 s; carência de 5 s quando o limite
cai.

---

## 8. Tipografia

| Token | Valor | Uso |
|---|---|---|
| `font.family` | Inter (web), Roboto (Android), SF (iOS) | sans geométrica |
| `font.tabular` | feature `tnum` | velocidade, distância, ETA, dinheiro |
| `font.size.display` | 32 sp | distância da manobra |
| `font.size.title` | 24 sp | ETA, título de sheet |
| `font.size.body` | 16 sp | corpo |
| `font.size.label` | 14 sp | rótulo/apoio |
| `font.size.meta` | 12 sp | metadado/unidade |
| `font.weight.regular` | 400 | corpo |
| `font.weight.medium` | 500 | rótulo |
| `font.weight.bold` | 700 | número/destaque |
| `font.line-height.tight` | 1,1 | display |
| `font.line-height.body` | 1,4 | corpo |

Escala: razão ~1,2. Números de velocidade/ETA/distância em **fonte tabular** para não "dançar". Texto de
manobra ≥ 28 sp em navegação. Suportar escala de texto do sistema até 200% sem quebrar telas críticas;
truncar com reticências apenas em nome de via secundário.

---

## 9. Espaçamento, tamanho e layout

| Token | Valor |
|---|---|
| `space.1` | 4 px |
| `space.2` | 8 px |
| `space.3` | 12 px |
| `space.4` | 16 px |
| `space.5` | 24 px |
| `space.6` | 32 px |
| `space.7` | 48 px |
| `radius.sm` | 8 px |
| `radius.md` | 12 px |
| `radius.lg` | 20 px |
| `radius.pill` | 999 px |
| `touch.min` | 44×44 px |
| `touch.driving` | 56 px |
| `sheet.handle` | 32×4 px |
| `icon.sm` | 20 px |
| `icon.md` | 24 px |
| `icon.lg` | 28 px |
| `icon.xl` | 40 px |
| `report.grid.icon` | 72 px |

- Alvo mínimo 44×44; 56 dp recomendado em navegação.
- Safe areas: `env(safe-area-inset-*)` na web, insets nativos nas outras.
- Sheet nunca atinge 100% da altura; o marcador permanece visível.
- Uma ação primária por superfície, dentro da zona alcançável com uma mão.
- Barra de manobra ~96 dp; mini-banner 40 dp; barra de ETA 72 dp; velocímetro ~64 dp; placa 56 dp.

---

## 10. Elevação, borda e foco

| Token | Dia | Noite |
|---|---|---|
| `elevation.1` | `0 1px 2px #00000014` | `0 1px 2px #00000040` |
| `elevation.2` | `0 4px 12px #0000001F` | `0 4px 12px #00000059` |
| `elevation.3` | `0 8px 24px #00000029` | `0 8px 24px #00000073` |
| `border.width` | 1 px | 1 px |
| `border.focus.width` | 2 px + offset 2 px | idem |
| `scrim` | `bg.scrim` | `bg.scrim` |

Foco sempre visível, inclusive em mapa e em controle sobre imagem. Não remover outline sem substituto.

---

## 11. Movimento

| Elemento | Animação | Duração | Easing |
|---|---|---|---|
| Entrada de busca | sobe de baixo | 300 ms | ease-out |
| Menu lateral | desliza + escurece | 250 ms | ease-out |
| Câmera ao escolher destino | voo para enquadrar | 700 ms | ease-in-out |
| Desenho da rota | traça origem→destino | 600 ms | ease-in-out |
| Troca de rota | cor + z-order | 200 ms | ease |
| Bolha de tempo | escala 0,8→1 | 180 ms | ease-out |
| Pino caindo | queda + quique | 200 ms | cubic-bezier(.3,1.5,.5,1) |
| Sheet inferior | snap em 3 alturas | 250 ms | spring |
| Início da navegação | sheet desce, banner entra, câmera inclina | 600 ms | ease-in-out |
| Troca de manobra | banner sai/entra | 200 ms | ease |
| Distância < 100 m | pulso 1,0↔1,08 | 500 ms loop | ease-in-out |
| ETA/tempo | roll vertical do dígito | 250 ms | ease-out |
| Veículo | interpolação posição/rumo | 1 s entre leituras | linear |
| Precisão parada | respira 1,0↔1,15 | 2 s loop | ease-in-out |
| Popup | sobe 24 dp + fade | 250/180 ms | ease-out/in |
| Barra de tempo | encolhe | tempo do popup | linear |
| Radar | pisca 1,0→1,2→1,0 | 600 ms loop | ease-in-out |
| Excesso | fundo vermelho + pulso | 200 ms entrada; 600 ms loop | ease |
| Placa muda | pop 0,8→1,05→1,0 | 250 ms | ease-out |
| "+10" | sobe e some | 800 ms | ease-out |
| Reporte | ícone "voa" ao mapa | 400 ms | ease-in-out |
| Chegada | bandeira escala + balanço | 800 ms | spring |
| Recalculando | linha antiga cinza → nova desenha | 300 + 500 ms | ease |
| Dia ↔ Noite | cross-fade de estilo | 1 s | linear |

Boas práticas: GPU (`transform`/`opacity`); 60 fps no velocímetro/mapa, 30 fps no resto; loops só com a tela
ativa; reduced motion troca pulso por mudança estática e transição por corte.

---

## 12. Ícones

Biblioteca semântica em [`assets/icons/`](assets/icons/), com nomes estáveis e mapeamento por plataforma
(ver [`assets/icons/README.md`](assets/icons/README.md)).

| Semântica | Web | Android | iOS |
|---|---|---|---|
| `vehicle-car` | Lucide `car` | Material `directions_car` | SF `car.fill` |
| `vehicle-truck` | Lucide `truck` | Material `local_shipping` | SF `truck.box.fill` |
| `vehicle-bus` | Lucide `bus` | Material `directions_bus` | SF `bus.fill` |
| `vehicle-motorcycle` | Lucide `bike` | Material `two_wheeler` | SF `motorcycle.fill` |
| `poi-fuel` | Lucide `fuel` | Material `local_gas_station` | SF `fuelpump.fill` |
| `poi-charging` | Lucide `zap` | Material `ev_station` | SF `bolt.car.fill` |
| `poi-parking` | Lucide `square-parking` | Material `local_parking` | SF `parkingsign` |
| `poi-food` | Lucide `utensils` | Material `restaurant` | SF `fork.knife` |
| `poi-lodging` | Lucide `bed` | Material `hotel` | SF `bed.double.fill` |
| `poi-restroom` | Lucide `accessibility` | Material `wc` | SF `figure.stand` |
| `poi-traffic-light` | Lucide `traffic-cone` | Material `traffic` | SF `trafficlight` |
| `hazard-police` | Lucide `shield` | Material `local_police` | SF `shield.fill` |
| `hazard-camera` | Lucide `camera` | Material `photo_camera` | SF `camera.fill` |
| `hazard-accident` | Lucide `triangle-alert` | Material `car_crash` | SF `car.2.fill` |
| `hazard-pothole` | Lucide `circle-dashed` | Material `warning` | SF `exclamationmark.triangle.fill` |
| `hazard-closure` | Lucide `ban` | Material `block` | SF `nosign` |
| `hazard-generic` | Lucide `triangle-alert` | Material `warning` | SF `exclamationmark.triangle.fill` |
| `ui-recenter` | Lucide `locate-fixed` | Material `my_location` | SF `location.fill` |
| `ui-report` | Lucide `message-square-warning` | Material `add_alert` | SF `exclamationmark.bubble.fill` |
| `ui-layers` | Lucide `layers` | Material `layers` | SF `square.3.layers.3d` |
| `ui-sound-on` | Lucide `volume-2` | Material `volume_up` | SF `speaker.wave.3.fill` |
| `ui-sound-alerts` | Lucide `bell-ring` | Material `notifications_active` | SF `bell.badge.fill` |
| `ui-sound-mute` | Lucide `volume-x` | Material `volume_off` | SF `speaker.slash.fill` |
| `ui-search` | Lucide `search` | Material `search` | SF `magnifyingglass` |
| `ui-mic` | Lucide `mic` | Material `mic` | SF `mic.fill` |
| `ui-settings` | Lucide `settings` | Material `settings` | SF `gearshape.fill` |
| `nav-turn-left` | Lucide `corner-up-left` | Material `turn_left` | SF `arrow.turn.up.left` |
| `nav-turn-right` | Lucide `corner-up-right` | Material `turn_right` | SF `arrow.turn.up.right` |
| `nav-straight` | Lucide `arrow-up` | Material `straight` | SF `arrow.up` |
| `nav-roundabout` | Lucide `rotate-cw` | Material `roundabout_right` | SF `arrow.trianglehead.2.clockwise.rotate.90` |
| `nav-arrive` | Lucide `flag` | Material `flag` | SF `flag.fill` |
| `nav-u-turn` | Lucide `undo-2` | Material `u_turn_left` | SF `arrow.uturn.left` |
| `status-speeding` | Lucide `gauge` | Material `speed` | SF `gauge.with.dots.needle.67percent` |

Regras:

- Ícone decorativo tem `aria-hidden="true"`; ícone com ação tem nome acessível próprio.
- O glifo nunca é o único rótulo de um controle destrutivo.
- Não copiar SVG de Waze, Organic Maps ou asset pago; usar o pacote da plataforma ou o SVG semântico deste
  plano.
- Tamanho base 24; `stroke-width` 2; `stroke-linecap: round`.

---

## 13. Implementação neutra

| Plataforma | Como consome |
|---|---|
| Web | CSS custom properties (`--color-bg-surface`) geradas do token set; Tailwind mapeado para os nomes |
| Android | `values/colors.xml` + `Theme.Material3`; tipografia com `sp`; ícones Material Symbols |
| iOS | `Color` no asset catalog + `UIFont.preferredFont`; SF Symbols |

O nome do token é o contrato; o valor pode variar quando a plataforma exige. Um teste de contrato de UI
verifica que todo token usado existe nos três conjuntos, e um snapshot asserta estrutura/aria, **nunca
pixel**.

---

## 14. Checklist de revisão visual

- [ ] Nenhum hex cru em componente; só token.
- [ ] Dia e noite usam o mesmo layout e a mesma hierarquia.
- [ ] Contraste de texto ≥ 4,5:1 e semântico ≥ 3:1 nos dois temas.
- [ ] Cor não é o único canal de categoria/estado.
- [ ] Alvos ≥ 44×44 (56 em navegação) e espaçamento suficiente.
- [ ] Foco visível em todos os controles, inclusive sobre o mapa.
- [ ] Reduced motion respeitado; loops só com tela ativa.
- [ ] Números críticos em fonte tabular.
- [ ] Texto escala até 200% sem quebrar telas críticas.
- [ ] Ícone tem nome acessível quando acionável e `aria-hidden` quando decorativo.
- [ ] Logo e ícones de app usam os SVGs de `assets/` sem recoloração.

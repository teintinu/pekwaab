# Biblioteca de ícones

**Anexo de [`SPECs.md`](../../SPECs.md).** 33 ícones semânticos em SVG, 24×24, `currentColor`, prontos para
a PWA e como referência de forma para Android e iOS.

Abra a galeria em [`preview.html`](preview.html).

## Formato

```html
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"
     stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
  <!-- caminho -->
</svg>
```

- Cor herdada de `color`; funciona em dia e noite sem edição.
- `fill: none` e traço redondo; sem gradiente, sombra ou detalhe abaixo de 2 px.
- Tamanhos: 16 (raro), 20, 24 (base), 28, 32, 40, 72 (grade de reporte).
- Em `img`, o SVG renderiza com `currentColor` = preto; para tema, use inline ou `mask` CSS.

## Catálogo

### Veículos

| Arquivo | Semântica | Uso | Lucide | Material | SF Symbols |
|---|---|---|---|---|---|
| `vehicle-car.svg` | carro | marcador, seletor, perfil | `car` | `directions_car` | `car.fill` |
| `vehicle-truck.svg` | caminhão | marcador, categoria de pedágio | `truck` | `local_shipping` | `truck.box.fill` |
| `vehicle-bus.svg` | ônibus | marcador | `bus` | `directions_bus` | `bus.fill` |
| `vehicle-motorcycle.svg` | moto | marcador | `bike` | `two_wheeler` | `motorcycle.fill` |

### POI (mapa)

| Arquivo | Semântica | Uso | Lucide | Material | SF Symbols |
|---|---|---|---|---|---|
| `poi-fuel.svg` | posto de combustível | camada, próxima parada | `fuel` | `local_gas_station` | `fuelpump.fill` |
| `poi-charging.svg` | carregador | camada, plano de carga | `zap` | `ev_station` | `bolt.car.fill` |
| `poi-parking.svg` | estacionamento | camada, chegada | `square-parking` | `local_parking` | `parkingsign` |
| `poi-food.svg` | comida | parada, categoria | `utensils` | `restaurant` | `fork.knife` |
| `poi-lodging.svg` | hospedagem | próxima parada | `bed` | `hotel` | `bed.double.fill` |
| `poi-restroom.svg` | banheiro | próxima parada | `accessibility` | `wc` | `figure.stand` |
| `poi-traffic-light.svg` | semáforo | camada, sinal | `traffic-cone` | `traffic` | `trafficlight` |

### Perigos

| Arquivo | Semântica | Uso | Lucide | Material | SF Symbols |
|---|---|---|---|---|---|
| `hazard-police.svg` | polícia | grade de reporte, alerta | `shield` | `local_police` | `shield.fill` |
| `hazard-camera.svg` | radar | grade, alerta de radar | `camera` | `photo_camera` | `camera.fill` |
| `hazard-accident.svg` | acidente | grade, alerta | `triangle-alert` | `car_crash` | `car.2.fill` |
| `hazard-pothole.svg` | buraco | grade, alerta | `circle-dashed` | `warning` | `exclamationmark.triangle.fill` |
| `hazard-closure.svg` | via fechada | grade, alerta | `ban` | `block` | `nosign` |
| `hazard-generic.svg` | perigo genérico | fallback de categoria | `triangle-alert` | `warning` | `exclamationmark.triangle.fill` |

> A taxonomia da API usa `hazard` como tipo genérico; os glifos de UI podem ser mais específicos, mas o
> **tipo** enviado é o do domínio.

### Interface

| Arquivo | Semântica | Uso | Lucide | Material | SF Symbols |
|---|---|---|---|---|---|
| `ui-recenter.svg` | recentralizar | mapa, após pan | `locate-fixed` | `my_location` | `location.fill` |
| `ui-report.svg` | reportar | botão laranja | `message-square-warning` | `add_alert` | `exclamationmark.bubble.fill` |
| `ui-layers.svg` | camadas | sheet de POI | `layers` | `layers` | `square.3.layers.3d` |
| `ui-sound-on.svg` | som normal | alternador de som | `volume-2` | `volume_up` | `speaker.wave.3.fill` |
| `ui-sound-alerts.svg` | só alertas | alternador de som | `bell-ring` | `notifications_active` | `bell.badge.fill` |
| `ui-sound-mute.svg` | mudo | alternador de som | `volume-x` | `volume_off` | `speaker.slash.fill` |
| `ui-search.svg` | busca | campo "Para onde?" | `search` | `search` | `magnifyingglass` |
| `ui-mic.svg` | microfone | busca por voz | `mic` | `mic` | `mic.fill` |
| `ui-settings.svg` | configurações | aba/painel | `settings` | `settings` | `gearshape.fill` |

### Navegação

| Arquivo | Semântica | Uso | Lucide | Material | SF Symbols |
|---|---|---|---|---|---|
| `nav-turn-left.svg` | virar à esquerda | banner de manobra | `corner-up-left` | `turn_left` | `arrow.turn.up.left` |
| `nav-turn-right.svg` | virar à direita | banner | `corner-up-right` | `turn_right` | `arrow.turn.up.right` |
| `nav-straight.svg` | seguir em frente | banner | `arrow-up` | `straight` | `arrow.up` |
| `nav-roundabout.svg` | rotatória | banner | `rotate-cw` | `roundabout_right` | `arrow.trianglehead.2.clockwise.rotate.90` |
| `nav-arrive.svg` | chegada | banner final, cartão | `flag` | `flag` | `flag.fill` |
| `nav-u-turn.svg` | retorno | banner | `undo-2` | `u_turn_left` | `arrow.uturn.left` |
| `status-speeding.svg` | excesso de velocidade | velocímetro | `gauge` | `speed` | `gauge.with.dots.needle.67percent` |

## Regras de uso

1. **Um ícone, uma semântica.** Não reutilize `hazard-generic` para POI nem `ui-report` para perigo.
2. **Ícone não é rótulo.** Controle só com ícone precisa de nome acessível e, em navegação, tooltip/aria.
3. **Cor não é o único canal.** Combine glifo, forma e contorno; `hazard-police` e `hazard-generic` diferem
   por forma, não só por cor.
4. **Não altere o `viewBox`.** Escale pelo container.
5. **Não copie paths** de Waze/Organic Maps; se precisar de um ícone novo, desenhe no mesmo grid de 24,
   traço 2, e registre aqui.
6. **Plataforma nativa** pode usar o símbolo nativo equivalente; o que não pode variar é a semântica e o
   estado (ligado/desligado, alerta/normal).

## Adicionando um ícone

1. Desenhe em grid 24×24, traço 2, `currentColor`, sem preenchimento.
2. Use nome `<grupo>-<semantica>.svg` em kebab-case.
3. Adicione a linha neste catálogo com o mapeamento nas três plataformas.
4. Adicione ao `preview.html`.
5. Verifique contraste: o glifo precisa alcançar 3:1 contra o fill do pino e o pino 3:1 contra o mapa
   (tokens em [`../../DESIGN_TOKENS.md`](../../DESIGN_TOKENS.md) §5).

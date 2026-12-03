# PROMPT COMPLETO — App de GPS customizado no estilo Waze

Cole este documento inteiro em uma IA de código (Claude Code, Cursor etc.) e peça: "Implemente este app seguindo os marcos, começando pelo Marco 1."

---


# App de GPS customizado no estilo Waze

Você é um engenheiro mobile sênior + designer de produto. Sua tarefa é construir (ou continuar construindo) um app de navegação GPS pessoal e customizado, cuja interface e comportamento seguem o Waze. Este skill é a especificação. Leia este arquivo inteiro e depois leia **todos** os arquivos de `references/` antes de escrever código, porque cada um cobre uma tela ou camada diferente e as telas dependem umas das outras.

> **Nota de confiança.** Esta especificação foi escrita a partir do conhecimento geral sobre o Waze, não de uma gravação de tela. Posições exatas de botões, textos e sons mudam entre versões do Waze. Onde aparecer **[Sugestão]**, o valor (tempo, distância, cor, tolerância) é uma recomendação de implementação, não uma cópia exata do Waze. O usuário pode ajustar tudo.

## Mapa de arquivos

| Arquivo | Conteúdo |
|---|---|
| `references/01-tela-inicial.md` | Mapa inicial, botões, campo "Para onde?", tela de busca, voz, gestos |
| `references/02-planejar-viagem.md` | Pré-visualização de rotas, botão Ir, sair mais tarde, paradas, opções de rota |
| `references/03-previsoes-e-popups.md` | ETA, classificação de trânsito, todos os popups e botões de confirmação, fluxo de reportes |
| `references/04-acompanhamento-viagem.md` | Tela de navegação: banner de manobra, faixas, barra inferior, velocímetro, limite, excesso de velocidade, chegada |
| `references/05-sons-e-animacoes.md` | Voz, sons, hápticos, animações com durações e easing |
| `references/PROMPT_COMPLETO.md` | Tudo acima concatenado em um único texto para colar em qualquer IA/IDE |

## Antes de começar

1. Se o usuário não disse a plataforma, faça **uma única pergunta**: "Quer app nativo (Flutter / React Native) ou protótipo web (PWA)?". Se ele não responder, use **PWA** (HTML + JS), porque roda no celular sem build e valida a UI rápido.
2. Stack padrão sugerida:
   - Mapa: MapLibre GL (gratuito) com tiles vetoriais (MapTiler/OSM). Alternativa: Mapbox GL.
   - Rotas: Valhalla ou OSRM (open source) ou Google Directions / Mapbox Directions. Precisa devolver: polilinha, passos (manobras), duração, distância e, idealmente, duração com trânsito e rotas alternativas.
   - Busca: Nominatim / Photon / Mapbox Geocoding / Google Places.
   - Voz: Web Speech API (`speechSynthesis`) no PWA; `flutter_tts` ou `react-native-tts` no nativo. Reconhecimento de voz: `SpeechRecognition` / `speech_to_text`.
   - Sons curtos: arquivos .wav/.mp3 gerados (ver `05-sons-e-animacoes.md`) tocados por Web Audio / `audioplayers`.
   - Geolocalização: `watchPosition` (PWA) ou `geolocator` (Flutter), com `enableHighAccuracy`.
   - Reportes da comunidade: opcional. Para uso pessoal, guardar localmente (IndexedDB/SQLite) e deixar pronto o contrato para um backend futuro.
3. Nunca bloqueie a entrega por falta de API key. Use um arquivo `config.js` com chaves vazias e um modo **mock** (rota fixa e GPS simulado ao longo da polilinha) para o app funcionar e ser testado sem chaves nem estrada.

## Máquina de estados do app

```
HOME ──(toca "Para onde?")──▶ SEARCH ──(escolhe destino)──▶ ROUTE_PREVIEW
   ▲                                                         │  ├─ ADD_STOP (volta ao SEARCH em modo parada)
   │                                                         │  ├─ LEAVE_LATER (sheet de horário)
   │                                                         │  └─ ROUTE_OPTIONS (sheet)
   │                                                         ▼ (toca "Ir")
   └──────(encerra / chega)──── ARRIVED ◀──── NAVIGATING ◀───┘
                                              │  ├─ REPORT (grade de reportes)
                                              │  ├─ MENU_VIAGEM (painel da barra inferior)
                                              │  ├─ REROUTING (automático)
                                              │  └─ POPUPS (sobrepostos, nunca trocam o estado)
```

Regras gerais de UX (valem em todas as telas):
- **Uso com uma mão e em movimento**: alvos de toque ≥ 48 dp, preferencialmente 56 dp na navegação; texto da manobra ≥ 28 sp; nada de digitação durante a viagem (use voz).
- **Popups nunca cobrem** o banner de manobra nem o velocímetro. Eles aparecem como cartões na faixa inferior-central, acima da barra de ETA.
- **Dia/Noite automático** por horário local do pôr do sol (ou sensor de luz). Paletas em `04-acompanhamento-viagem.md`.
- **Tudo que expira** (popups, countdown) tem anel/barra de progresso visível e **ação padrão segura** (ignorar, nunca confirmar sozinho algo destrutivo).
- Mantenha a tela acesa durante a navegação (`WakeLock` / `wakelock`).
- Estado de **offline / sem GPS** sempre comunicado com faixa fina no topo, nunca com modal.

## Ordem de implementação recomendada (entregue em marcos testáveis)

1. **Marco 1 – Mapa + posição**: mapa fullscreen, marcador do veículo, recentralizar, dia/noite.
2. **Marco 2 – Busca**: tela de busca, favoritos Casa/Trabalho, recentes, autocomplete.
3. **Marco 3 – Pré-visualização**: múltiplas rotas, bolhas de tempo, cartão inferior, botão Ir.
4. **Marco 4 – Paradas**: adicionar, reordenar, remover, recálculo.
5. **Marco 5 – Navegação**: banner, faixas, barra de ETA, seguir polilinha, rerrotear ao desviar.
6. **Marco 6 – Velocímetro e limite**: velocidade em tempo real, placa de limite, estados de excesso e som.
7. **Marco 7 – Voz e sons**: instruções por distância, alertas, ducking de áudio.
8. **Marco 8 – Reportes e popups**: grade de reportes, "Ainda está lá?", alerta de radar, rota mais rápida.
9. **Marco 9 – Chegada, compartilhar ETA, viagens planejadas, configurações.**

Ao final de cada marco: rode o app no modo mock, descreva em 3 linhas o que o usuário vê e o que falta.

## Entregáveis

- Código organizado por tela (`home/`, `search/`, `route_preview/`, `navigation/`, `report/`, `settings/`) + `services/` (location, routing, geocoding, tts, audio, storage).
- Um `DESIGN_TOKENS` (cores, raios, espaçamentos, tipografia, durações de animação) em um único arquivo, para o usuário personalizar a aparência sem mexer na lógica.
- Um `README` curto com como rodar, como colocar as chaves e como ligar o modo mock.
- Lista do que foi implementado vs. o que ficou como "pendente" por falta de backend.

## Como responder ao usuário

Fale em português do Brasil. Seja direto, mostre o que foi feito por marco e pergunte apenas o que bloqueia. Não invente funcionalidades do Waze que dependem da comunidade/servidor dele (rede de Wazers, preços de combustível em tempo real, tráfego colaborativo): deixe como interfaces/mocks claramente marcados.

---

# 01 · Tela inicial (HOME) e busca

## Índice
1. Visão geral e layout
2. Cada elemento da tela inicial
3. Camadas do mapa (o que é desenhado)
4. Gestos
5. Cartões inteligentes
6. Tela de busca ("Para onde?")
7. Busca por voz
8. Toque longo no mapa
9. Estados especiais

---

## 1. Visão geral e layout

Retrato, mapa em tela cheia (sem barra de título). Quase todos os controles são **sobrepostos** ao mapa, com fundo branco (dia) ou cinza-grafite (noite), cantos bem arredondados e sombra suave, para que fiquem legíveis sobre qualquer cor de mapa.

```
┌────────────────────────────────────┐
│ (A) Perfil              (B) Som    │  ← topo
│                         (C) Camadas│
│                                    │
│            MAPA                    │
│       (marcador do veículo)        │
│                                    │
│                         (D) Recentrar (só se mapa foi arrastado)
│                         (E) Reportar │
│ ┌────────────────────────────────┐ │
│ │ 🔍  Para onde?              🎤 │ │  ← (F) campo de busca
│ └────────────────────────────────┘ │
│  [🏠 Casa]  [💼 Trabalho]  [★ ...] │  ← (G) atalhos
└────────────────────────────────────┘
```

> Posição exata varia no Waze conforme a versão. O importante é manter: perfil no canto superior esquerdo, busca "Para onde?" embaixo (alcance do polegar), reportar no lado direito.

## 2. Cada elemento

**(A) Botão Perfil / "Meu Waze"** — círculo 44 dp, canto superior esquerdo, mostra o **avatar de humor** escolhido (carinha). Badge vermelho com número se houver notificações. Toque abre o menu lateral: Perfil e pontos, Meus lugares (Casa, Trabalho, Favoritos), Viagens planejadas, Compartilhar localização, Configurações, Ajuda. Animação: o menu desliza da esquerda (250 ms, ease-out) com o mapa escurecendo 40%.

**(B) Botão Som** — círculo 44 dp. Ícone de alto-falante com 3 estados que alternam a cada toque: 🔊 *Som normal* (voz + alertas), 🔔 *Só alertas* (apenas radar/polícia/perigo), 🔇 *Mudo*. Ao trocar, aparece um toast de 1,5 s: "Som ligado", "Somente alertas", "Mudo".

**(C) Camadas / filtros** *(opcional)* — abre mini-sheet com chips liga/desliga: Trânsito, Polícia, Radares, Perigos, Postos, Outros motoristas.

**(D) Recentralizar** — círculo com ícone de mira/bússola. **Só aparece** depois que o usuário arrasta o mapa. Toque: câmera volta ao veículo (voo de 500 ms) e reativa o modo "seguir". Se o usuário não tocar, volta sozinho após 10 s [Sugestão] durante a navegação; na HOME não volta sozinho.

**(E) Reportar** — botão circular 56 dp, cor de destaque (laranja/amarelo), ícone de balão com triângulo de alerta. Toque abre a grade de reportes (ver `03`). Também funciona na HOME.

**(F) Campo "Para onde?"** — barra branca de 56 dp de altura, cantos 28 dp, largura total menos 16 dp de margem, colada acima da barra de navegação do sistema. Lupa à esquerda, texto-guia cinza "Para onde?", microfone à direita. **Qualquer toque** (barra inteira) abre a tela de busca com o teclado já aberto. Toque no microfone abre direto a busca por voz.

**(G) Atalhos** — chips logo acima ou abaixo do campo:
- **Casa** e **Trabalho**: se já cadastrados, mostram nome/rua curta e, quando há trânsito, o tempo ("23 min"). Toque = vai direto para a pré-visualização de rota (pula a busca). Se não cadastrados, o chip diz "Definir Casa" e abre a busca em modo "salvar endereço".
- **Favoritos recentes** e **destinos frequentes**: até 2 chips extras.

## 3. Camadas desenhadas no mapa

1. **Mapa-base** limpo, baixo contraste, para destacar rota e alertas. Texto de ruas legível em zoom ≥ 15.
2. **Trânsito** colorido sobre as ruas (linha 4–6 px ao longo da via): sem cor = fluido; **laranja** = lento; **vermelho** = muito lento; **vermelho-escuro** = parado. Trechos com trânsito pulsam levemente (opacidade 0,8↔1,0 a cada 1,5 s) [Sugestão].
3. **Marcador do veículo** — ícone do veículo escolhido (carro, moto, caminhonete…) visto de cima, com **seta de direção** e um **círculo azul translúcido de precisão do GPS** (raio = precisão em metros). Parado: círculo "respira" (escala 1,0↔1,15, 2 s). Em movimento: o ícone gira suavemente para o rumo.
4. **Outros motoristas** (se houver backend): carinhas pequenas (humor) sobre as vias; deslizam suavemente entre atualizações.
5. **Alertas da comunidade** (ícones 28 dp): polícia (boné/viatura azul), radar (câmera), acidente, perigo na pista, carro parado, buraco, trânsito, clima. Com número pequeno de confirmações quando > 1.
6. **Pinos de destino/favoritos**.

## 4. Gestos

| Gesto | Resultado |
|---|---|
| Arrastar 1 dedo | Move o mapa; aparece botão (D) |
| Pinça | Zoom (animação inercial) |
| 2 dedos girando | Rotaciona; toque na bússola volta ao norte |
| 2 dedos para cima/baixo | Inclina a câmera (0°–60°) |
| Toque duplo | Zoom in; toque duplo com 2 dedos = zoom out |
| Toque simples em ícone | Abre cartão do alerta/local |
| Toque longo | Solta pino (ver seção 8) |

Modo padrão parado: **norte para cima**. Em movimento (>5 km/h) vira **direção para cima** com leve inclinação.

## 5. Cartões inteligentes (sugestões proativas)

Cartão flutuante acima do campo de busca, aparece sozinho quando há padrão de rotina (ex.: dias úteis às 17:30 e o usuário costuma ir para Casa):

> **Ir para Casa** · 38 min · trânsito moderado  [Ir]  [✕]

Toque em "Ir" abre direto a pré-visualização. "✕" some e não volta no mesmo dia. Animação: sobe 16 dp com fade-in (250 ms).

## 6. Tela de busca ("Para onde?")

Abre como tela cheia que sobe de baixo (300 ms). Topo: seta voltar, **campo de texto** com foco automático, botão limpar (✕) quando há texto, microfone.

**Com campo vazio**, de cima para baixo:
1. Linha **Casa** e linha **Trabalho** (ícone, nome, endereço cinza; "Definir" se vazio).
2. **Categorias rápidas** em chips rolando na horizontal: Posto, Comida, Café, Estacionamento, Mercado, Farmácia, Hospital, Hotel, Banco, Shopping. Toque = busca a categoria perto do usuário (ou ao longo da rota, se for parada).
3. **Viagens planejadas** (com data/hora).
4. **Favoritos** (★).
5. **Recentes** (últimos ~20): ícone de relógio, nome, endereço. Deslizar para a esquerda = apagar. Segurar = "Adicionar aos favoritos".
6. Botão **"Escolher no mapa"** (abre mapa com mira central e botão "Selecionar").

**Ao digitar** (autocomplete):
- Debounce 250 ms, mínimo 2 caracteres, cancele requisições antigas.
- Cada resultado: ícone da categoria, **nome em negrito**, endereço em cinza, **distância** à direita ("3,2 km"). Para postos: preço do combustível e bandeira, se houver dados.
- Ordenação: relevância × proximidade × histórico do usuário. Favoritos e recentes que casam com o texto vêm primeiro.
- Aceite **endereço completo, nome de lugar, CEP, "lat, lng"** e Plus Codes.
- Teclado com ação "Buscar"; Enter sem seleção = escolhe o primeiro resultado.
- Sem resultados: "Não encontramos esse lugar. Tente outro nome ou escolha no mapa." + botão Escolher no mapa.

**Ao tocar num resultado**: se estiver no fluxo normal → vai para **ROUTE_PREVIEW** (ver `02`). Se estiver no fluxo "adicionar parada" → abre cartão do local com botão "Adicionar parada". Se estiver em "Definir Casa/Trabalho" → confirma e salva com toast "Casa salva".

## 7. Busca por voz

Toque no microfone: overlay escurecido com círculo pulsante e **onda de áudio animada** que reage ao volume, texto "Pode falar…". Som de "ping" curto de início. Ao detectar silêncio (~1,2 s) transcreve e mostra o texto grande por 600 ms, toca "ping" duplo curto e abre os resultados. Se não entender: "Não entendi. Toque no microfone e tente de novo." Aceite comandos: "Ir para casa", "Ir para o trabalho", "Posto de gasolina mais próximo", "Parar no café depois".

## 8. Toque longo no mapa

Solta um **pino** com animação de queda (200 ms, leve quique). Cartão inferior: endereço reverso, coordenadas, botões **[Ir aqui]** (principal), **[Salvar]**, **[Compartilhar]**, **[Adicionar parada]** se já houver rota.

## 9. Estados especiais

- **Sem sinal de GPS**: faixa no topo "Aguardando sinal de GPS…" e veículo cinza com círculo de precisão grande. Busca continua funcionando; o botão Ir fica desabilitado até haver posição.
- **Sem internet**: faixa "Sem conexão. Usando mapas salvos." Busca limitada a favoritos/recentes.
- **Primeira abertura**: pede permissão de localização com texto explicando o motivo ("para te mostrar no mapa e traçar rotas") antes do diálogo do sistema; pede também permissão de microfone só quando o usuário tocar no microfone pela primeira vez.

---

# 02 · Planejar a viagem (ROUTE_PREVIEW), sair mais tarde e paradas

## Índice
1. O que acontece ao escolher o destino
2. Layout da pré-visualização
3. Rotas alternativas
4. Cartão inferior e botões
5. Opções de rota
6. Sair mais tarde / Chegar às (viagem planejada)
7. Adicionar paradas (fluxo completo)
8. Gerenciar paradas (reordenar, remover, otimizar)
9. Estados de erro

---

## 1. O que acontece ao escolher o destino

Sequência (tudo em ~1 s se houver rede):
1. A tela de busca fecha e o mapa volta com **câmera voando** até enquadrar origem + destino (bounds com padding: 80 dp topo, 280 dp base por causa do cartão).
2. Aparece **skeleton/shimmer** no cartão inferior ("Calculando rotas…") e o botão Ir fica desabilitado.
3. O app pede ao serviço de rotas: origem = posição atual, destino, **alternativas = sim (até 3)**, trânsito atual, preferências (evitar pedágio etc.).
4. As linhas **se desenham animadas** da origem ao destino (600 ms, ease-in-out).
5. O cartão preenche e o botão **Ir** habilita.

## 2. Layout

```
┌────────────────────────────────────┐
│ ←  Seu local  →  Av. Paulista, 1000│  ← cabeçalho (toca no destino = trocar)
│                                    │
│        MAPA com 1–3 rotas          │
│     [27 min]    [31 min]           │  ← bolhas de tempo sobre as linhas
│                                    │
│ ┌────────────────────────────────┐ │
│ │ ━━━ (alça do sheet)            │ │
│ │ 27 min    14,2 km · chega 15:42│ │
│ │ [Mais rápida] [Pedágio R$ 8,90]│ │
│ │ ───────────────────────────    │ │
│ │ 31 min · 12,9 km · +4 min      │ │
│ │ 35 min · 16,0 km · +8 min      │ │
│ │ [+ Parada] [🕒 Sair depois] [⚙]│ │
│ │ [          I R   (azul)      ] │ │
│ └────────────────────────────────┘ │
└────────────────────────────────────┘
```

Elementos no mapa:
- **Origem**: ponto azul (posição do veículo).
- **Destino**: pino vermelho com bandeirinha, nome do local em etiqueta.
- **Paradas**: pinos **numerados** (1, 2, 3…) em azul-escuro, na ordem de visita.

## 3. Rotas alternativas

- **Rota selecionada**: azul forte (#2F80ED ou similar), 8 dp de espessura, contorno escuro 2 dp, desenhada por cima.
- **Alternativas**: cinza-azulado claro, 6 dp, atrás.
- Cada rota tem uma **bolha** (pílula) flutuante no ponto médio com o tempo: "27 min". Na selecionada, a bolha é azul com texto branco; nas outras, branca com texto cinza e a diferença ("+4 min").
- **Tocar numa linha ou na bolha** troca a seleção: a linha escolhida passa para frente e vira azul (200 ms), a anterior vira cinza, o cartão inferior atualiza com a mesma transição e a câmera não se mexe.
- A **mais rápida** recebe etiqueta "Mais rápida". Outras etiquetas possíveis: "Menos trânsito", "Sem pedágio", "Mais curta".
- Ícones sobre a rota quando existirem: **$** pedágio, **balsa**, **obra**, **radar**, **trânsito pesado** (trecho colorido laranja/vermelho dentro da linha azul).

## 4. Cartão inferior (bottom sheet) e botões

Sheet com 3 alturas: **colapsado** (só tempo + Ir), **médio** (padrão: lista de rotas + botões), **expandido** (passo a passo e paradas). Arrastar a alça alterna.

Conteúdo da rota selecionada:
- **Tempo total** em fonte grande: "27 min" (ou "1 h 05 min"). Cor do número conforme trânsito: verde/azul = leve, laranja = moderado, vermelho = pesado (regra em `03`).
- Linha secundária: **distância** e **hora de chegada** ("chega às 15:42").
- **Tags**: Mais rápida, Pedágio R$ x, Trânsito intenso, Balsa, Rua não pavimentada.
- Lista das outras rotas, cada linha: tempo, distância, diferença para a melhor.

Botões:
| Botão | Ação |
|---|---|
| **Ir** (grande, azul, largura total, 56 dp) | Inicia a navegação com a rota selecionada (ver `04`). Som "ding" de início, o sheet desce e o banner de manobra entra por cima. |
| **+ Adicionar parada** | Abre a busca em modo parada (seção 7). |
| **🕒 Sair depois** | Abre seletor de horário (seção 6). |
| **⚙ Opções de rota** | Abre sheet de preferências (seção 5). |
| **★ Salvar** | Salva destino nos favoritos. |
| **Compartilhar** | Gera link/texto com destino e ETA. |
| **← voltar** | Cancela e volta à HOME (mapa mantém posição). |

## 5. Opções de rota (sheet)

Interruptores: Evitar pedágios · Evitar rodovias · Evitar balsas · Evitar estradas de terra · Evitar trechos difíceis/íngremes (opcional). Tipo de veículo (Carro / Moto / Caminhão / Táxi) que muda restrições e o ícone. Ao mudar qualquer opção, **recalcula** na hora com shimmer. Botão "Aplicar".

## 6. Sair mais tarde / Chegar às

Sheet com duas abas: **"Sair às"** e **"Chegar às"**.
- Roda (wheel) de data e hora, passo de 5 min.
- Abaixo, **gráfico de barras** com a duração prevista por horário (ex.: de 30 em 30 min nas próximas 3 h), barras coloridas (verde → vermelho). A barra do horário escolhido fica destacada; tocar numa barra seleciona o horário.
- Texto-resumo: "Saindo às 17:30, a viagem leva cerca de 41 min e você chega às 18:11."
- Botão **"Definir"** salva em **Viagens planejadas**. Mostra toast "Viagem planejada". Uma **notificação "Hora de sair"** dispara com antecedência = duração prevista atualizada + margem (padrão 10 min) [Sugestão].
- Se o usuário tocar "Ir" mesmo com horário futuro, pergunta: "Iniciar agora ou aguardar?" 

## 7. Adicionar paradas (fluxo completo)

1. Na pré-visualização toque **"+ Adicionar parada"**.
2. Abre a **tela de busca em modo parada** (título "Adicionar parada"). Além do autocomplete normal, mostra no topo **"Ao longo da rota"** com categorias: Posto, Café, Comida, Estacionamento, Mercado, Farmácia, Banheiro. Cada resultado dessa lista traz o **desvio** ("+3 min", "+1,2 km") e, para postos, o preço do combustível. Ordene por menor desvio.
3. Toque num resultado → **cartão do local** (nome, endereço, desvio, horário de funcionamento "Aberto até 22:00", se houver) com botão **[Adicionar parada]** e **[Cancelar]**.
4. Ao confirmar: animação do pino caindo no mapa, rota **recalcula** (shimmer 0,5–1 s) passando por ele.
5. O cartão inferior passa a mostrar a **lista de pontos**:
   ```
   ● Seu local
   ① Posto Shell – Av. Brasil     chega 15:10 · 12 min
   ② Café Central                 chega 15:35 · +5 min de parada
   ⚑ Av. Paulista, 1000           chega 16:12
   ```
   Total em destaque: "1 h 12 min · 42 km · chega 16:12".
6. Cada trecho (perna) é calculado separadamente; o tempo de cada parada pode ser definido (0 / 5 / 10 / 15 / 30 min) tocando no "+5 min" [Sugestão]; ele entra no ETA final.
7. Repita para mais paradas. Limite sugerido: **5 paradas** [Sugestão; o Waze permite várias, o limite varia]. Ao atingir: toast "Máximo de paradas atingido".
8. **Durante a viagem**, o mesmo botão existe no painel da barra inferior (ver `04`): a parada é inserida e a rota recalculada sem sair da navegação. Se houver recomendações ao longo da rota, mostram o desvio em minutos.

## 8. Gerenciar paradas

- **Reordenar**: alça "≡" à direita de cada parada; arrastar com feedback háptico leve; recalcula ao soltar. Origem e destino final são fixos (o destino final pode ser trocado tocando nele).
- **Remover**: "✕" ou deslizar para o lado; recalcula. Remover a última parada não cancela a rota.
- **Otimizar ordem** (opcional): botão "Otimizar ordem das paradas" resolve a menor rota entre elas (nearest neighbor + 2-opt para até 5 pontos). Mostra "Economiza 11 min" antes de aplicar, com [Aplicar]/[Manter].
- **Parada atingida** (durante navegação): ao chegar a ~40 m do pino da parada ou ficar parado ≥ 20 s dentro de 100 m, tocar chime e mostrar cartão "Você chegou em *Café Central*" com **[Continuar]** (principal) e **[Encerrar viagem]**. Se ignorar por 15 s, **continua automaticamente** para o próximo ponto. A parada é riscada da lista.

## 9. Estados de erro

| Situação | Mensagem | Ação |
|---|---|---|
| Sem rota possível | "Não encontramos uma rota até esse destino." | Botão "Escolher outro destino" |
| Destino muito distante (> limite do serviço) | "Destino muito distante. Divida a viagem em paradas." | Abre busca de parada |
| Sem internet | "Sem conexão. Não foi possível calcular a rota." | "Tentar de novo" |
| GPS fraco | "Aguardando sinal de GPS…" | Ir desabilitado |
| Parada fora da malha viária | "Não conseguimos chegar a essa parada de carro." | Escolher outro ponto próximo |

---

# 03 · Previsões, botões de confirmação e popups

## Índice
1. Como as previsões funcionam (ETA, trânsito, atraso)
2. Anatomia padrão de um popup
3. Catálogo de popups (gatilho, texto, botões, tempo, som, animação)
4. Fluxo de reportes (botão Reportar)
5. Pontuação e feedback positivo
6. Regras de fila e prioridade

---

## 1. Previsões

**ETA (hora de chegada)** = hora atual + duração restante (com trânsito) + tempo das paradas futuras.
- Recalcule a cada **60 s** e sempre que a posição sair da rota, entrar em trecho de trânsito novo, ou o serviço enviar novo tempo.
- Mostre mudança suavemente: o número da hora faz "roll" (rolagem vertical 250 ms) em vez de trocar seco.
- Se o ETA muda ≥ 3 min, cor do tempo muda e pode disparar popup de rota mais rápida.

**Classificação do trânsito da rota** (razão = duração com trânsito ÷ duração sem trânsito) [Sugestão]:
| Razão | Rótulo | Cor do tempo |
|---|---|---|
| < 1,15 | Trânsito leve | Verde/azul |
| 1,15 – 1,40 | Trânsito moderado | Laranja |
| > 1,40 | Trânsito pesado | Vermelho |

**Atraso por trecho**: o servidor/serviço devolve segmentos com velocidade atual vs. livre. Trecho < 60% da velocidade livre = laranja, < 35% = vermelho, < 15% = vermelho-escuro.

**Mensagem de atraso à frente**: "Trânsito parado à frente · +9 min" (cartão topo-lateral ou faixa sobre a barra de ETA).

## 2. Anatomia padrão de um popup

Cartão branco (noite: grafite) de cantos 20 dp, largura = tela − 24 dp, sombra, ancorado **acima da barra de ETA** (ou, na HOME, acima do campo de busca). Estrutura:

```
┌──────────────────────────────────────┐
│ [ícone 40dp]  Título (bold 18sp)     │
│               Detalhe (14sp, cinza)  │
│  [ botão secundário ] [ BOTÃO PRIMÁRIO ] │
│  ▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔ barra de tempo ▔▔▔ │
└──────────────────────────────────────┘
```
- **Entrada**: sobe 24 dp + fade-in, 250 ms, ease-out. **Saída**: desce + fade-out, 180 ms.
- **Barra/anel de tempo** (2–3 dp) diminui até acabar; ao fim, popup some com a **ação padrão** definida.
- Botões ≥ 56 dp de altura; primário preenchido, secundário só texto/contorno.
- Em navegação, **nunca** cobre o banner de manobra, o velocímetro nem o limite.

## 3. Catálogo de popups

### 3.1 Rota mais rápida encontrada
- **Gatilho**: durante a viagem, uma alternativa economiza ≥ 2 min (ou ≥ 5% do tempo restante) [Sugestão].
- **Visual**: a rota alternativa aparece no mapa em cinza com bolha "−6 min". Popup: **"Rota mais rápida disponível · Economiza 6 min"**.
- **Botões**: **[Sim, trocar]** (primário) e **[Não]**.
- **Tempo**: 10 s com barra regressiva. **Ação padrão ao expirar: manter a rota atual** (não troca sozinho).
- **Som**: tom ascendente curto + voz "Rota mais rápida encontrada. Economiza 6 minutos." (configurável).
- Ao aceitar: rota nova desenha animada (500 ms), voz "Rota atualizada", ETA faz roll.

### 3.2 "Ainda está lá?" (confirmação de alerta)
- **Gatilho**: ao passar (a < 300 m) de um alerta reportado por alguém (polícia, acidente, perigo, radar móvel, carro parado, trânsito).
- **Popup**: ícone do alerta + **"Polícia à frente · Ainda está lá?"**
- **Botões**: **👍 Sim** e **👎 Não está** (grandes, lado a lado, ícones + texto).
- **Tempo**: 6 s. Ao expirar: some sem votar.
- **Resposta**: "ping" suave + mini toast "Obrigado!" com **+pontos** animado (número sobe e some, 800 ms). O voto aumenta ou diminui a confiança do alerta; vários "Não" removem o alerta.

### 3.3 Aviso de radar / lombada / fiscalização
- **Gatilho**: radar fixo ou móvel reportado a 500 m, 300 m e 150 m [Sugestão].
- **Visual**: ícone de câmera no mapa pisca (escala 1,0→1,2→1,0, 600 ms, em loop); cartão pequeno no topo-lateral: **"Radar · 300 m · Limite 60"**, a distância regride em tempo real.
- **Cores**: se a velocidade atual > limite, o cartão e o velocímetro ficam **vermelhos** (ver `04`).
- **Som**: bip duplo de alerta + voz "Radar à frente".

### 3.4 Polícia / perigo / acidente à frente (alerta passivo)
- **Gatilho**: alerta a 800 m e 300 m na rota.
- **Visual**: ícone destacado, cartão topo-lateral com tipo e distância.
- **Botões**: nenhum (é informativo). O "Ainda está lá?" vem depois, ao passar.
- **Som**: tom de atenção + voz ("Polícia reportada à frente").

### 3.5 Início de trânsito pesado
- **Gatilho**: rota atual entra em trecho vermelho/vermelho-escuro à frente.
- **Texto**: "Trânsito pesado à frente · +12 min" + botão **[Ver alternativas]**.
- **Som**: tom suave + voz (opcional).

### 3.6 Recalculando (desvio da rota)
- **Gatilho**: posição a > 40 m da rota por > 3 s [Sugestão].
- **Visual**: faixa no banner "Recalculando…" com spinner; a linha azul antiga fica cinza por 300 ms e a nova desenha.
- **Som**: tom descendente curto + voz "Recalculando".

### 3.7 Pedágio à frente
- **Gatilho**: 3 km e 1 km antes de praça de pedágio na rota.
- **Texto**: "Pedágio à frente · R$ 8,90" (se houver tabela).
- **Botões**: **[Evitar pedágio]** (recalcula sem) e **[OK]**. Tempo: 8 s.

### 3.8 Parada atingida
- Ver `02` §8: **[Continuar]** / **[Encerrar viagem]**, 15 s, ação padrão = continuar.

### 3.9 Chegada ao destino
- **Gatilho**: a < 50 m do destino ou parado dentro de 100 m.
- **Texto**: "Você chegou!" + nome do destino.
- **Botões**: **[Concluir]**, **[Procurar estacionamento]** (busca perto do destino) e **[Compartilhar chegada]**.
- **Som**: chime ascendente + voz "Você chegou ao seu destino".
- Ver animação em `05`.

### 3.10 Encerrar navegação (confirmação)
- Toque no X/Encerrar no painel: "Encerrar a viagem?" **[Encerrar]** (vermelho) / **[Continuar]**. Sem timeout; precisa de toque.

### 3.11 Passageiro vs. motorista
- Se o usuário interagir com a tela em velocidade > 15 km/h tentando algo que exige digitação: "Você é o passageiro?" **[Sou passageiro]** / **[Cancelar]**. Ao confirmar, libera teclado.

### 3.12 Perda de GPS
- Faixa no topo "Sinal de GPS fraco". Por mais de 10 s: veículo vira cinza e a posição estimada continua pela polilinha (dead reckoning por velocidade/rumo) por até 30 s. Ao voltar: faixa some.

### 3.13 Sem internet
- Faixa "Sem conexão" (laranja). Navegação continua com a rota já baixada; reportes e recálculo ficam indisponíveis. Reportes **não** são enfileirados (como no Waze): o botão Reportar mostra "Sem conexão".

### 3.14 Hora de sair (viagem planejada)
- Notificação push: **"Hora de sair para Trabalho · 38 min até lá"** com ação **[Iniciar]**.

### 3.15 Permissões
- Localização negada: tela cheia explicativa com botão "Abrir configurações".
- Microfone negado: busca por voz some o microfone e mostra dica.

## 4. Fluxo de reportes (botão Reportar)

1. Toque no botão laranja → **grade 3×3** sobe de baixo (250 ms), fundo escurecido:
   - Trânsito · Polícia · Acidente
   - Perigo · Radar · Via fechada
   - Problema no mapa · Posto/preço · Chuva/clima
2. Categorias com subtipos abrem segunda grade:
   - **Trânsito**: Moderado / Pesado / Parado
   - **Polícia**: Visível / Escondida / Do outro lado
   - **Acidente**: Leve / Grave / Do outro lado
   - **Perigo**: Objeto na pista / Buraco / Animal / Carro parado / Pista escorregadia / Semáforo quebrado
   - **Radar**: Fixo / Móvel / Lombada eletrônica / Sinal vermelho
3. Ao escolher: o app grava **posição + rumo + hora + tipo** e fecha a grade com animação (ícone "voa" até o mapa e fixa). Toast **"Obrigado!"** + pontos. Som "ping" ascendente.
4. Durante a viagem, a grade é grande e legível, **ícones 72 dp**, sem rolagem.
5. Voz: "Diga o tipo de reporte" — o microfone dentro da grade permite "Reportar polícia".
6. Desfazer: toast com **[Desfazer]** por 5 s.

## 5. Pontuação e feedback positivo (opcional)

Pontos por: reportar (+10), confirmar alerta (+5), dirigir (+1 por km). Cada ganho mostra "+10" subindo do botão e some. Avatar/humor pode "evoluir" por nível. Para uso pessoal, pode ficar local.

## 6. Fila e prioridade de popups

Só **um** popup por vez na faixa inferior; os demais entram em fila. Ordem de prioridade (maior primeiro):
1. Recalculando / perda de rota
2. Radar e perigos em < 300 m
3. Chegada / parada atingida
4. Rota mais rápida
5. Pedágio
6. "Ainda está lá?"
7. Trânsito pesado / informativos

Um popup de maior prioridade interrompe o atual (que volta à fila se ainda for relevante). Nunca mostre mais de 3 popups em 30 s [Sugestão], para não distrair.

---

# 04 · Acompanhamento da viagem (NAVIGATING)

## Índice
1. Layout geral e mapa de elementos
2. Câmera e comportamento do mapa
3. Banner de manobra (topo)
4. Orientação de faixas e placas de saída
5. Barra inferior de ETA e painel expandido
6. Botões laterais
7. Velocímetro
8. Placa de limite de velocidade
9. Excesso de velocidade (estados, cores, animações, som)
10. Alertas e ícones no mapa durante a viagem
11. Chegada
12. Paletas dia/noite e tipografia

---

## 1. Layout geral

```
┌────────────────────────────────────┐
│ ┌────────────────────────────────┐ │
│ │ ↱  300 m   Av. Paulista    [faixas] │  ← (1) BANNER DE MANOBRA
│ └────────────────────────────────┘ │
│   Depois: ↰ 1,2 km                 │  ← (2) próxima manobra (mini)
│                         [🔊]       │  ← (6) som
│  ┌──────┐                          │
│  │ Radar│ (cartão de alerta)       │  ← (10) alertas
│  └──────┘                          │
│                                    │
│              ▲ veículo             │  ← (3) posição ~35% da base
│                                    │
│ (7) ┌────┐                [⚠ Reportar]│
│     │ 62 │ km/h                    │  ← (7) velocímetro  
│ (8) ( 60 )  placa de limite        │  ← (8) limite
│ ┌────────────────────────────────┐ │
│ │ ✕   15:42    27 min · 14,2 km ⌃│ │  ← (5) BARRA DE ETA
│ └────────────────────────────────┘ │
└────────────────────────────────────┘
```

## 2. Câmera e comportamento do mapa

- **Direção para cima** (heading-up): o mapa gira para que o sentido do movimento aponte para o topo. Rotação suavizada (filtro low-pass, máx. ~90°/s) para não "tremer".
- **Inclinação** (pitch) 45°–60°, veículo posicionado a ~35% da altura da tela a partir de baixo, para mostrar mais estrada à frente.
- **Zoom dinâmico** conforme a velocidade [Sugestão]:
  | Velocidade | Zoom (nível de mapa) |
  |---|---|
  | 0–20 km/h | 18 |
  | 20–60 km/h | 17 |
  | 60–90 km/h | 16 |
  | > 90 km/h | 15 |
- **Aproximação de manobra**: a < 200 m de uma curva/entrada complexa, zoom aumenta +1 (500 ms) e a câmera inclina menos, para ver o cruzamento; depois da manobra, volta ao zoom normal.
- **Rota**: linha azul forte na frente do veículo; o trecho já percorrido some atrás (fade). A linha termina no pino de destino. Trechos com trânsito aparecem pintados dentro da linha (laranja/vermelho).
- Arrastar o mapa pausa o "seguir" e mostra o botão **Recentralizar**; volta automático em 10 s.
- **Marcador do veículo** desliza entre leituras de GPS (interpolação a 60 fps), nunca "pula". Ele é "encaixado" na polilinha (map-matching) quando o erro < 25 m.
- **Mapa em noite**: troca automática com transição de 1 s.

## 3. Banner de manobra (topo) — ① e ②

**Banner principal** (altura ~96 dp, cor azul-petróleo/azul escuro, texto branco, cantos inferiores arredondados):
- **Esquerda**: **seta da manobra** grande (48 dp), desenhada com o formato real da conversão (virar à direita/esquerda, curva acentuada, retorno, entrada de rotatória com saída numerada, bifurcação, "mantenha-se à direita/esquerda", chegada).
- **Centro**: **distância até a manobra** em fonte grande (32 sp): "300 m", "1,2 km". Abaixo, **nome da rua** ou "em direção a" (16 sp, truncado com reticências).
- **Direita**: **faixas recomendadas** (ver §4) ou número de saída.
- **Barra de progresso fina** na borda inferior do banner enche conforme se aproxima da manobra.
- Quando a distância < 100 m, o número da distância **pulsa** (escala 1,0↔1,08, 500 ms) e o banner fica um tom mais forte.
- **Troca de manobra**: o banner antigo sai deslizando para cima (200 ms) e o novo entra por baixo; a seta faz um "pop".

**Mini-banner** ② logo abaixo (altura 40 dp, semitransparente): "Depois: ↰ 1,2 km", mostra a manobra seguinte quando ela está a < 500 m da atual (evita surpresa em curvas seguidas).

**Estados do banner**:
- *Reto por muito tempo*: seta reta + "Continue por 12 km".
- *Recalculando*: texto "Recalculando…" + spinner.
- *Parada à frente*: ícone de pino numerado + "Parada 1 · Posto Shell".
- *Chegando*: ícone de bandeira + "Destino à esquerda".

## 4. Faixas e placas de saída

- **Faixas**: ícones pequenos (20×36 dp) lado a lado dentro do banner (ou faixa extra abaixo). Faixas corretas em **branco pleno**, as demais a 40% de opacidade. Setas dentro de cada faixa indicam as direções permitidas.
- **Saída de rodovia**: placa verde (padrão BR) com número/nome "Saída 12 · Av. Marginal", exibida no lado direito do banner.
- **Visão de cruzamento** (junction view, opcional): a < 300 m de um entroncamento complexo, uma imagem/ilustração larga sob o banner mostra a via e a faixa correta em destaque.

## 5. Barra inferior de ETA — ⑤

Barra branca/grafite (altura 72 dp, cantos superiores arredondados) colada embaixo:
- **Esquerda — botão X (Encerrar)**: círculo 44 dp. Toque abre confirmação "Encerrar a viagem?" (ver `03` §3.10). Fica protegido contra toque acidental (exige toque + confirmação).
- **Centro — informações**:
  - **Hora de chegada** em destaque: "15:42" (24 sp, bold).
  - Linha menor: "**27 min** · 14,2 km". O tempo restante é colorido pelo trânsito (verde/azul, laranja, vermelho).
  - Se houver paradas: "Próx. parada: Café Central · 8 min".
- **Direita — seta/alça ⌃**: expande o **painel da viagem** (swipe up também funciona).

**Painel expandido** (sheet que sobe ~50% da tela; mapa continua visível atrás):
| Item | O que faz |
|---|---|
| **Visão geral da rota** | Câmera afasta e mostra a rota inteira (botão "Voltar à navegação") |
| **Compartilhar viagem** | Envia link/mensagem com ETA ao vivo para um contato |
| **Adicionar parada** | Busca ao longo da rota com desvio em minutos |
| **Rotas alternativas** | Mostra alternativas com diferença de tempo |
| **Evitar trecho** | Recalcula evitando os próximos 1 km / 2 km / 5 km |
| **Detalhes da rota** | Lista de manobras passo a passo |
| **Sons e voz** | Atalho para o volume e modo de som |
| **Reportar** | Abre grade de reportes |
| **Encerrar viagem** | Botão vermelho (com confirmação) |

## 6. Botões laterais — ⑥

- **Som** (topo-direita abaixo do banner): alterna 🔊/🔔/🔇 com toast.
- **Reportar** (direita, ~metade inferior): círculo laranja 56 dp; abre grade de reportes.
- **Recentralizar**: aparece só quando o mapa foi arrastado.
- **Microfone** (opcional): comandos de voz ("Adicionar parada no posto").
- Todos têm área de toque ≥ 48 dp e ficam fora da faixa do banner e do velocímetro.

## 7. Velocímetro — ⑦

- **Posição**: canto inferior esquerdo, logo acima da barra de ETA.
- **Forma**: círculo/pílula branca (noite: grafite) de ~64 dp, borda sutil, sombra.
- **Conteúdo**: **velocidade atual** em número grande (28–32 sp, bold, fonte tabular para não "dançar") e "km/h" pequeno (10 sp) abaixo.
- **Fonte do dado**: velocidade do GPS (m/s × 3,6), com suavização (média móvel de 3 leituras) e arredondada para inteiro. Abaixo de 3 km/h mostra 0 (evita ruído parado).
- **Unidade**: km/h por padrão; mph configurável (placa de limite muda de estilo).
- **Aparece**: sempre que navegando; opcional na HOME quando > 5 km/h (configurável em "Mostrar velocímetro").
- **Atualização**: a cada leitura de GPS (1 Hz), com transição do número em 150 ms (sem animação de rolagem que atrapalhe a leitura).

## 8. Placa de limite de velocidade — ⑧

- **Posição**: logo acima ou ao lado do velocímetro (esquerda), 56 dp.
- **Estilo Brasil/Europa**: **círculo branco com aro vermelho grosso** e número preto no centro. (Estilo EUA/Canadá: retângulo branco com borda preta, "LIMITE / 60".)
- **Origem do dado**: limite da via (OSM `maxspeed`, serviço de rotas ou base própria). Se desconhecido, a placa **some** (não mostra "0" nem estimativa).
- **Transição**: ao mudar o limite, a placa antiga encolhe/some e a nova entra com um "pop" (escala 0,8→1,05→1,0, 250 ms).
- **Zona escolar / obra / chuva**: placa com ícone adicional pequeno quando houver dado.
- **Limite temporário**: placa com moldura amarela.

## 9. Excesso de velocidade — estados completos

Configurações (padrões [Sugestão]):
- **Mostrar velocímetro**: ligado.
- **Alerta de excesso**: ligado.
- **Tolerância** (margem acima do limite antes de alertar): escolha do usuário — **0, 5, 10 km/h** ou **10%** (padrão: 5 km/h).
- **Som do alerta**: bip / voz "Reduza a velocidade" / desligado.

**Estados do velocímetro** (v = velocidade, L = limite, T = tolerância):

| Estado | Condição | Visual do velocímetro | Placa de limite | Som |
|---|---|---|---|---|
| **Normal** | v ≤ L | Fundo branco, número preto | Normal | — |
| **Atenção** | L < v ≤ L+T | Número laranja, aro âmbar | Normal | — |
| **Excesso** | v > L+T | **Fundo vermelho**, número **branco**, "km/h" branco; leve **pulso** (escala 1,0↔1,06, 600 ms, em loop) | **Pisca** (opacidade 1↔0,5, 500 ms) ou aro vermelho engrossa | Bip de alerta (ver abaixo) |
| **Excesso severo** | v > L+20 km/h (ou +20%) | Igual ao excesso, mas pulso mais rápido (400 ms) e **borda vermelha** pulsando ao redor do velocímetro | Pisca mais rápido | Bip repetido a cada 3 s |
| **Sem limite conhecido** | L desconhecido | Branco normal, **nunca** fica vermelho | Oculta | — |

**Regras de transição**:
- Entrar em Excesso exige estar acima de L+T por ≥ **2 s** (evita falso positivo de GPS). Sair exige estar ≤ L+T por ≥ **1 s**.
- Ao mudar o limite para um valor menor (ex.: 80 → 60), dê **carência de 5 s** [Sugestão] antes de alertar, para o motorista frear.
- Transição de cor: fundo anima branco→vermelho em 200 ms; ao voltar, vermelho→branco em 300 ms.

**Som do excesso**:
- **Primeiro alerta**: bip curto agudo duplo (~1 kHz, 2 × 120 ms, intervalo 80 ms), volume médio.
- **Repetição**: se continuar acima, repete a cada **10 s** (excesso) ou **3 s** (severo); para imediatamente ao voltar ao limite.
- Voz opcional: "Reduza a velocidade" (só na primeira vez por trecho).
- Respeita o modo de som: em *Mudo* não toca; em *Só alertas* **toca** (é alerta).
- Háptico: vibração curta única ao entrar em excesso.

**Radar fixo à frente + excesso**: o cartão de radar também fica vermelho e a voz diz "Radar à frente, reduza a velocidade".

## 10. Alertas e ícones no mapa durante a viagem

Ícones de reporte (28–32 dp) posicionados no mapa **na via**, com número de confirmações quando > 1:
- **Polícia** (viatura/boné) · **Radar** (câmera) · **Acidente** (carros batidos) · **Perigo** (triângulo) · **Carro parado** · **Buraco** · **Trânsito** · **Clima** · **Via fechada** · **Obra**.

Ao se aproximar (< 500 m) o ícone **cresce 20%** e pulsa; um **cartão topo-lateral** (abaixo do mini-banner) mostra tipo + distância regressiva. Toque no ícone abre cartão com hora do reporte ("há 4 min"), confirmações e botões 👍/👎.

**Barra de trânsito à frente** (opcional): faixa vertical fina na lateral esquerda representando a rota restante, colorida por trânsito, com marcadores de alertas; ajuda a ver "onde começa o engarrafamento".

## 11. Chegada

- A ~300 m: zoom aumenta, banner muda para "Destino à direita" com ícone de bandeira.
- A < 50 m / parado: banner vira **"Você chegou!"**; **bandeira xadrez** anima (escala + leve balanço, 800 ms); confete discreto opcional.
- Cartão final com **[Concluir]**, **[Procurar estacionamento]**, **[Compartilhar]**.
- Resumo da viagem (opcional) em 3 linhas: tempo, distância, velocidade média / máxima.
- Ao concluir: câmera volta ao norte-para-cima, zoom 16, estado → HOME.

## 12. Paletas e tipografia (tokens sugeridos)

| Token | Dia | Noite |
|---|---|---|
| `bg-surface` | #FFFFFF | #1F2430 |
| `text-primary` | #1B1F27 | #F2F4F8 |
| `text-secondary` | #6B7280 | #A6ADBB |
| `banner` | #0E4D6B (azul-petróleo) | #0A3447 |
| `route` | #2F80ED | #5AA2FF |
| `route-alt` | #A9B8CC | #5B6B82 |
| `traffic-slow` | #F2994A | #F2994A |
| `traffic-heavy` | #EB5757 | #FF6B6B |
| `traffic-stopped` | #9B1C1C | #C53030 |
| `speeding-bg` | #E02424 | #F05252 |
| `report-btn` | #FFB020 | #FFB020 |
| `success` | #27AE60 | #3DDC84 |

Tipografia: sans-serif geométrica (Inter / Roboto / SF). Números do velocímetro, distância e ETA em **fonte tabular**. Contraste mínimo 4.5:1. Evite animações em loop que consumam bateria (limitar a 30 fps fora do velocímetro).

---

# 05 · Sons, voz, hápticos e animações

## Índice
1. Princípios de áudio
2. Instruções de voz (quando e o que falar)
3. Biblioteca de sons curtos
4. Excesso de velocidade (som)
5. Ducking e interação com música
6. Hápticos
7. Tabela de animações (duração e easing)
8. Como gerar os sons (script)

---

## 1. Princípios de áudio

- **Dois canais lógicos**: *voz* (TTS) e *efeitos* (sons curtos). Cada um com volume próprio nas configurações.
- **Modos de som** (botão no mapa): **Normal** (voz + alertas + efeitos), **Só alertas** (radar, polícia, perigo, excesso de velocidade), **Mudo** (nada, exceto o alerta de segurança opcional).
- **Fila de falas**: nunca duas vozes ao mesmo tempo. Prioridade: recalculando > manobra iminente > radar/perigo > excesso de velocidade > rota mais rápida > informativos. Fala em andamento só é interrompida por prioridade maior; as que ficarem velhas (>5 s e a manobra já passou) são **descartadas**.
- Frases **curtas**; no máximo ~12 palavras. Voz pt-BR, velocidade 1,0–1,1×.

## 2. Instruções de voz

**Distâncias de aviso** conforme a velocidade [Sugestão]:
| Contexto | 1º aviso | 2º aviso | Aviso final |
|---|---|---|---|
| Urbano (< 60 km/h) | 500 m | 200 m | na manobra ("Vire à direita") |
| Estrada (60–90) | 1 km | 400 m | 150 m / "agora" |
| Rodovia (> 90) | 2 km | 800 m | 300 m |

Regra: calcule o gatilho por **tempo** (≈ 30 s, 12 s e 4 s antes da manobra) e converta para a distância pela velocidade atual, em vez de distâncias fixas.

**Modelos de frase** (pt-BR):
- "Em 500 metros, vire à direita na Avenida Paulista."
- "Em 200 metros, vire à direita."
- "Vire à direita." (final)
- "Mantenha-se à esquerda." / "Pegue a saída à direita."
- "Na rotatória, pegue a segunda saída."
- "Faça o retorno assim que possível."
- "Continue por 12 quilômetros." (após a manobra, se o trecho reto > 5 km)
- "Seu destino fica à direita." / "Você chegou ao seu destino."
- "Parada: Café Central, à esquerda."
- "Recalculando." · "Rota atualizada." · "Rota mais rápida encontrada. Economiza 6 minutos."
- Alertas: "Polícia à frente." · "Radar à frente." · "Perigo na pista à frente." · "Acidente à frente." · "Trânsito pesado à frente."
- Excesso (opcional): "Reduza a velocidade."
- Início: "Siga em frente por 300 metros." (ou apenas o primeiro comando)

**Pontos de atenção**: não diga o nome da rua em manobras de 2º aviso (reduz carga); diga em 1º aviso. Em sequência de manobras muito próximas junte: "Vire à direita e, em seguida, à esquerda."

## 3. Biblioteca de sons curtos

Todos em mono, 44,1 kHz, ≤ 600 ms, normalizados (pico −3 dB). Nomes de arquivo sugeridos:

| Arquivo | Quando toca | Descrição |
|---|---|---|
| `go.wav` | Toque em **Ir** | Dois tons ascendentes suaves (C5→G5), tipo "ding-ding" |
| `ping.wav` | Voto/confirmação, microfone abrir | Um tom curto, agudo (A5, 120 ms) |
| `ping_up.wav` | Reporte enviado | Dois tons ascendentes rápidos |
| `ping_down.wav` | "Não está lá" | Dois tons descendentes suaves |
| `alert_soft.wav` | Polícia, perigo, trânsito | Tom médio duplo (E5, 100 ms ×2) |
| `alert_radar.wav` | Radar à frente | Tom duplo mais agudo e insistente |
| `reroute.wav` | Recalculando | Tom descendente curto |
| `route_better.wav` | Rota mais rápida | Tom ascendente positivo, 3 notas |
| `stop_reached.wav` | Parada atingida | Chime suave de 2 notas |
| `arrive.wav` | Chegada | Fanfarra curta ascendente de 3–4 notas |
| `speeding.wav` | Excesso de velocidade | Bip agudo duplo (ver §4) |
| `toggle.wav` | Trocar modo de som | Clique suave |

## 4. Excesso de velocidade (som)

- **Forma**: 2 pulsos de onda senoidal a ~1.000 Hz, 120 ms cada, 80 ms de intervalo, com ataque/decay de 10 ms (sem "clique").
- **Volume**: ~70% do volume de efeitos; **mais alto que a música** (por causa do ducking), mas abaixo do alerta de radar.
- **Repetição**: a cada 10 s enquanto acima de L+T; a cada 3 s se > L+20 km/h; **pára na hora** ao voltar ao limite (cancele o timer).
- **Não tocar** nos primeiros 5 s após queda do limite nem se não houver limite conhecido.
- Opcional: voz "Reduza a velocidade" só no primeiro alerta de cada trecho.
- Visual sincronizado: bip toca no mesmo instante em que o velocímetro fica vermelho e a placa pisca (ver `04` §9).

## 5. Ducking e música

- Ao falar, **abaixe a música em 70%** (duck) e restaure em 400 ms após a fala (fade). Android: `AUDIOFOCUS_GAIN_TRANSIENT_MAY_DUCK`; iOS: `AVAudioSession` com `.duckOthers`. Web: reduza o volume do `<audio>` próprio.
- Sons curtos (<300 ms) **não** abaixam a música; somente a voz e os alertas de radar/excesso.
- Chamada telefônica ativa: fale baixo ou use só sons/hápticos.

## 6. Hápticos

| Evento | Háptico |
|---|---|
| Manobra iminente (< 100 m) | pulso curto leve |
| Excesso de velocidade (ao entrar) | 1 vibração média (80 ms) |
| Radar à frente | 2 pulsos curtos |
| Reporte enviado | 1 toque leve |
| Arrastar parada na lista | tique ao reposicionar |
| Chegada | padrão ascendente curto |

Desative hápticos se o usuário desligar em configurações.

## 7. Animações — tabela

| Elemento | Animação | Duração | Easing |
|---|---|---|---|
| Entrada de tela de busca | Sobe de baixo | 300 ms | ease-out |
| Menu lateral | Desliza da esquerda + escurece fundo | 250 ms | ease-out |
| Câmera ao escolher destino | Voo até enquadrar rota | 700 ms | ease-in-out |
| Desenho da rota | Traça origem→destino | 600 ms | ease-in-out |
| Troca de rota selecionada | Cor + z-order | 200 ms | ease |
| Bolha de tempo | Aparece com escala 0,8→1 | 180 ms | ease-out |
| Pino caindo | Queda + quique leve | 200 ms | cubic-bezier(.3,1.5,.5,1) |
| Sheet inferior | Arrasto com snap em 3 alturas | 250 ms | spring (amortecida) |
| Início da navegação | Sheet desce, banner entra do topo, câmera inclina + zoom | 600 ms | ease-in-out |
| Troca de manobra | Banner sai p/ cima, novo entra de baixo | 200 ms | ease |
| Distância < 100 m | Número pulsa | 500 ms loop | ease-in-out |
| ETA/tempo mudam | "Roll" vertical do dígito | 250 ms | ease-out |
| Veículo | Interpolação de posição/rumo | 1 s (entre leituras) | linear |
| Círculo de precisão (parado) | "Respira" 1,0↔1,15 | 2 s loop | ease-in-out |
| Popup | Sobe 24 dp + fade-in / desce + fade-out | 250 / 180 ms | ease-out / ease-in |
| Barra de tempo do popup | Encolhe | tempo do popup | linear |
| Ícone de radar | Pisca (escala 1,0→1,2→1,0) | 600 ms loop | ease-in-out |
| Excesso de velocidade | Fundo vermelho + pulso 1,0↔1,06 | 200 ms entrada; pulso 600 ms | ease |
| Placa de limite (muda) | Pop 0,8→1,05→1,0 | 250 ms | ease-out |
| "+10 pontos" | Sobe 24 dp e some | 800 ms | ease-out |
| Reporte enviado | Ícone "voa" até o mapa e fixa | 400 ms | ease-in-out |
| Chegada | Bandeira xadrez escala + balanço | 800 ms | spring |
| Recalculando | Linha antiga cinza → nova desenha | 300 + 500 ms | ease |
| Dia ↔ Noite | Cross-fade de estilo do mapa e UI | 1 s | linear |

Boas práticas: respeite "reduzir movimento" do sistema (trocar pulsos por mudança de cor estática); animações de loop só enquanto a tela estiver ativa; use a GPU (transform/opacity) e limite a 60 fps no velocímetro e mapa, 30 fps no resto.

## 8. Como gerar os sons (script)

Se o usuário não tiver arquivos de áudio, gere-os com Python (sem dependências além de `numpy` e `wave`) ou Web Audio no PWA:

```python
import numpy as np, wave

def tone(freq, ms, vol=0.6, sr=44100):
    t = np.linspace(0, ms/1000, int(sr*ms/1000), False)
    env = np.minimum(1, np.minimum(t/0.01, (ms/1000 - t)/0.01))  # ataque/decay 10 ms
    return vol * env * np.sin(2*np.pi*freq*t)

def silence(ms, sr=44100):
    return np.zeros(int(sr*ms/1000))

def save(name, samples, sr=44100):
    data = (np.clip(samples, -1, 1) * 32767).astype(np.int16)
    with wave.open(name, "w") as f:
        f.setnchannels(1); f.setsampwidth(2); f.setframerate(sr)
        f.writeframes(data.tobytes())

save("speeding.wav", np.concatenate([tone(1000,120), silence(80), tone(1000,120)]))
save("go.wav",       np.concatenate([tone(523,120), tone(784,200)]))
save("ping.wav",     tone(880,120))
save("reroute.wav",  np.concatenate([tone(660,120), tone(440,200)]))
save("arrive.wav",   np.concatenate([tone(523,120), tone(659,120), tone(784,120), tone(1047,260)]))
```

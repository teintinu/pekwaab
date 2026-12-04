# Glossário

**Anexo de [`SPECs.md`](SPECs.md).** Um vocabulário único para owner, agentes e código. Um termo usado em
documento, use case, porta ou fixture significa o que este arquivo diz. Em conflito, `SPECs.md` vence;
renomear exige decisão registrada.

Identificadores e nomes de código ficam em inglês; as definições e a comunicação com o owner em português.

---

## 1. Produto e trabalho

| Termo | Definição |
|---|---|
| **Driver** | A pessoa que dirige o veículo. Use "driver", não "user", em texto de produto e de domínio. |
| **Owner** | A pessoa que aprova trabalho e decisões. Faz o stage dos arquivos e escreve a palavra exata `approved`. |
| **Vehicle profile** | O dado de onde todo plano parte: nome, modelo, ícone, fontes de energia, consumo por fonte, nível atual e conectores. |
| **Active vehicle** | O perfil selecionado para planejar e dirigir. Exatamente um por sessão. |
| **Persona** | Arquétipo de motorista com objetivos, veículo e restrições. Deriva cenários de aceitação; **não é conta**. |
| **Milestone** | Fatia testável de entrega, nomeada `Marco n` (Marco 1 a Marco 9). |
| **Work item** | Unidade rastreada de entrega com ID `F<nnn>`, status, branch/worktree, aprovação e handoff. |
| **Acceptance scenario** | Jornada concreta e reproduzível com condições e evidência, com ID estável. `S<n>` simples, `M<n>` médio, `L<n>` grande. |
| **Acceptance evidence** | Artefatos que provam um run: vídeo, log, captura em texto e `report.json` com comparação de GPS e velocidade. |
| **S1** | O único cenário habilitado: Praia das Fontes → Morro Branco, Beberibe-CE, elétrico `car-mg4`, bateria cheia, sem paradas, mesmo país. |
| **Marco** | Entrega vertical. **Nunca** escreva `M1` para milestone: `M1` é o cenário médio 1. |

## 2. Jornada e mapa

| Termo | Definição |
|---|---|
| **Origin** | Primeiro waypoint da viagem; a posição atual, salvo escolha explícita. |
| **Destination** | Waypoint final. |
| **Waypoint** | Ponto ordenado da viagem: origem, parada ou destino. É o supertipo. |
| **Stop** | Waypoint intermediário onde o motorista pretende pausar (carga, combustível, comida, descanso). O destino **não** é parada. |
| **Leg** | Segmento entre dois waypoints consecutivos. Viagem com N paradas tem N+1 legs. |
| **Route** | Caminho com geometria, manobras, distância e duração. Composta de legs. |
| **Trip** | A jornada planejada ou ativa: veículo, waypoints, rota selecionada, previsão e progresso. Use "trip" para a jornada e "route" para o caminho. |
| **Maneuver** | Uma instrução de navegação (virar, entrar, sair de rotatória, chegar), com distância e via. |
| **ETA** | Chegada estimada: hora atual + duração restante + distância. É estimativa, não promessa. |
| **Route option** | Preferência de roteamento (evitar rodovia, pedágio, balsa). Só é oferecida quando o adapter a honra. |
| **Recenter** | Ação de câmera que volta ao veículo e retoma o follow após o motorista arrastar o mapa. |
| **Day/night** | Tema do mapa e da UI: automático pelo pôr do sol local, ou escolha manual dia/noite. Troca de tokens, não de layout. |
| **POI** | Ponto de interesse estático do mapa (posto, carregador, restaurante, estacionamento). **Não** é perigo. |
| **POI layer** | Categoria de POIs desenhada no mapa, com toggle em Settings. |
| **Hazard** | Evento dinâmico de via reportado por motoristas (polícia, acidente, buraco, interdição, radar). **Não** é POI. |
| **Hazard report** | Registro enviado pelo motorista: tipo, posição, rumo, hora de captura e chave de idempotência. |
| **Alert** | Resposta da interface a um perigo próximo. O perigo é o dado; o reporte é a ação; o alerta é a apresentação. |
| **Offline pack** | Dados cacheados de uma área: mapa + perigos + trânsito quando disponíveis, com manifesto, tamanho, hora de download e timestamp de captura. |
| **Coverage corridor** | Regra que define a área do pack: bbox da rota + corredor de 3 km (configurável 1–50). |
| **Cached data** | Dado servido do storage local enquanto a fonte viva não está disponível. Carrega timestamp e nunca é apresentado como vivo. |
| **GPS accuracy** | Raio de incerteza informado pela fonte de localização, em metros, desenhado como círculo ao redor do marcador. |
| **Speed limit** | Limite legal da via em km/h. Desconhecido → placa oculta e velocímetro nunca fica vermelho. |
| **Speeding tolerance** | Margem acima do limite antes do estado de excesso. Configurável; padrão 5 km/h. Transições são fixture, não UI. |
| **Unknown** | Estado de primeira classe que significa dado ausente ou não confiável. **Não** é zero, vazio nem offline. |

## 3. Energia e dinheiro

| Termo | Definição |
|---|---|
| **Energy source** | electric, gasoline, ethanol, diesel ou cng. O veículo declara as fontes; cada uma tem consumo próprio. Flex compartilha um tanque entre gasolina e etanol. |
| **Energy unit** | Unidade canônica por fonte: kWh para eletricidade, litros para líquidos, kg para GNV. |
| **Energy quantity** | Quantidade de energia de uma fonte, na unidade canônica dela. Quantidades de fontes diferentes **nunca** se convertem nem se somam. |
| **Consumption** | Energia média por 100 km de uma fonte. Armazenada canonicamente; convertida só no display. |
| **Energy level** | Quantidade atual na bateria/tanque, por fonte, como percentual da capacidade ou quantidade equivalente. |
| **Charging connector** | Padrão de plugue suportado. O veículo pode ter vários; o plano filtra estações compatíveis por conector e potência. |
| **Price per unit** | Dinheiro cobrado por kWh, litro ou kg em um posto, na moeda do posto. |
| **Regional average price** | Preço de fallback para fonte, região e moeda quando o preço do posto falta. Se também faltar, o custo é desconhecido. |
| **Forecast** | Estimativa pré-viagem: distância, duração, energia por fonte e custo aproximado. Não exige telemetria ao vivo. |
| **Cost** | Dinheiro aproximado da energia de uma viagem/perna. Desconhecido quando falta preço ou taxa. **Nunca** zero por padrão. |
| **Reference currency** | Moeda de exibição escolhida pelo motorista, por código ISO 4217. Todo custo aparece nela. |
| **Manual rate** | Taxa de conversão definida pelo motorista (ex.: 1 BRL = X unidades de referência). v0.0.1 não tem refresh automático. |
| **Money** | Inteiro em unidade menor (centavos) + código ISO 4217. Float e soma entre moedas são proibidos. |
| **Elevation** | Altura em metros. Ganho e perda são entradas obrigatórias de toda estimativa de energia. |
| **Range** | Distância estimada que o veículo ainda percorre com a energia atual, sob o modelo de consumo. Estimativa, não garantia. |

## 4. Dados e sincronização

| Termo | Definição |
|---|---|
| **Telemetry** | Quadros de sensores com timestamp (velocidade, nível, consumo, odômetro), de OBD-II ou sensores do dispositivo. Informa rastreio; não é a previsão. |
| **Idempotency key** | `Idempotency-Key` gerada pelo cliente **na captura** do reporte. Sobrevive a restart e acompanha toda tentativa; replay nunca duplica nem soma confirmação. |
| **Pending queue** | Reportes offline aguardando upload. Sobem do mais antigo; sucesso sai; falha incrementa tentativas. |
| **Upload attempt** | Uma tentativa de entregar um reporte. Após `MAX_UPLOAD_ATTEMPTS` (5), o retry automático para. |
| **Peer swarm** | Troca direta entre nós por WebRTC. O servidor é seed/rendezvous e não vê conteúdo. Núcleo da v0.0.1. |
| **Envelope P2P** | Mensagem JSON canônica assinada (Ed25519) com tópico, tipo, `id`, `ts_ms`, chave de sessão e `sig`; sem conta. |
| **Peer ref** | Alias efêmero (`pr_…`) derivado de HMAC por nó/época/célula. Identifica a sessão; o peer também vê o IP da conexão direta. |
| **Peer ref inválido** | `peer_ref` com formato/época/célula errada ou inexistente; não é encaminhado e conta para o backoff. |
| **Backoff de peer_ref** | Espera exponencial (1, 2, 4, 8, 16 s; teto 300 s) após tentativa inválida. |
| **IP ban** | Bloqueio de 24 h por 5 violações em 10 min; chave `HMAC(IP_HASH_SECRET, ip)`, revogável no admin. |
| **Snapshot comunitário** | Estado de uma `cell`/tópico com `cursor`/`updated_at_ms`; clientes trocam entre si e o BE é apenas mais um peer. |
| **Node** | Instância autenticada e online do app. `node_id` é privado do dono/servidor; TTL e heartbeat. |
| **Seed de rede** | Nó sempre online operado pelo servidor que apresenta peers e encaminha sinalização; não guarda conteúdo efêmero de peer. Os pods comunitários podem persistir dados comunitários. |
| **Seed estático** | Artefatos públicos e imutáveis (tiles, catálogo, assets) em S3 somente leitura; nativo lê direto, PWA via proxy. |
| **Seed swarm** | Peers que anunciam e transferem objetos de seed por WebRTC, reduzindo o egress do S3. |
| **Seed chunk** | Bloco de 16 KiB de um objeto de seed, verificado por hash e reordenado pelo receptor. |
| **Seed hit** | Objeto de seed obtido de um peer em vez do S3; mede o alívio da taxa do MEGA. |
| **Pod comunitário** | Serviço WebRTC always-on independente (`hazard`/`traffic`/`traffic_signal`); valida/persiste no próprio store. |
| **PostGIS** | Extensão do Postgres usada para consultas geográficas dos dados comunitários. |
| **Traffic signal** | Estado de semáforo (`red`/`yellow`/`green`/`unknown`) com fonte, confiança e validade. |
| **Dataset** | Allowlist lógica de seed (`tiles`, `catalog`, `assets`) mapeada para um bucket S3. |
| **Chave S3 read-only** | Credencial que só lê buckets; o boot do servidor prova que escrever/remover falha. |
| **Interest region** | Célula/tópico que o motorista acompanha; armazenada localmente, nunca enviada ao servidor. |
| **Rendezvous** | Consulta por célula/tópico que devolve peers da célula (`peer_ref` + chave + capacidades; o IP aparece no ICE). |
| **SDP** | Offer/answer da sessão WebRTC; gerado pelos clientes e trocado pelo `signal` self-hosted. |
| **STUN** | Servidor que descobre o endereço público (`srflx`) sem relay. |
| **ICE** | Coleta/seleção de pares `host`/`srflx`/`relay`; SDP é self-hosted, ICE usa Cloudflare. |
| **IPv6-first** | Priorizar candidatos/pares IPv6; IPv4 e TURN são fallback. |
| **TURN Cloudflare** | Relay gerenciado pela Cloudflare para NAT/firewall; credencial efêmera emitida pelo BE. |
| **Signaling** | WebSocket que encaminha SDP/ICE; sem fila, sem histórico e sem payload de feature. |
| **Epoch** | Janela de rotação do `peer_ref` (10 min) e do nó. |
| **Schema fingerprint** | Hash constante da definição de schema. Divergência no alpha recria o store; não é migração. |

## 5. Arquitetura

| Termo | Definição |
|---|---|
| **Runtime** | Alvo com domínio próprio: Rust (servidor), TypeScript (PWA), Kotlin (Android), Swift (iOS). |
| **Account** | Identidade OIDC (Google/Apple/Microsoft) que só o servidor conhece; `account_id` opaco. |
| **Server** | Conjunto de serviços mínimos: identidade, diretório, sinalização, TURN broker, seed e pods comunitários. |
| **BE** | Conjunto de serviços always-on do backend; inclui os pods comunitários e não tem API HTTP de feature. |
| **Pool comunitário** | Conjunto de pods WebRTC independentes, cada um com seu store; entram como peers, sem líder. |
| **Database-per-service** | Cada pod tem seu Postgres/Redis; nenhum lê o store do outro e não há replicação entre pods. |
| **Signal catalog** | Ponto/URL/timing do semáforo no Postgres do pod `traffic_signal`. |
| **Signal state** | Cor atual do semáforo, só no Redis do pod `traffic_signal`, TTL 10 min. |
| **Cobertura global** | Pod cobre todas as `cell`/`topic`; `radius_m`/`priority` são dimensões de consulta, não partições. |
| **Ingestão** | Job do pod que baixa/valida/normaliza fonte externa e grava no DB ou S3 + índice. |
| **Object index** | Postgres do serviço `seed` que indexa `dataset/key/sha256/bbox/cell/licença` dos objetos S3. |
| **Domain** | Modelos, regras, use cases e portas de um runtime. Sem I/O, framework, banco, plataforma ou UI. |
| **Use case** | Uma operação de negócio, escrita VerbNoun (`PlanTrip`, `SelectDestination`, `SetVehicle`, `EvaluateSpeedLimit`). Lista entradas, saídas e erros tipados; depende só de portas. |
| **Port** | Interface que o domínio precisa do mundo externo, com doc comment de entradas, saídas, unidades, erros e invariantes. |
| **Adapter** | Implementação concreta de uma porta para uma tecnologia. Traduz; **nunca decide** regra. |
| **Fake** | Adapter em memória determinístico para teste rápido. Emite log estruturado de chamadas para o QA comparar com o real. |
| **Contract test** | Suíte compartilhada que todo adapter de uma porta precisa passar — fake e real. |
| **UI adapter** | Camada de interface de uma tela. Propriedades = entradas ou valores exibidos; métodos = ações de UI. |
| **UI action** | Toque, swipe, tecla ou comando de voz. Conceito de adapter; mapeia para um use case e nunca aparece no domínio. |
| **Behavior contract** | Especificação compartilhada em `spec/`: requisitos, regras, fixtures JSON e cenários Gherkin. |
| **Fixture** | JSON de entrada + saída esperada que prova uma regra. Regra em mais de um runtime tem fixture, e todo runtime a executa no CI. |
| **Drift** | Runtime divergindo de uma fixture compartilhada ou de outro runtime. É teste falhando, não opinião de review. |
| **Decision (`D<n>`)** | Decisão do owner com data, resposta e palavras dele. |
| **ADR** | Architecture Decision Record em `docs/adr/`, para escolhas difíceis de reverter. |
| **Prototype** | PWA descartável da fase de requirements (D9) com testes Playwright. Valida a ideia; não é runtime nem fonte da verdade. |

## 6. Unidades e formatos canônicos

| Quantidade | Forma canônica | Unidades de display | Observação |
|---|---|---|---|
| Distância | metros (`f64`) | km, milhas, auto | legs e comparação de aceitação usam metros |
| Duração | segundos (`f64`) | minutos, horas, hora do dia | ETA mostra hora + restante |
| Velocidade | m/s (`f64`) | km/h, mph | GPS pode entregar m/s; converta no adapter |
| Energia | kWh, L ou kg por fonte | mesma unidade da fonte | nunca converter eletricidade em litros |
| Consumo | por 100 km por fonte | L/100 km, L/km, km/L, kWh/100 km | armazenado canônico; display converte |
| Preço unitário | inteiro em micros por kWh/L/kg | moeda do posto por unidade | posto vence média regional |
| Dinheiro | inteiro em unidade menor + ISO 4217 | moeda de referência | sem float; sem soma entre moedas |
| Coordenadas | graus decimais WGS84 | não aparecem na UI normal | só lugar/endereço/nome; debug explícito |
| Altitude | metros | metros | ganho/perda alimentam energia |
| Timestamp | ms desde epoch UTC | hora local | captura offline preservada |
| Heading | graus no sentido horário desde o norte, 0–359 | seta no mapa | pareado com a posição no reporte |
| Precisão de GPS | metros | círculo de precisão | desconhecida quando a fonte não informa |
| Potência | kW | kW | filtra carregador compatível |

## 7. Regras de nomes

- Use cases em VerbNoun. Nomes de domínio são de negócio: `SelectDestination`, não `clickMap`.
- Verbos de UI (`tap`, `click`, `swipe`, `scroll`) vivem em adapters de UI e **nunca** no domínio.
- Use "driver", não "user". "Veículo" cobre carro, moto e caminhão; "carro" só quando o assunto é carro.
- "Trip" para a jornada, "route" para o caminho. Não use como sinônimos.
- "Stop" só para waypoint intermediário; "waypoint" cobre origem, paradas e destino.
- "Energy" é o supertipo; "fuel" só para gasolina, etanol, diesel e GNV.
- Escreva "unknown" quando falta dado. Nunca zero, vazio ou offline.
- Sempre declare a moeda junto do valor.
- Cenários: `S1`–`S4`, `M1`–`M4`, `L1`–`L2`. Marcos: `Marco 1`–`Marco 9`. Regras: `M<n>-<AREA>-<NNN>`.
- Identificadores, comentários e documentos técnicos em inglês; texto de usuário só em catálogo.

## 8. Termos a evitar

| Evite | Use | Por quê |
|---|---|---|
| user | driver | O produto tem um tipo de ator; "user" esconde o contexto de direção. |
| click, tap no domínio | a ação de negócio (`SelectDestination`) | O domínio modela operações, não dispositivos de entrada. |
| fuel para eletricidade | energy | Eletricidade não é combustível; "energy" cobre todas as fontes. |
| percentual de bateria para veículo multi-fonte | nível por fonte | Um percentual único é ambíguo. |
| map pack | offline pack | O pack inclui mapa, perigos e trânsito. |
| custo 0 | custo desconhecido | Preço/taxa ausente precisa aparecer como desconhecido. |
| M1 para milestone | Marco 1 | `M1` é o cenário médio 1. |
| "estimativa" para preço | `unknown` | Estimativa inventada viola a promessa de honestidade. |

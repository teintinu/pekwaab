# Assets

**Anexo de [`SPECs.md`](../SPECs.md).** Arquivos de marca e ícones prontos para o novo branch. Nada aqui
foi copiado de Waze, Organic Maps ou biblioteca paga; os ícones são desenhos próprios e os SVGs de marca são
do próprio projeto (MIT).

## Estrutura

```text
assets/
├─ README.md          este arquivo
├─ brand/
│  ├─ logo.svg        lockup horizontal: marca + wordmark "Pekwaab"
│  ├─ icon.svg        ícone transparente (favicon/cabeçalho)
│  ├─ icon-square.svg ícone quadrado com fundo areia (raio 112/512)
│  ├─ icon-maskable.svg ícone maskable com margem de segurança
│  └─ icon-app.svg    ícone de app/loja
└─ icons/
   ├─ README.md       catálogo semântico + mapeamento por plataforma
   ├─ preview.html    galeria navegável
   └─ *.svg           33 ícones 24×24 em currentColor
```

## Uso da marca

| Contexto | Arquivo | Observação |
|---|---|---|
| Splash/PWA | `brand/icon-app.svg` | 512×512 |
| Ícone instalável | `brand/icon-square.svg` | cantos arredondados no próprio SVG |
| Android maskable | `brand/icon-maskable.svg` | área segura respeitada |
| Cabeçalho/rodapé | `brand/logo.svg` | mínimo 24 px de altura |
| Favicon | `brand/icon.svg` | funciona em 16–48 px |
| Loja | `brand/icon-app.svg` | exportar PNG 1024×1024 no build |

**Faça:** preserve proporção, use em fundo areia ou branco, mantenha área de respiro de 25% da altura.
**Não faça:** recoloriar, adicionar sombra/contorno, rotacionar, trocar o ponto terracota, aplicar sobre foto
poluída sem scrim.

Cores de marca: areia `#F4F2EC`, verde `#1B4D3E`, terracota `#C86D44`. Detalhe em
[`../DESIGN_TOKENS.md`](../DESIGN_TOKENS.md) §1.

## Uso dos ícones

- Tamanho base 24×24, `stroke-width: 2`, `stroke-linecap: round`, `fill: none`.
- Cor via `currentColor`: o componente define `color`, o ícone acompanha o tema.
- Decorativo: `aria-hidden="true"`. Acionável: nome acessível no botão, não no SVG.
- Não redesenhar por plataforma: use o equivalente nativo (Lucide/Material/SF Symbols) listado em
  [`icons/README.md`](icons/README.md) quando a plataforma exigir.

## Licença e atribuição

- SVGs de marca e ícones deste diretório: MIT, mesma licença do projeto.
- Marca de terceiros (Lucide, Material Symbols, SF Symbols) é consumida via pacote, não vendorizada.
- Dados de mapa exigem "© OpenStreetMap contributors" onde aparecerem.

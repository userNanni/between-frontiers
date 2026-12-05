# Calibração da economia e das fronteiras: o preparo (2026-12-05)

Este documento prepara a calibração da economia e das fronteiras no mesmo molde da guerra
(`calibration-war.pt-BR.md`). Ele só mede: nenhuma regra e nenhum parâmetro mudaram. Segue a
regra de calibração do dono: estudar o processo antes, e o que dependeu de política, capital
externo ou regime fica como dependência anotada, não como meta.

Cada item da fila de calibração tem quatro partes:
- **o processo real:** como aconteceu, e se foi gradual ou por coorte;
- **o observável:** o número que mede a regra;
- **a fonte:** de licença livre; nada do Correlates of War nem da Macrohistory Database (JST);
- **o valor de hoje:** no perfil `rd1` (`data/profiles/rd1.ron`), em 101 anos.

"Conta minha" marca o que é dedução ou aritmética minha sobre o medido; o resto é medido.

## As rodadas

- Binário do ramo `rd1/profile-on` (#612) sobre o `main` `cae6cabd`; perfil `--profile rd1`.
- 101 anos, 2 threads, Nice 19, uma amostra de cada.
- As saídas ficam fora do repositório, em `~/Projects/bf-study-data/econ-cal/{full,cp1,dz}/`:
  `run.txt`, `history.json`, `conf.json` (`--confidence-out`), `ev.json` (`--events-out`),
  `score/` (`tools/history/scorecard.py`) e `run.sh`.

| Rodada | Chaves | Hash de 101 anos | PIB do mundo 1975 / 2015 / 2025 (tri) | Erro log. pop / PIB / PIB pc 2025 | Correlação de postos 2025 |
|---|---|---|---|---|---|
| `full` | `rd1` | `903c354e` | 33,5 / 93,3 / 107,9 | 0,52 / 0,83 / 0,66 | 0,64 |
| `cp1` | `rd1` + `foreign_flow`, `capital_brake`, `capital_local_payout` | `f5c2b82f` | 33,5 / 98,0 / 112,3 | 0,53 / 0,84 / 0,72 | 0,50 |
| `dz` | `rd1` + `confidence_deadband`, `contagion_pull` | `4c030e02` | 35,7 / 95,4 / 110,4 | 0,54 / 0,86 / 0,69 | 0,59 |

A rodada `full` também traz a sonda mensal de EUA, Reino Unido, Alemanha, França e Japão de 1927
a 1933 (`--probe USA,GBR,GER,JAP,FRA@1927-1933`). A referência de PIB do mundo é 133,4 tri em 2025
(`foreign-capital.pt-BR.md`, seção 12).

## Resumo

| Item | Origem | Processo real | Valor de hoje (`rd1`, 101 anos) |
|---|---|---|---|
| 1. Reino Unido com a NLD1b | #591 | gradual (orçamento colonial separado) | metrópole: PIB pc 1,43 vez a referência em 2025 |
| 2. `account_full_value`: 12 que não saem | RD1 | onda depois de 1945, com coortes reais (1960) | 12 unidades colônia em 2025; na história, todas saíram de 1945 a 1962 |
| 3. Argélia × França no ciclo GC5 | RD1 | uma guerra longa (1954–62) | 4 revoltas, uma a cada 10 anos (1965–95) |
| 4. C2: dívida privada inicial | #565, DV1 | estoque que sobe até 1929 | EUA: 0,60 do PIB em 1927, 0,45 em 1929, 0,29 em 1933 |
| 5. C3: 1929 sem confiança | #565 | queda súbita, pânicos em ondas (1930, 1931, 1933) | EUA +25,5 % de 1929 a 1933; confiança dos investidores no piso desde 1926–27 |
| 6. Entrada de capital depois de 2005 | #554/#555 | gradual, com pico de 1995 a 2007 e dinheiro de passagem | com CP1: 0,75 % do PIB do mundo em 2005, contra 2,6 % na referência |
| 7. Remessa contra o FMI | #555 | renda que sai todo ano | não medida: o bench não grava a remessa |
| 8. Agenda continental do Japão em 1925 | #602 | virada política (1931), não econômica | condição verdadeira desde 1925; o Japão não declara guerra à China antes de 1947 |
| 9. Faixa morta e `contagion_pull` | #592, #598 | crises em ondas, com recuperação | sem as chaves: 12 de 15 grandes no piso desde 1925–26; com elas: 275 pânicos, poucos nos grandes |
| 10. CP1: o capital em bloco | dono, 2026-12-04 | gradual, com portas que fecham por regime | mundo +4,1 %; posto 0,64 → 0,50 |

## 1. O Reino Unido com a NLD1b (`split_state_buyers`, #591)

- **O que a fila diz:** com a repartição pela renda, sem a regra da sobra, as 13 metrópoles
  ficam em −0,5 % em 2025 contra a NLD1 sozinha; só o Reino Unido fica acima do ruído, em −7,5 %
  (`rules-together.pt-BR.md` e o #591).
- **Processo real:** gradual. A colônia britânica pagava as próprias contas com orçamento
  próprio (o princípio da autossuficiência fiscal das colônias). A
  regra da NLD1b reparte a demanda nacional dos bens que não viajam entre as partes pela renda
  de cada uma, que é o mesmo princípio (conta minha).
- **Observável:** o PIB por habitante da metrópole contra a referência, por década. Um efeito de
  −7,5 % só importa se tirar a metrópole da faixa da referência.
- **Fonte:** Maddison Project Database 2023 (`data/history/maddison.csv`, CC BY 4.0).
- **Valor de hoje (medido, placar):** a metrópole britânica tem PIB por habitante de 0,95 vez a
  referência em 1925, 1,34 a 1,45 de 1945 a 2015 e 1,43 em 2025. A população fica em 0,86 em
  2025.
- **Leitura (conta minha):** com o perfil inteiro a metrópole já fica 43 % acima da referência.
  Os −7,5 % da NLD1b vão na direção certa e não são o erro a corrigir; o erro é o nível, que vem
  de outras regras.

## 2. `account_full_value`: as 12 unidades que nunca saem

- **O que a fila diz:** com o valor completo da colônia (FN20b), o valor de segurar fica acima do
  custo em 12 unidades até 2025, sem revolta.
- **Valor de hoje (medido):** ficam colônia até 2025 a Indonésia (Países Baixos), o Vietnã, o
  Marrocos e a Síria (França), Gana, Sri Lanka, Malásia, Nigéria, Sudão e Uganda (Reino Unido), a
  Coreia (Japão) e as Filipinas (EUA). São 74 independências até 2025: 44 por acordo, 26 como
  domínio e 4 por revolta, todas as quatro da Argélia (item 3).
- **Processo real:** as 12 saíram de 1945 a 1962. Filipinas em 1946, Síria em 1946, Sri Lanka em
  1948, Indonésia em 1949, Sudão e Marrocos em 1956, Gana e Malásia em 1957, Nigéria em 1960,
  Uganda em 1962; Coreia em 1945 com a derrota do Japão; Vietnã de 1945 a 1954.
  - **Por coorte, em parte:** a onda depois de 1945 e o "ano da África" de 1960 juntam muitas
    saídas num mesmo ano. A coorte é real, não artefato.
  - **Dependências anotadas, não metas:** a Coreia sai pela derrota do Japão na guerra; as
    Filipinas por uma lei dos EUA de 1934 (Tydings–McDuffie), com data marcada; a Indonésia e o
    Vietnã depois da ocupação japonesa e de guerra. Nenhuma das quatro é conta de valor e custo.
- **Observável:** o ano da independência de cada unidade e quantas ficam colônia em 1975 e 2025.
  As 12 são as maiores em população; o valor por pessoa ou o custo internacional decide se elas
  saem.
- **Fonte:** Wikidata (CC0), data de fundação dos Estados (a mesma camada da HR12a); a lista das
  unidades está em `data/borders/`.
- **Para a calibração (conta minha):** o freio por valor é a regra funcionando. A pergunta é se o
  custo internacional de segurar uma unidade grande, depois de 1945, é baixo demais. É a mesma
  conta do `account_by_people` (decisão AB1 do dono), vista do outro lado.

## 3. Argélia × França no ciclo GC5

- **Processo real:** uma guerra só, de novembro de 1954 a março de 1962 (acordos de Évian),
  independência em julho de 1962. Não houve revolta repetida a cada década.
- **Valor de hoje (medido):** a Argélia revolta em 1965, 1975, 1985 e 1995, sempre em 2 de
  janeiro. A cada reconquista, o movimento recomeça em 500 por mil da marca
  (`movement_after_reconquest`, GC5) e chega de novo à marca em 10 anos. Em 2025 ela não está
  entre as 12 que ficam colônia.
- **Observável:** o número de guerras coloniais por unidade e a duração de cada uma.
- **Fonte:** UCDP/PRIO Armed Conflict Dataset, conflitos extrassistêmicos (CC BY 4.0), o mesmo
  observável da guerra colonial em `calibration-war.pt-BR.md`.
- **Não medido:** a duração de cada guerra. O bench não grava o fim da guerra colonial; o remendo
  local da #609 grava, e entra num PR de ferramenta se a calibração pedir.
- **Para a calibração (conta minha):** o reinício em 0 não resolve (medido na RD1: só alonga o
  ciclo, para 19 a 29 anos). A pergunta é o que encerra o ciclo depois da primeira guerra perdida
  pela metrópole.

## 4. C2: a dívida privada inicial

- **Processo real:** o estoque subiu até 1929. A dívida das empresas dos EUA foi de US$ 72,7
  bilhões no fim de 1925 para US$ 88,9 bilhões em 1929 (*Historical Statistics of the United
  States, Colonial Times to 1970*, US Census Bureau, 1975, série X 399, p. 989, domínio público).
- **O que já entrou:** a DV1 (decisão do dono de 2026-12-04) dá a cada país, com `private_debt`,
  um estoque de 1925 por renda por pessoa ancorado nos EUA (0,781 do PIB). Os outros países não
  têm fonte livre para 1925 (`confidence.pt-BR.md`, "DV1").
- **Observável:** a dívida das empresas sobre o PIB dos EUA, 1925–1933.
- **Valor de hoje (medido, sonda de janeiro):**

  | | 1927 | 1929 | 1931 | 1933 | 2025 |
  |---|---|---|---|---|---|
  | EUA | 0,598 | 0,453 | 0,361 | 0,291 | 0,239 |
  | Reino Unido | 0,460 | 0,363 | 0,311 | 0,260 | 0,743 |
  | Alemanha | 0,303 | 0,224 | 0,175 | 0,132 | 2,336 |
  | França | 0,357 | 0,271 | 0,231 | 0,188 | 0,408 |
  | Japão | 0,182 | 0,134 | 0,105 | 0,080 | 0,008 |

- **Leitura:** o estoque se paga sem se renovar, e cai em vez de subir até 1929. O prazo de dez
  anos (`term_weeks`) e o colchão de 26 semanas, que segura o empréstimo novo, são da calibração
  (`confidence.pt-BR.md`). Em 2025 a dispersão é grande: Alemanha 2,3 vezes o PIB, Japão perto de
  zero.

## 5. C3: 1929 não chega à confiança

- **Processo real:** a queda é súbita e os pânicos vêm em ondas. Nos EUA, o ciclo vai de agosto
  de 1929 a março de 1933 (NBER), com ondas de corrida bancária em 1930, 1931 e 1933 e cerca de 9
  mil bancos suspensos (FDIC). A produção industrial cai 46,8 % do pico ao fundo (Romer, tabela
  2, em `confidence.pt-BR.md`).
- **Observável:** o PIB dos EUA de 1929 a 1933 e a ordem das quedas nos 15 países de Romer (alvo
  proposto em `confidence.pt-BR.md`: correlação de postos acima de 0,6).
- **Fontes:** Maddison (CC BY 4.0) para o PIB: EUA de US$ 1,461 tri em 1929 para US$ 1,016 tri em
  1933, −30,5 % (conta minha, de `maddison.csv`). *Historical Statistics of the United States*
  (1975, domínio público) para o desemprego e os bancos suspensos; as séries e páginas estão a
  conferir.
- **Valor de hoje (medido):**
  - o PIB dos EUA sobe 25,5 % de 1929 a 1933;
  - a confiança dos investidores dos EUA está em −1000 desde janeiro de 1927; a da Alemanha e a
    do Reino Unido também, a da França desde 1928 e a do Japão desde 1930;
  - de 15 países grandes, 12 têm o primeiro pânico em 1925 ou 1926 (entre eles EUA, Reino Unido,
    França, Alemanha e Itália) e os outros três, URSS, Japão e Raj, em 1928; de 1929 a 1933
    nenhum entra em pânico;
  - 154 pânicos e 122 corridas em 101 anos, 83 dos pânicos nos anos 1920.
- **Leitura (conta minha):** a confiança já está no piso antes de 1929, presa pelo contágio
  (item 9). Não há como cair mais. O estudo C2/C3 já tinha mostrado o resto da corrente: sem
  boom, sem dívida que sobe e com a utilização caindo desde 1925 (`confidence.pt-BR.md`, "Por que
  1929 não chega à confiança").

## 6. A entrada de capital depois de 2005

- **Processo real:** gradual, com um pico de 1995 a 2007 puxado por fusões e aquisições. Depois
  de 2000 a série carrega o dinheiro de passagem dos centros financeiros: os Países Baixos recebem
  30 % do PIB em 2005 e 48 % em 2015, que o jogo não tem.
- **Observável:** a entrada de investimento direto sobre o PIB, mundo e país, por década.
- **Fonte:** `data/history/fdi.csv` (Banco Mundial, WDI, a partir do balanço de pagamentos do FMI
  e da UNCTAD, CC BY 4.0), lido por `tools/bench/fdi_compare.py`.
- **Valor de hoje (medido, rodada `cp1`):** o mundo recebe 1,18 % do PIB em 1935, 0,61 % de 1965
  a 1985, 0,59 % em 1995, 0,75 % em 2005 e 0,71 % em 2015. A referência ponderada pelo PIB do jogo
  dá 0,4 % em 1975 e 1985, 1,4 % em 1995, 2,6 % em 2005 e 2,4 % em 2015.
- **Leitura:** até 1985 o jogo fica acima da referência; depois de 1995, bem abaixo. O fluxo é
  plano: a maioria dos 21 países da tabela recebe de 0,5 % a 2 % do PIB em toda década, e não
  aparece a diferença entre quem abre e quem fecha. A URSS recebe zero o século inteiro; o Japão,
  de 0,4 % a 1,0 % de 1985 a 2015, contra 0,0 % a 0,1 % na referência.
- **Dependências anotadas:** a abertura da China (1979) e da Europa do Leste (1990) é política.

## 7. A remessa contra a renda de investimento do FMI

- **Processo real:** todo ano a renda do investimento direto sai do país que recebe para o país
  do dono, menos o que fica como lucro reinvestido.
- **Observável:** a renda de investimento direto paga ao exterior sobre o PIB do destino.
- **Fontes:** a série própria é do balanço de pagamentos do FMI, com os termos de uso do FMI, que
  não foram lidos. A alternativa livre é a renda primária paga ao exterior do WDI do Banco
  Mundial (CC BY 4.0, como os outros indicadores de `fdi.csv`); ela soma juros e outros
  rendimentos à renda de investimento direto, então serve como teto. Nenhuma das duas está em
  `data/history/`.
- **Valor de hoje:** não medido. O bench não grava a remessa em `--history-out`. Medir pede uma
  série nova no bench (PR de ferramenta, sem mudar o hash) e a série de referência com fonte em
  `data/history/`.
- **O que já se sabe:** a remessa é a causa de o destino perder PIB sem `capital_local_payout`
  (`foreign-capital.pt-BR.md`, seção 10).

## 8. A agenda continental do Japão já em 1925

- **O que a fila diz:** a agenda "Esfera continental" do Japão vale desde fevereiro de 1925
  (tela da H6, #602). A condição é dependência de petróleo importado acima de 50 %
  (`data/history/agendas.ron`, `Dependence("crude_oil", 500)`).
- **Processo real:** a virada é política, não econômica. A diplomacia de Shidehara vai de 1924 a
  1927 e de 1929 a 1931; o Exército de Kwantung provoca o incidente de Mukden em setembro de 1931;
  a guerra com a China vem em 1937. A dependência de petróleo é verdadeira o período inteiro: a
  maior parte vinha dos EUA.
- **Observável:** a data da primeira exigência ou guerra do Japão contra a China (1931, 1937).
- **Fonte:** Wikidata (CC0) para as datas do incidente de Mukden e da guerra de 1937. Para a
  dependência de petróleo, o *United States Strategic Bombing Survey* (1946, obra do governo dos
  EUA, domínio público); o relatório e a página estão a conferir.
- **Valor de hoje:**
  - na semente, o Japão importa 1,27 × 10⁵ de 1,39 × 10⁵ de petróleo bruto, 92 % (conta minha,
    da linha `seed-good` de 1925);
  - a guerra do Japão com a China, em `calibration-war.pt-BR.md`, é da China contra o Japão, a
    cada 60 meses, de 1947 a 2022. Antes de 1947 não há guerra entre os dois.
- **Leitura (conta minha):** a condição não distingue 1925 de 1931, porque a dependência não
  muda. A agenda está ligada e não age. O que fez a virada de 1931 foi o regime e o exército, que
  o jogo já tem em outras agendas pela lei. Dependência anotada; não forçar a data.

## 9. A faixa morta e o `contagion_pull`

- **Processo real:** as crises bancárias vêm em ondas (1930–31, a dívida dos anos 1980, 1997–98,
  2007–09) e a confiança volta entre elas. O contágio existe, mas não prende o mundo no piso por
  décadas.
- **Observável:** pânicos por década; quantos grandes países entram em pânico em cada onda; nenhum
  país grande preso no piso por mais de alguns anos.
- **Fonte:** a base de crises bancárias sistêmicas de Laeven e Valencia (FMI) tem os termos de uso
  do FMI, que não foram lidos. Sem fonte livre conferida, o alvo fica nas ondas datadas de
  `confidence.pt-BR.md` (NBER, Federal Reserve History).
- **Valor de hoje (medido):**

  | | pânicos | corridas | pânicos por década, 1920 / 1930 / 1940–1990 / 2000–2020 | grandes em pânico de 1928 a 1933 |
  |---|---|---|---|---|
  | `rd1` | 154 | 122 | 83 / 2 / 64 / 5 | URSS, Japão, Raj (todos em 1928) |
  | `rd1` + as duas chaves | 275 | 26 | 39 / 3 / 108 / 125 | nenhum |

  - Sem as chaves, 12 dos 15 grandes entram em pânico em 1925 ou 1926 e ficam com a confiança dos
    investidores em −1000 (item 5).
  - Com as duas chaves, dos grandes só Bélgica, Canadá, Brasil, Austrália e Países Baixos entram
    em pânico até 1926; o Japão em 1983 e a França em 2007. Os EUA nunca. Os pânicos passam para os
    países pequenos e crescem depois de 2000 (50 nos anos 2010).
  - PIB do mundo de 2025: 110,4 tri, contra 107,9 sem as chaves. EUA de 1929 a 1933: +27,0 %.
- **Leitura (conta minha):** as duas chaves tiram o piso de 1926, mas não trazem 1929, porque a
  corrente antes da confiança (item 5) não muda. Pela fila, `contagion_pull` só liga junto com a
  faixa morta.

## 10. CP1: o capital em bloco

- **A decisão do dono (2026-12-04):** `foreign_flow`, `capital_brake` e `capital_local_payout`
  ligam no padrão só no início da calibração, em bloco com as outras, com hashes de referência
  novas para todos.
- **Processo real:** gradual, com portas que se fecham por regime (URSS desde 1917, China de 1949
  a 1979) e se abrem por política.
- **Observável:** o PIB do mundo e por país, a entrada de investimento direto (item 6) e a ordem
  dos países.
- **Fonte:** `fdi.csv` e `maddison.csv` (CC BY 4.0).
- **Valor de hoje (medido, `cp1` contra `full`):**
  - PIB do mundo de 2025: 112,3 tri contra 107,9 (+4,1 %); em 2015, 98,0 contra 93,3;
  - erro log. do PIB pc em 2025: 0,72 contra 0,66; correlação de postos: 0,50 contra 0,64;
  - PIB por habitante de 2025 contra a referência: Reino Unido 0,73 vez contra 1,43; EUA 1,90 contra
    1,56; Alemanha 1,07 contra 1,11; Japão 1,03 contra 0,85;
  - CPU do usuário: 865 s contra 822 s (+5 %, uma amostra de cada, a máquina com outras rodadas).
- **Leitura:** sobre o perfil `rd1` o capital sobe o mundo, como no perfil cheio
  (`foreign-capital.pt-BR.md`, seção 12), e piora a ordem dos países. Antes, sobre o perfil cheio
  sem a semente corrigida, o erro do PIB pc caía; sobre o `rd1`, ele sobe.

## O que falta medir

- A remessa (item 7): uma série nova no bench e a referência com fonte.
- A duração de cada guerra colonial (item 3): o remendo de eventos da #609 num PR de ferramenta.
- As séries do desemprego e dos bancos suspensos em *Historical Statistics of the United States*
  (item 5), com página.
- Uma faixa de ruído do `rd1` (várias sementes, `tools/bench/band.py`), para julgar país por país.

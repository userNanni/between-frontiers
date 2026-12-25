# Calibração da guerra: o preparo (2026-12-05)

Este documento prepara a calibração das regras de guerra. Ele só mede: nenhuma regra e nenhum
parâmetro mudaram. Segue a regra de calibração do dono: estudar o processo antes, e o que dependeu
de política fica como dependência anotada, não como meta. A calibração em si vem depois da RD1
(`rules-together.pt-BR.md`).

O documento tem quatro partes:
- os parâmetros das regras de guerra, alianças, mobilização, guerra colonial e arma nuclear;
- os observáveis históricos que os medem, com fontes de licença livre;
- o que o perfil cheio + I1 + `construction_loop_fix` mostra hoje em 101 anos;
- o que falta medir.

## A rodada

- `main` `00492133`, data root `bf-wt-war-push`, data hash `666e446101f36185`.
- Perfil: as 65 chaves do perfil cheio + `self_rule_literacy` (I1) + `construction_loop_fix`.
  Inclui `war`, `crisis`, `crisis_mobilise`, `ai_crisis`, `ai_cause`, `ai_alliance`,
  `ai_join_war`, `ai_peace`, `ai_budget`, `ai_mobilise`, `ai_nuclear`, `reserve_cohorts`,
  `civil_war`, `independence` e `revisionist_drive`.
- 101 anos, 2 threads, Nice 19.
  - Simulação: 281,5 s.
  - Hash final: `5aa148ecd2d2f517aa69020d88f25d2f08b2f36360caaddce28986dad995843c`.
- Na época desta medida, o `bf-bench` gravava em `--events-out` só o início das guerras. Desde a versão 3
  do arquivo, grava também o fim, os lados e os estados que mudaram de dono; as baixas, não.
  - Para esta medida usei um remendo local no `crates/bf-bench/src/events.rs`, fora do
    repositório e sem commit. A cada tick ele anota o início e o fim de cada guerra e de cada
    guerra colonial e o primeiro teste nuclear de cada país.
  - Em todo 1º de janeiro anota também `fighting.losses`, `nuclear.dead` e os países mobilizados.
  - O remendo não toca no mundo. Se a calibração precisar dele, entra num PR de ferramenta
    próprio.
- As saídas e o remendo estão fora do repositório, em `~/Projects/bf-study-data/war-cal/`:
  `trace.txt`, `ev.json`, `hist.json`, `game.json`, `full.log`, `trace.patch` e `run.sh`.

## Os parâmetros

"Desenho" é o valor que o próprio arquivo marca como DESIGN VALUE. Nesses casos, o observável
mede o parâmetro, não o fixa.

### Crise e declaração (`data/military/crisis.ron`, `data/diplomacy/shadow.ron`)

| Parâmetro | Valor | Origem | Observável que mede |
|---|---|---|---|
| `deadline_weeks` | 4 | W2, dono | duração das crises |
| `yield_ratio` | 3000 (‰) | W3, desenho | crises que terminam sem guerra |
| `existential_share` | 500 (‰) | W3, desenho | idem |
| `shadow.hostility_min` | 400 | desenho | crises por década |
| `shadow.power_ratio` / `war_ratio` | 1500 / 2000 (‰) | G5, desenho | guerras iniciadas por década; razão de poder no início |
| `shadow.threat_max` | 500 (‰) | desenho | idem |
| `shadow.war_years` | 3 | desenho | duração esperada contra a medida |
| `shadow.value_weight` | 2000 | desenho | crises por década |
| `shadow.cooldown_months` | 60 | desenho | intervalo entre guerras do mesmo par |
| `shadow.cause` (`years`, `grievance_min`, `grievance_money`) | 5, 300, 50 | desenho | parte das crises com motivo de guerra |
| `shadow.mobilise_at` | 900 (‰ de `war_ratio`) | FN12, desenho | mobilizações na crise |
| `shadow.escalation` (`weeks`, `max`) | 52, 100 | desenho | escalada nuclear |

### Alianças e terceiros (`crisis.ron`, `shadow.ron`)

| Parâmetro | Valor | Origem | Observável que mede |
|---|---|---|---|
| `call_weeks` | 2 | W4 | — |
| `lapsed_call_honours` | true | P2, dono | — |
| `ai_honour` (`trust`, `war_years`) | 1000, 1000 | IA4, desenho | 75 % das alianças honradas (Leeds, Long e Mitchell, 2000); confere, não fixa |
| `shadow.alliance` (`hostility_min`, `term_years`, `notice_years`) | 150, 10, 1 | desenho | alianças por década; guerras com mais de dois países |
| `sea_full` | 2000 | desenho | guerras através do mar |

### Apoio, fim da guerra e paz (`data/military/war.ron`, `support`)

| Parâmetro | Valor | Origem | Observável que mede |
|---|---|---|---|
| `attacked` / `attacker_cause` / `attacker_no_cause` / `colonial` | 800 / 600 / 400 / 550 | Mueller, 1973 | duração |
| `casualties_per_decade` | 60 | Mueller, 1973; Gartner e Segura, 1998 | duração contra mortos |
| `duration_per_year` + `commitment_factor` | 30, 3000 | G8, dono | duração das guerras longas (Vietnã, Argélia) |
| `deprivation` / `territory` | 600 / 500 | Offer, 1989 | — |
| `result_per_km` / `result_cap` / `result_weeks` | 30 / 150 / 13 | Gelpi, Feaver e Reifler, 2009 | — |
| `speed`, `free_vote`, `censorship`, `peace`, `collapse` | 40, 500, 600, 300, 100 | Reiter e Stam, 2002 | duração por regime |
| `peace_ratio` | 333 | IA14, desenho | duração; quem pede a paz |
| `end_years` | 1000 | FN9, desenho | — |
| `overrun` / `capital_overrun` | 900 / 500 | Hungria, 1919 | — |
| `rules.exhaustion` (`casualties` … `prices`) | 600, 200, 300, 400, 40, 200, 300, 200 | desenho | duração das guerras longas |

### Orçamento e mobilização (`data/military/peace.ron`)

| Parâmetro | Valor | Origem | Observável que mede |
|---|---|---|---|
| `ai_budget.peace_cap` | 100 (‰ do PIB) | SIPRI, picos da Guerra Fria | gasto militar em paz |
| `ai_budget.war_cap` | 500 | desenho, abaixo dos picos de Harrison (1998) | gasto militar em guerra total |
| `ai_budget.threat_full` | 4000 | desenho, ordem de 1925 | gasto militar em paz |
| `ai_budget.peace_step` / `cut_share` / `war_step` | 5 / 100 / 20 | desenho; `war_step` perto da URSS de 1940–42 | ritmo do rearmamento e da desmobilização |
| `ai_mobilise.law_up` / `law_down` | 500 / 100 | desenho | leis de conscrição por década |
| `law_by_years.up_years` / `down_years` / `low` / `down_backing` | 5 / 5 / 300 / 0 | MB1, desenho, lido em um século do rd1 (`ai.pt-BR.md`) | leis de conscrição por década, subidas e descidas |
| `ai_mobilise.months_full` / `months_step` | 24 / 6 | desenho, França e Alemanha de 1935–36 | tempo de serviço |
| `ai_mobilise.revisionism_weight` | 2000 | FN21, desenho | — |
| `reserve_cohorts.training_loss` / `reserve_years` | 50 / 15 | desenho | reserva mobilizável (França, 1939) |
| `reserve_cohorts.countries` | tabela | Armaments Year-Book, 1924 | — |
| `soldiers` (exército de paz) | `PopulationShare(10)` | — | soldados sobre a população em paz |

### Guerra colonial (`war.ron`, `colonial`)

| Parâmetro | Valor | Origem | Observável que mede |
|---|---|---|---|
| `garrison` | 2 (‰ da população) | Quinlivan, 1995 | — |
| `men_per_port_week` / `expedition_cap` | 1000 / 500 | Argélia (Horne, 1977) | tropa enviada |
| `armed_share` / `initial_share` / `recruit_week` | 20 / 100 / 25 | desenho; conferido contra ALN e MNLA | combatentes |
| `proclaimed` / `equipment_at_birth` / `movement_after_reconquest` | 800 / 500 / 500 | GC2, GC3, GC5 | — |
| `resettle`, `rival_aid`, `civil` | ver o arquivo | GC7, TG1, FN2 | — |
| o limiar da revolta | `borders.pt-BR.md` (independência) | I1 | guerras coloniais por década; duração |

### Arma nuclear (`peace.ron`, `rules.ron`)

| Parâmetro | Valor | Origem | Observável que mede |
|---|---|---|---|
| `ai_nuclear.threat_programme` / `threat_test` / `threat_arsenal` / `threat_stop` | 1500 / 2000 / 3000 / 750 | IA17, desenho | ano do 1º teste por país |
| `ai_nuclear.gdp_floor` / `share` | 10 / 4 (‰) | desenho; `share` no ritmo do Projeto Manhattan | idem |
| `nuclear_programme.dollars_per_cost` | 8 000 000 | Hewlett e Anderson, 1962 | três anos de programa nos EUA |
| `nuclear_programme.imitation` | 500 | N2 | intervalo entre os testes (EUA a URSS: 4 anos) |
| `nuclear_programme.max_share` | 20 (‰) | — | — |
| `rules.nuclear.escalation_risk_per_week` | 5 | desenho | nenhuma guerra nuclear desde 1945 |
| `rules.nuclear.unacceptable_share` | 250 | McNamara | — |

## Os observáveis

| Observável | História (fonte livre) | Jogo hoje (rodada acima) |
|---|---|---|
| Guerras entre Estados iniciadas por década | UCDP/PRIO, primeiro ano com mais de 1 000 mortos: 1946–49: 4; 1950: 3; 1960: 7; 1970: 3; 1980: 2; 1990: 2; 2000: 2; 2010: 0; 2020–24: 1. 1925–45: sem fonte livre pronta (abaixo) | 1925–29: 2; 1930: 4; 1940: 1; 1950: 2; 1960: 2; 1970: 1; 1980: 2; 1990: 1; 2000: 2; 2010: 2; 2020: 1. Total: 20 |
| Quem luta | — | 17 das 20 são da China contra o Japão (14) ou da Alemanha contra o Sarre (GER contra SAA, 3). Das 16 crises da China contra o Japão, 14 viram guerra, a cada 5 anos (`cooldown_months` 60), de 1947 a 2022 (mesmo dia, 2 de junho). Além disso: POL contra GER (1929), CHN contra MGL (1933) e CHN contra TIB (1936) |
| Duração | UCDP/PRIO, entre Estados: mediana de 1 ano ativo (52 conflitos); 24 guerras, mediana de 1 ano de guerra | 7 a 21 dias; mediana de 10. A mais longa é POL contra GER (1929), com 21 |
| Mortos sobre a população | Segunda Guerra: 73 milhões (Wikidata Q362, P1120). O UCDP tem mortos em combate de 1989 em diante (CC BY 4.0). Falta o denominador com fonte | baixas em terra acumuladas (mortos, feridos e prisioneiros) em 2026: GER 5 534, POL 12 097; nenhum outro país. Mortos por arma nuclear: nenhum |
| Mobilização na Segunda Guerra | gasto militar sobre a renda no pico (Harrison, 1998, tabela 1-8, p. 34): Reino Unido 55 % (1943), Alemanha 70 % (1943), EUA 42 % (1943–44), URSS 61 % (1942–43), Japão 76 % (1944), Itália 23 % (1941). França: 4 564 000 mobilizados em setembro de 1939 (`war.pt-BR.md`, "Reserva por coorte") | bens militares sobre o PIB em 1943: Reino Unido 1,35 %, Alemanha 0,75 %, EUA 0,48 %, URSS 1,68 %, Japão 2,62 %, Itália 1,71 %. Soldados em 1939: França 890 672 (0,70 % do povo da metrópole e das colônias), Alemanha 107 946. Nenhum país mobilizado em 1º de janeiro de ano algum |
| Mobilização na Primeira Guerra (teste de regressão, fora do cenário) | gasto do governo sobre o PIB (Broadberry e Harrison, 2005, tabela 5, p. 27): Reino Unido 63,7 % (1916), Alemanha 59,0 % (1917), França 53,5 % (1918), EUA 16,6 % (1918) | fora do cenário de 1925 |
| Soldados em paz sobre a população | gasto militar em paz nos anos 1930: 1 a 3 % do PIB (Eloranta, 2017, p. 122, tabela 2, em `war.pt-BR.md`) | mundo: 0,32 % (1926) → 0,51 % (1938) → 0,40 % (2025). Bens militares sobre o PIB em 1938: GBR 1,53 %, FRA 1,67 %, GER 1,64 %, SOV 1,75 %, JAP 2,37 %, ITA 1,46 %, USA 0,29 % |
| Guerras coloniais | UCDP/PRIO, conflitos extrassistêmicos: 21, iniciados de 1939 a 1964, 7 deles guerras, mediana de 4 anos de guerra. Indochina (1946–54), Madagascar (1947), Malásia (1948–57), Quênia (1952–56), Argélia (1954–62), Angola (1961–74), Moçambique (1964–74) | nenhuma |
| Ano da 1ª arma nuclear | Wikidata, P585 dos testes (Q210112): EUA 1945-07-16 (Trinity, Q207342), URSS 1949-08-29, Reino Unido 1952-10-03, China 1964-10-16, Índia 1974-05-18 (Q1426448), Paquistão 1998-05-28 (Q2658429). França: Gerboise bleue (Q3104014) sem data no item | nenhum teste em 101 anos |

### O que salta aos olhos (medida, sem diagnóstico)

- **A guerra existe, mas dura uma ou duas semanas.** A história tem a mediana de um ano. Nenhuma
  guerra passa de 21 dias, e só a da Polônia contra a Alemanha deixa baixas em terra.
- **A guerra se repete no ritmo da regra.** China contra Japão é a mesma guerra a cada 60 meses,
  no mesmo dia do ano. O intervalo é o `cooldown_months`, não a história.
- **Não há guerra mundial nem guerra total.** Em 1943, nenhum país passa de 3 % do PIB em bens
  militares, contra 23 a 76 % de Harrison. A `war_cap` de 500 ‰ só age em guerra, e as guerras
  acabam antes de o `war_step` de 20 ‰ ao mês fazer efeito.
- **Não há guerra colonial nem bomba.** Os 21 conflitos coloniais do UCDP e os testes de 1945 a 1998
  não têm par na rodada.
- **A Irlanda militariza.** Já passa de 100 mil soldados em 1927 e chega a 910 mil em 1943, 29 % da
  população. Sem par na história. Houve uma crise da Irlanda contra o Reino Unido em 1937-07-02,
  sem guerra. Fica para a calibração, sem hipótese.
- **O gasto militar em paz fica dentro ou abaixo da faixa.** Em 1938, a Europa fica entre 1,5 e 1,8 %
  do PIB e o Japão em 2,4 %, contra 1 a 3 % de Eloranta. Os EUA ficam abaixo, em 0,3 %. A série
  é a de bens militares; o soldo está na folha e fica de fora.

## Fontes e licença

- **UCDP/PRIO Armed Conflict Dataset v25.1** (Uppsala Conflict Data Program e PRIO; CC BY 4.0,
  conforme a página de downloads do UCDP): de 1946 em diante. Atribuição: Gleditsch et al. (2002), *Journal of Peace Research* 39(5),
  e a citação da versão indicada na página do UCDP. O arquivo fica fora do
  repositório; aqui só as contagens, com atribuição.
- **Wikidata** (CC0): datas dos testes nucleares, mortos da Segunda Guerra e itens de guerra.
  - A cobertura das guerras é fraca. Em 1925–2025 há 145 itens da classe guerra (Q198), mas só 9
    têm P1120 (número de mortos).
  - As guerras coloniais quase não aparecem: a classe Q1006311 tem 8 itens, e faltam Indochina,
    Indonésia, Malásia e Quênia.
  - Serve para as datas, não para as contagens. Consultas com user agent `bf-research/0.1`.
- **Livros e artigos já citados nos `.ron`** (Harrison, 1998; Broadberry e Harrison, 2005;
  Eloranta, 2017; Armaments Year-Book, 1924): números isolados, com página.
- **Fora:** Correlates of War e ICOW (licença que proíbe redistribuir; ver `war.pt-BR.md`, "Dados do
  Correlates of War: fora do repositório"). JST Macrohistory (CC BY-NC-SA) também fica fora sem
  decisão do dono.

## Medidas de 2026-12-23

Duas rodadas de 60 anos (1925 a 1984) com cinco sementes por caso. O critério foi escrito antes de cada uma: um caso
reprova se população, PIB, alfabetizados ou expectativa de vida do mundo em 1984 pioram além do acaso
(|t| > 2,8 nos cinco pares), ou se um dos 18 países com linha nova no `forces.ron` perde mais de 10 % do PIB de 1930.
Dados em `bf-study-data/war-cal/terra` e `war-cal/presas`.

### `claim_land` e `forces_1925_minor` sobre o perfil rd1

A base é o rd1 antes de `depot_ammunition` entrar no perfil.

| 1984, diferença contra o rd1 | `claim_land` | t | `forces_1925_minor` | t |
|---|---:|---:|---:|---:|
| população (milhões, de 5.179) | +4,7 | +4,8 | −6,1 | **−3,4** |
| PIB do mundo (trilhões, de 46,19) | +0,28 | +5,0 | +0,04 | +0,5 |
| alfabetizados (pontos) | +0,10 | +5,4 | +0,03 | +0,8 |
| expectativa de vida (anos) | +0,12 | +5,8 | +0,01 | +0,2 |
| soldados (milhões, de 15,9) | +0,05 | +1,3 | +1,51 | +79,8 |

**`claim_land` passa.** Cinco reivindicações deixam de pesar porque o alvo não tem mais a terra: Sarre (1925 a
1935), China contra Mongólia (1933), contra Tibete (1936) e contra Japão (Kwantung, 1937), e Guatemala contra Reino
Unido (Belize, 1945 ou 1946). Nenhuma guerra aparece ou some. O país que não tem mais o que reivindicar se arma
menos: de 1938 a 1984, o gasto em bens militares cai de 7,31 para 4,98 % do PIB na Guatemala, de 1,23 para 0,99 %
no Japão e de 1,41 para 1,26 % na China. A hostilidade entre China e Japão vai a zero de um ano para o outro, o
que é rápido demais; a queda aos poucos é uma regra à parte.

**`forces_1925_minor` não passa,** pela população: 0,12 % a menos, com 6,7 milhões de nascimentos a menos desde 1926 e
as mortes iguais. O resto do critério passa, e o país que mais perde PIB em 1930 é a África do Sul (3,3 %). Por que os
nascimentos caem não foi medido.

**Medida de novo em 2026-12-23, passa,** sobre o perfil de 98 chaves e com dez pares: população −0,02 % (t −0,8). O dono a
ligou no rd1 (FM1a); a tabela está em `rules-together.pt-BR.md`.

### Exércitos menores com a qualidade de 1925

A base é o rd1 com `peace_budget_pace` ligada, que **não** está no perfil: estes números não se comparam com os de cima.
Os casos com qualidade ligam `forces_1925_minor` e `forces_1925_quality`; o valor é a qualidade, em milésimos, dada aos 18
exércitos sem fonte.

| 1984, diferença contra a base | só `forces_1925_minor` | qualidade 200 | qualidade 831 |
|---|---:|---:|---:|
| PIB do mundo | −0,64 % (t −2,5) | −0,42 % (t −2,2) | **−0,57 % (t −4,0)** |
| população | −0,05 % (t −1,5) | −0,12 % (t −2,2) | −0,06 % (t −2,0) |
| alfabetizados (pontos) | −0,04 (t −1,5) | −0,13 (t −2,2) | **−0,17 (t −5,2)** |

- Só o caso de 831 reprova. A diferença direta entre 200 e 831 fica dentro do acaso (PIB −0,16 %, t −1,1), então
  a medida não diz que um valor é melhor que o outro.
- **A qualidade muda as guerras dos anos 30.** China contra Mongólia (1933) vira guerra nas cinco sementes com
  qualidade, e em nenhuma da base. China contra Japão (1937) vira guerra em quatro das cinco com 200, em todas
  com 831 e em nenhuma da base.
- Em país pequeno, 5 % de diferença no PIB de 1984 não prova nada: entre as sementes da própria base, Honduras vai de
  8,8 a 14,3 bilhões.

## Pendente para a calibração

- **1925–1945 sem fonte livre de contagem.** As guerras entre Estados desse período precisam de uma
  lista feita à mão a partir de itens do Wikidata, um por um, com página. Exemplos: Chaco (1932),
  Etiópia (1935), China e Japão (1937), Khalkhin Gol (1939), Segunda Guerra (1939) e Guerra de
  Inverno (1939). Até lá, a década de 1930 não tem número de referência.
- **Mortos sobre a população:** falta o denominador com licença livre para 1925–49. As séries da ONU
  (World Population Prospects) começam em 1950.
- **Mobilização em homens na Segunda Guerra:** a tabela de forças de Harrison (1998) ainda não foi
  lida. Só o gasto e a França de 1939 estão com página.
- **A medida de fim e de baixas** usou um remendo local do `bench`. Se a calibração usar esses
  números, ele precisa virar ferramenta.
- **A ordem:** a calibração começa depois da RD1 e segue o roteiro de `war.pt-BR.md`, "Calibração
  prevista". Este documento só junta as medidas.
- **Munição em guerra** (2026-12-22, `war.pt-BR.md`, MU1): nas guerras de China, Bélgica e França o
  mercado entrega de 26 a 42 % da munição pedida, e de 17 a 32 % com o `depot_cap`. Falta ver se é falta
  de fábrica, de insumo ou de tempo para a indústria reagir.
- **Gasto militar em paz** (2026-12-22, `war.pt-BR.md`, D2): 1,32 % do PIB do mundo em 2022 no perfil rd1
  e 0,77 % com o `depot_cap`, contra 2,2 % (SIPRI). A diferença entre os dois é compra para estoque; o que
  falta está no gasto com as forças em pé.
- **Sarre em 1925:** começa separado, a Alemanha o exige pela reivindicação desde janeiro, e no fim do ano o dono já é
  a Alemanha, contra 1935 na história. É efeito das regras, não do mapa.
- **Parcela militar entre dois planos:** a IA planeja o gasto de paz uma vez por trimestre, em parcela do orçamento
  de bens. Se o orçamento cresce no meio do trimestre, o gasto militar cresce junto, sem plano. O tamanho do efeito não
  foi medido.

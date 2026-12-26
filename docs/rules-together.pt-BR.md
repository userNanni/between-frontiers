# Ligar as regras juntas: o preparo da RD1 (2026-12-04)

A etapa "ligar as regras juntas" (RD1, decisão do dono de 2026-12-03) começa por uma medida, sem
ajuste e sem regra nova. As chaves que entraram depois do perfil cheio de 65 chaves
(`performance.pt-BR.md`) foram ligadas todas de uma vez sobre o perfil cheio + I1. Quando o mundo
ou um país grande mudou mais de 5 %, a bisseção por grupo procurou de onde vinha a diferença.

## As chaves

O "medido no PR" vem da seção de cada chave. As bases não são as mesmas: o PIB mundial da base
vai de 80,5 a 95,7 trilhões, conforme o `main` e o perfil de cada PR. Por isso a última coluna
não soma.

| Chave | Precisa de | No perfil cheio? | Medido no PR (101 anos) |
|---|---|---|---|
| `self_rule_literacy` (I1) | `independence` | não (é o "+ I1") | mundo −4,0 % contra o perfil sem `independence`; Holanda −74 % em 2025 (`borders.pt-BR.md`) |
| `self_rule_by_bond` (I2) | `independence` | não | mundo −15,8 % em 2025; EUA −20 % em 1963–67 (`borders.pt-BR.md`, "I2") |
| `split_nontradeables` (NLD1) | — | não | mundo 91,1 → 90,1 tri; EUA −5 %, Japão −6 %; posto 0,64 → 0,59 |
| `secession_trade` (NLD2) | `trade_gross` e `trade_by_pair` | não; as duas que ela pede vêm ligadas no `rules.ron` (`Switches::SHIPPED_ON`) | placar do PIB 0,87 → 0,91; posto 0,63 → 0,61 |
| `secession_debt` (NLD3) | age só numa separação (`independence`) | não | placar do PIB 0,87 → 0,91; posto 0,63 → 0,62 |
| `colony_migration_distance` (NLD4) | — | não | população da Holanda em 2025: 15,5 → 10,7 mi; posto 0,64 → 0,66 |
| `seed_state_budget` | — | não | só a semana 1; não tem rodada de 101 anos própria |
| `seed_state_split` | — (medida junto com `seed_state_budget`) | não | mundo 95,7 → 93,6 tri; posto 0,59 → 0,62 |
| `own_input_fix` | — | não | não medido |
| `claim_held` | `ai_crisis` (com `war`, `negotiation`, `ai_peace`) | não | não medido |
| `private_debt` + DV1 | — | sim | DV1: mundo 80,5 → 93,0 tri; EUA de 1929 −7,6 % |
| `banking_law` (C3a) | só age com `confidence` | não | mundo 80,5 → 81,9 tri; EUA adotam em 1934 |
| `history_entries` (H2) | — | não | não medido |
| `history_pressure` (H3) | `history_entries` (na prática) | não | não medido |
| `contagion_pull` (#592) | `confidence` | não | EUA −41 % em 1990 e −31 % em 2025; fora desta rodada porque pede a zona morta do `walk` (`confidence.pt-BR.md`) |

A `secession_trade` age nesta rodada. `trade_gross` e `trade_by_pair` vêm ligadas no
`rules.ron` (`Switches::SHIPPED_ON`), e por isso valem em todo perfil. (Correção de 2026-12-05: a
primeira versão deste documento a dava como inerte.)

## A rodada

`main` `a61880ce`, data hash `6a5a94a3f98bcee2`, 101 anos, 2 threads, Nice 19, uma amostra de
cada.
- **Hash padrão de 10 anos:** `71d55cda…`.
- **Base (cheio + I1):** final `4479e4e7…`, a mesma hash da base da NLD1 e da NLD4.
- **Todas ligadas:** cheio + I1 + as 12 chaves da tabela, menos `private_debt` (já no perfil) e
  `contagion_pull`. Hash de 10 anos `c4bdb4bd…`, com determinismo e salvar/carregar OK. Hash de 101
  anos `2d501ee1…`.

Medido, contra a base:

| | 1975 | 2000 | 2025 |
|---|---|---|---|
| PIB mundial | −2,6 % | +2,0 % | +5,0 % (95,6 → 100,3 tri) |
| PIB mundial sem os EUA | +2,8 % | +5,6 % | +9,1 % |
| EUA | −21 % | | −14 % |
| França | −22 % | | −3 % |
| Indonésia | | | +29 % |
| Turquia | | | −14 % |

- **Placar de 2025 (PIB, PIB por habitante e posto de 2022):** 0,53 / 0,82 / 0,62, contra 0,52 / 0,90 / 0,69. O posto fica em 0,64.
- **Independências:** 83 nas duas.

Passa dos 5 %, então foi feita a bisseção.

## A bisseção por grupo

Cada grupo foi ligado sozinho sobre a base. Medido:

| Grupo | Chaves | Mundo 2025 | Sem os EUA 2025 | EUA 1975 | Posto |
|---|---|---|---|---|---|
| Fronteiras | I2, NLD4 | −2,6 % | −2,3 % | −2 % | 0,63 |
| Separação | NLD1, NLD2, NLD3 | −1,4 % | −0,3 % | −1 % | 0,57 |
| Economia da semente | `seed_state_split`, `seed_state_budget`, `own_input_fix`, `banking_law` | +6,7 % | +9,1 % | −22 % | 0,59 |
| Fase 7 | `history_entries`, `history_pressure`, `claim_held` | −3,9 % (−6,0 % em 2000) | −0,2 % | −25 % | 0,64 |

As chaves da semente, uma por vez (mundo sem os EUA em 2025, EUA em 2025):

| Chave | Sem os EUA | EUA |
|---|---|---|
| `seed_state_split` | +0,4 % | −26 % |
| `seed_state_budget` | +2,4 % | −22 % |
| `own_input_fix` | +4,4 % | −3 % |
| `banking_law` | +2,2 % | −1 % |

## O que isto diz

**1. A diferença tem duas fontes, e nenhuma é um grupo de fronteiras ou de separação.**

**2. A economia da semente faz o resto do mundo crescer mais: +9,1 % sem os EUA em 2025.** As
quatro correções somam, de forma mais ou menos aditiva: `own_input_fix` +4,4, `seed_state_budget`
+2,4, `banking_law` +2,2 (conta minha, somando as rodadas de uma chave). É o efeito que se esperava
das correções de defeito da semente (`confidence.pt-BR.md`, "A capacidade semeada"). Não é
interação. Nas mesmas rodadas, a Indonésia sobe de +12 % a +29 %.

**3. Os EUA caem de −20 % a −26 % em toda rodada que perturba a década de 1960.** Isso vale para
a fase 7, `seed_state_split`, `seed_state_budget` e todas ligadas. A trilha mostra o mecanismo.
PIB dos EUA em trilhões:

| Rodada | 1962 | 1966 | 1968 | 1972 | 1980 |
|---|---|---|---|---|---|
| Base | 4,4 | 4,6 | 5,4 | 6,1 | 7,5 |
| Todas ligadas | 4,4 | 4,3 | 4,4 | 5,0 | 5,5 |
| Fase 7 | 4,4 | 4,4 | 4,3 | 4,3 | 5,3 |

A base também para em 1962–66 e só escapa em 1968. É a fragilidade do estudo 3: o `walk` sem zona
morta (`confidence.pt-BR.md`, "O contágio que prende em −1000"). Basta qualquer perturbação para os
EUA ficarem no ramo da estagnação. Não é efeito de nenhuma chave desta tabela. Enquanto a zona
morta não for calibrada, a comparação dos EUA entre duas rodadas não mede a regra.

**4. A fase 7 sem os EUA não muda nada (−0,2 %), e a separação também não (−0,3 %).** As
fronteiras tiram 2,3 % do mundo. A I2 já tinha medido −15,8 % sozinha sobre uma base mais velha;
aqui, sobre o `main` de agora, mede −2,6 % junto com a NLD4. Fica como achado, não como causa.

## O perfil da RD1 leva `construction_loop_fix` (2026-12-04)

O perfil da etapa "ligar as regras juntas" é o cheio + I1 + `construction_loop_fix`. O motivo foi
medido no #598 (`confidence.pt-BR.md`, "A faixa morta"). A queda dos EUA nos anos 1960 vem da
trava da construção: falta explosivo, toda obra para e o dinheiro prometido fica preso. Não vem da
confiança.

| PIB dos EUA contra a própria base | 1990 | 2025 |
|---|---|---|
| `seed_state_split`, sem `construction_loop_fix` | −58 % | −26 % |
| fase 7, sem `construction_loop_fix` | −56 % | −21 % |
| `seed_state_split`, com `construction_loop_fix` | +1 % | +1 % |
| fase 7, com `construction_loop_fix` | +1 % | +0 % |

Com a chave, comparar os EUA entre duas rodadas volta a medir a regra. A faixa morta
(`confidence_deadband`) e a `contagion_pull` ficam para a calibração.

## O perfil da RD1 (2026-12-05)

O perfil fica num arquivo com nome, `data/profiles/rd1.ron`, e o padrão do `rules.ron` não muda
(hash padrão de 10 anos `71d55cda…`). Para usar: `BF_PROFILE=rd1` quando os dados carregam (jogo,
testes, telas) ou `bf-bench --game --profile rd1`; `BF_RULES` e `--rule` ligam mais chaves por
cima. Ligar o perfil como padrão do `rules.ron` é etapa própria da calibração: com ele no arquivo,
uns 90 testes que leem o padrão como "desligado" quebram (medido em 2026-12-05) e cada um teria de
fixar as suas chaves.

O perfil é o cheio + I1 + `construction_loop_fix` e os grupos abaixo, menos `account_by_people`
(decisão AB1 do dono, 2026-12-05) e menos as chaves de capital do CP1 (`foreign_flow`,
`capital_brake`, `capital_local_payout`, `capital_by_gap`, `host_share_risk`; decisão CP2). A H8
entra pela regra de partida `historical_pressure`, no lugar das seis chaves H2–H7: medido, dá a
mesma hash de 101 anos que as seis ligadas uma a uma. Leva também `confidence_deadband` e
`contagion_pull`, o conserto do piso de confiança de 1926–27 (`confidence.pt-BR.md`, "O piso de
1926–27 no perfil rd1"), e as cinco chaves de guerra da WR1 (`peace_army_by_class`,
`peace_ask_wait`, `crisis_after_peace`, `peace_refill_by_class`, `demob_follows_war`;
`war.pt-BR.md`). Desde 2026-12-21 leva também `migration_to_vacancy` (decisão EW2 do dono;
`labour-scarcity.pt-BR.md`): 89 chaves. Em 2026-12-22 saiu a `shadow_ai`, que só anota o que a IA
faria e que nada lê no perfil (as decisões são da `ai_crisis`): 88 chaves, a mesma hash e menos
CPU. No mesmo dia entraram `savings_follow_people` (PS1, a poupança vai com a pessoa;
`state.pt-BR.md`) e `builder_from_goods` (EF1, a primeira construtora feita de bens;
`economy.pt-BR.md`), por decisão do dono: 90 chaves. Ainda em 2026-12-22 entraram `call_up_from_all` e
`essential_men` (CV1, o teto da convocação; `war.pt-BR.md`): 92 chaves. Por último, no mesmo dia, entraram
`conscript_payroll` e `career_cadre` (OB1b e QP1, o soldo do conscrito e o quadro de carreira; decisão OQ1 do
dono): 94 chaves, 10 anos `4fb6152e…`, 101 anos `02bc5091…`. Em 2026-12-23 entrou `depot_ammunition`
(MU1, a frente usa a munição do próprio depósito; decisão DA1 do dono): 95 chaves, 10 anos `f75f67e5…`, 101 anos
`57746df6…`. No mesmo dia entraram `fertility_custom` com `schools_on_account` (NE1-B e SC1; decisão NE2 do dono) e
`taxes_climb_back` (ES1; decisão ES2): 98 chaves, 10 anos `c265c272…`, 101 anos `ef0f03ee…`. Ainda em 2026-12-23
entrou `forces_1925_minor` (decisão FM1a): 99 chaves, 10 anos `84c748c8…`, 101 anos `3beab868…`. No mesmo dia entrou `law_by_years`
(decisão MB2): 100 chaves, 10 anos `51b5ecac…`, 101 anos `2b9ac647…`. Em 2026-12-24 entrou `basics_by_own_goods`
(decisão FO1): 101 chaves, 10 anos `dd5aff25…`, 101 anos `732bb55f…`. Em 2026-12-26 entrou `households_spend_spare`
(decisão QD1): 102 chaves, 10 anos `a0f9683d…`, 101 anos `14847746…`. A `last_plant_upkeep` fica fora. O
`wage_by_scarcity` segue fora: medido na CG1 e à espera do dono (`capital-goods.pt-BR.md`).

Medido com 2 threads, Nice 19, uma trajetória por versão, sem banda de amostras:

| | 88 chaves (sem a migração) | 89 chaves (com a migração) | 90 chaves (sem a CV1) | 92 chaves (sem o soldo) |
|---|---|---|---|---|
| Hash de 10 anos | `6ee9ce46…` | `8b65f2f4…` | `1e6dfd64…` | `db3a20b8…` |
| Hash de 101 anos | `048e77ea…` | `cb5444ad…` | `ee8ace9b…` | `d34e01d4…` |
| PIB mundial de 2022 (real: 133,4 tri) | 113,4 tri | 116,1 tri | 104,0 tri | 103,3 tri |
| PIB mundial de 2025 | 118,4 tri | 119,9 tri | 108,6 tri | 108,4 tri |
| Erro log. do PIB de 2022 | 0,89 | 0,89 | 0,81 | 0,77 |
| Correlação de posto do PIB pc de 2022 | 0,61 | 0,60 | 0,62 | 0,67 |
| Independências / ainda colônia no fim | 62 / 26 | 61 / 26 | 75 / 12 | 75 / 12 |

O PIB das duas primeiras colunas inclui dinheiro criado pelo defeito da poupança que a PS1 conserta
(`state.pt-BR.md`): a queda até a terceira não é uma perda de produção provada, e nenhuma coluna tem
banda.

Nas três primeiras versões, determinismo entre threads e salvar/carregar OK em 10 anos.

### O soldo do conscrito e o quadro de carreira no perfil (OQ1, 2026-12-22)

O dono ligou as duas juntas, porque sem o quadro (QP1) alguns exércitos pagam menos de 15 % do soldo cheio.
Medidas em cinco pares de 101 anos (tabela em `war.pt-BR.md`, "O quadro de carreira"): o placar e o PIB não saem do
ruído, e a população de 2025 cai cerca de 0,2 % na média, o que cinco pares não bastam para afirmar.

| | 92 chaves | 94 chaves (sem a DA1) |
|---|---|---|
| Hash de 10 anos | `db3a20b8…` | `4fb6152e…` |
| Hash de 101 anos | `d34e01d4…` | `02bc5091…` |
| PIB mundial de 2022 | 103,3 tri | 103,5 tri |
| População mundial de 2025 (milhões) | 8.224 | 8.204 |
| Soldo e demais salários do Estado, 2022 (% do PIB) | 1,72 | 1,50 |
| Erro log. do PIB de 2022 | 0,77 | 0,80 |

O hash é o mesmo com 2 e 4 threads (10 anos), e salvar e carregar em 1975 dá o mesmo hash de 101 anos.

### As quatro chaves de guerra de 2026-12-22: duas dentro, duas fora

O dono aprovou a CV1 (`call_up_from_all`, `essential_men`) e a MU1 (`depot_ammunition`, com o teto
`depot_cap`) para o perfil. Medidas uma rodada de 101 anos por versão, contra a faixa de nove rodadas
do perfil de 90 chaves. Entraram só as duas da CV1:

| | faixa das 90 chaves | com a CV1 (92) | com as quatro (94) | real |
|---|---|---|---|---|
| Hash de 10 anos | `1e6dfd64…` | `db3a20b8…` | `31a03a72…` | |
| Hash de 101 anos | `ee8ace9b…` | `d34e01d4…` | `6ae91293…` | |
| PIB mundial de 2022 (tri) | 103,0 a 105,0 | 103,3 | **100,1** | 133,4 |
| População mundial de 2022 (milhões) | 8.066 a 8.090 | 8.056 | **7.663** | |
| População mundial de 2025 (milhões) | 8.234 a 8.263 | 8.224 | **7.792** | 8.229 |
| Bens militares de 2022 (% do PIB) | 0,83 a 1,00 | 0,90 | **0,31** | |
| Dívida pública de 2022 (% do PIB) | 15,9 a 17,0 | 16,3 | **12,5** | |
| Soldados de 2022 (milhões) | 22,0 a 22,2 | 22,1 | **20,7** | |
| Alfabetização mundial de 2025 | 0,803 a 0,806 | 0,804 | **0,833** | |

- **O teto da CV1 funciona no perfil:** o pico da França é 60 % dos homens de 18 a 45 anos (173 % na
  rodada de 90 chaves, em 1985) e o da Bélgica 45 % (era 74 %).
- **Com a CV1 alguns números saem da faixa por pouco:** a população de 2022 e 2025 (−0,1 %, em 2025
  mais perto do real), os bens militares de 1985 (1,12 % do PIB contra 1,02 a 1,11), a dívida de 1985
  (30,5 % contra 29,9 a 30,4) e os soldados da França em 2022 (1,31 milhão contra 1,33). É uma rodada
  só contra nove, então não dá para separar o efeito da regra do acaso.
- **O `depot_cap` fica fora** porque o mundo perde cerca de 5 % da população e 3 a 4 % do PIB. A queda
  aparece em todas as rodadas com ele (PIB de 2022 entre 100,1 e 100,8 tri) e em nenhuma sem. Ela se
  concentra em poucos países: a URSS termina com 517 milhões de pessoas contra 587 a 593, a Turquia com 63
  contra 109 a 113. A hipótese, ainda não provada, é que a sobra militar que o teto libera paga escola
  e saúde mais cedo e adianta a queda da natalidade.
- **A `depot_ammunition` fica fora junto:** foi aprovada com o teto, e o dono decidiu sem saber desse
  efeito. Com as duas, a munição que chega à França vai de 30 para 92 % do pedido em 1965 e de 18 para
  50 % em 1985. As duas voltam ao dono.
- **2026-12-23:** o dono ligou a `depot_ammunition` sozinha (DA1); o `depot_cap` continua fora. Medida
  em 60 anos, cinco pares, no rd1 de 94 chaves com `schools_on_account`: a população mundial de 1984 não
  muda, o PIB mundial varia +0,2 % (de 0,0 a +0,3 % por par) e nenhum dos 280 números do placar passa do
  ruído. A queda da tabela acima vem do teto, não da munição.

### Os exércitos dos países pequenos (FM1a, 2026-12-23)

O dono ligou `forces_1925_minor` sozinha: dezoito países que tinham exército em 1925 e apareciam sem nenhum começam com a
sua força permanente. Medida em 60 anos × 10 pares contra o perfil de 98 chaves, com o critério escrito antes:

| Mundo em 1984 | 98 chaves | Diferença com 99 | t (reprova acima de 2,8) |
|---|---:|---:|---:|
| População | 5,298 bi | −0,02 % | −0,8 |
| PIB | 47,1 tri | −0,21 % | −0,9 |
| Alfabetizados | 66,1 % | −0,09 % | −2,3 |
| Expectativa de vida | 62,7 anos | −0,05 % | −1,4 |
| Mortes por mil | 11,6 | +0,10 % | +1,2 |

- **O segundo item também passa:** nenhum dos dezoito perde mais de 10 % do PIB em 1930. O pior é o Afeganistão, com
  −2,7 % na mediana dos pares.
- **O custo fica nos dezoito e dura.** Juntos, em 1984, eles têm PIB 2,1 % menor (t −5,5), 0,25 % menos gente (t −3,4) e
  mortalidade 1,8 % maior (t +12), com 15 % mais bens militares por PIB. O critério não olhava esse grupo em 1984.
- **Soldados no mundo:** 17,8 milhões em 1984, contra 16,3 milhões sem a chave.

### A lei de conscrição por anos de ameaça (MB2, 2026-12-23)

O dono ligou `law_by_years` sozinha, sem a qualidade de 1925 nem o treino por classe: a lei só endurece depois de cinco
janeiros de ameaça alta e volta atrás depois de cinco de ameaça baixa (`ai.pt-BR.md`). Medida em 60 anos × 10 pares, com o
critério escrito antes, sobre o perfil sem e com `forces_1925_minor`. O perfil de hoje é o segundo caso:

| Mundo em 1984, diferença com a chave | Sobre 98 chaves | t | Sobre 99 (com FM1a) | t (reprova acima de 2,8) |
|---|---:|---:|---:|---:|
| População | −0,01 % | −0,3 | −0,01 % | −0,5 |
| PIB | −0,07 % | −0,3 | −0,09 % | −0,4 |
| Alfabetizados | 0,00 % | 0,0 | +0,02 % | +0,5 |
| Expectativa de vida | +0,03 % | +1,1 | +0,06 % | +2,1 |
| Mortes por mil | −0,05 % | −0,6 | −0,14 % | −1,6 |
| Pior dos 18 países da FM1a, PIB de 1930 | −0,4 % | | −0,4 % | |

- **Soldados no mundo em 1984:** 15,9 milhões, contra 17,8 milhões com 99 chaves.
- **Nos dezoito países da FM1a,** juntos, em 1984: 5,1 % menos bens militares por PIB (t −6,0), PIB igual dentro do ruído
  (+0,3 %, t +0,9) e 0,23 % menos gente (t −2,8), com 0,25 % menos nascimentos (t −3,1). O critério não olhava esse grupo em 1984,
  e por que os nascimentos caem não foi medido.
- **Falta avaliar jogando:** o dono pediu que se veja depois se a regra deixa o jogo mais divertido.

### A fome é falta de comida, combustível, roupa e casa (FO1, 2026-12-23)

O dono ligou `basics_by_own_goods`: a falta de banco ou de serviço deixa de contar como fome (`population.pt-BR.md`). Medida em
101 anos × 4 pares, com o critério escrito antes, no perfil de 98 chaves, **antes** da FM1a e da MB2:

| | Sem | Com |
|---|---:|---:|
| Expectativa de vida de 1935, erro médio de oito países (anos) | 4,1 | 2,5 |
| Expectativa de vida de 1950, erro médio de dez países (anos) | 4,7 | 3,6 |
| População mundial de 1950 | | +0,3 % a +0,4 % |
| População mundial de 2025 | | −0,5 % a +0,1 % (ruído) |
| PIB mundial de 2025 | | +0,9 % a +1,9 % (mediana +1,3 %) |

- **Custos aceitos:** o Japão de 1935, que já vivia demais no jogo, vai de 52,7 para 54,6 anos (real 48,2); as mudanças por
  direitos do trabalho caem de 9 ou 10 para 2 no mundo; as ondas de emigrantes que seguem parentes levam 49 % menos gente.
- **População de 2025, por país:** soma +6,7 milhões, mediana +0,007 milhão; quem mais pesa é a Alemanha (+7,8 milhões).
- **Conferência no perfil final** (com a FM1a e a MB2; 101 anos × 4 pares, regra de decisão escrita antes de ler os pares 2 a
  4): os cinco itens passam. O erro da expectativa de vida cai de 37 % a 41 % em 1935 e de 24 % a 25 % em 1950. A população
  de 1950 sobe de 0,30 % a 0,36 %.
- **População mundial de 2025 na conferência:** +1,0 %, +0,2 %, +0,2 % e −0,0 %. O jogo já tem gente demais nesse ano, e a
  distância até os 8,2 bilhões reais muda em +89,8, +16,0, +18,8 e −3,6 milhões: mediana de +17,4 milhões, abaixo dos 47,3
  milhões que separam as rodadas sem a regra. No par de +89,8 a diferença vem de nascimentos, sobretudo na Índia e nas
  colônias, que trocam de sinal entre os pares; a causa disso não foi medida.
- **PIB mundial de 2025 na conferência:** +0,4 % a +1,6 % (mediana +0,9 %). População por país: soma +14,5 milhões, mediana
  +0,002 milhão; a Alemanha é quem mais pesa (+7,8 milhões).

### A família gasta tudo o que não poupa (QD1, 2026-12-26)

O dono ligou `households_spend_spare` (`economy.pt-BR.md`, "A manutenção como reposição"): o que passa do teto de consumo
deixa de ir para o fundo de investimento. Entrou sozinha, sem a `opening_at_rest` nem a `upkeep_replaces_wear`, e por decisão:
não houve critério de aprovação. Uma rodada de 101 anos por versão, sem banda de amostras; o PIB real é o de Maddison.

| PIB mundial, trilhões | Real | 101 chaves | 102 chaves | Simulado ÷ real, antes e depois |
|---|---:|---:|---:|---:|
| Hash de 10 anos | | `dd5aff25…` | `a0f9683d…` | |
| Hash de 101 anos | | `732bb55f…` | `14847746…` | |
| 1929 | 6,25 | 6,03 | 5,84 | 0,96 e 0,93 |
| 1933 | 5,62 | 7,25 | 6,80 | 1,29 e 1,21 |
| 1950 | 8,49 | 14,29 | 13,28 | 1,68 e 1,56 |
| 1984 | 35,86 | 47,52 | 41,60 | 1,33 e 1,16 |
| 2000 | 60,52 | 72,16 | 63,62 | 1,19 e 1,05 |
| 2022 | 133,38 | 109,99 | 93,50 | 0,82 e 0,70 |

- **O fim do século piora.** O jogo já crescia pouco depois de 2000 e agora cresce menos: em 2022 faltam 30 % do PIB real, contra
  18 % antes. O erro por país, ponderado pelo PIB real, cai em 1950 (0,498 para 0,425) e em 1984 (0,409 para 0,326), e sobe em
  2000 (0,403 para 0,452) e em 2022 (0,742 para 0,835). Os Estados Unidos de 2022 vão de 0,86 para 0,63 do real.
- **A população não muda:** no máximo 0,41 % a menos nos anos lidos, em 2000.

De 1925 a 1933 (dois pares de rodadas, 4 e −4), PIB da metrópole com 1925 = 100. Cada célula traz os dois pares:

| | Real em 1929 | Antes | Depois | Real em 1933 | Antes | Depois | Distância média de 1926–33, antes | Depois |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Estados Unidos | 112,7 | 112,5 e 112,2 | 102,3 e 102,3 | 78,3 | 139,2 e 139,7 | 116,8 e 117,5 | 21,2 e 21,2 | 15,0 e 15,4 |
| Reino Unido | 108,4 | 112,8 e 112,3 | 110,4 e 111,1 | 105,9 | 131,3 e 132,2 | 127,5 e 128,5 | 11,0 e 11,1 | 9,0 e 9,4 |
| França | 114,8 | 116,0 e 115,9 | 113,0 e 113,6 | 105,0 | 139,3 e 138,8 | 132,0 e 132,2 | 13,9 e 13,5 | 11,0 e 11,0 |
| Alemanha | 117,5 | 116,8 e 116,5 | 114,8 e 115,0 | 105,2 | 138,3 e 142,0 | 135,6 e 137,1 | 13,3 e 13,7 | 11,9 e 12,4 |

- **Os Estados Unidos param antes da crise.** De 1926 a 1929 o PIB deles quase não cresce; 1929 batia com o real e agora fica 10
  pontos abaixo. A média de 1926–33 melhora porque o crescimento falso de 1930 a 1933 diminui.
- **A crise de 1930 continua faltando nos quatro.**
- **Gasto dos Estados Unidos em 1929,** em % do PIB a preço-base: famílias de 60,0 para 69,4; obra privada (pontos de construção) de 12,5 para 8,8;
  bens comprados para obra de 6,3 e 6,5 para 2,7 e 2,6; manutenção de 7,4 e 7,3 para 4,8. O fundo gasta 16 %, contra 26 % antes.

### O costume da família pequena, a escola por conta e o imposto que volta (NE2 e ES2, 2026-12-23)

O dono ligou as três sabendo que duas reprovam em parte do próprio critério: a `fertility_custom` em três dos cinco itens
(`fertility-schooling.pt-BR.md`, seção 5) e a `taxes_climb_back` no item 2 (`tax-floor.pt-BR.md`, seção 5). Medidas
em 101 anos × 3 pares contra o perfil de 95 chaves; mesmos territórios do real, média dos três pares:

| | Real | 95 chaves | + `schools_on_account` | + `fertility_custom` | + `taxes_climb_back` (98, perfil) |
|---|---:|---:|---:|---:|---:|
| Hash de 10 anos | | `f75f67e5…` | | | `c265c272…` |
| Hash de 101 anos | | `57746df6…` | | | `ef0f03ee…` |
| População de 2025, bilhões | 8,23 | 8,21 | 7,84 | 8,69 | 8,69 |
| População de 2025 sem a China | 6,81 | 6,19 | 5,81 | 6,52 | 6,52 |
| População de 2000 sem a China | 4,90 | 4,91 | 4,75 | 5,16 | 5,16 |
| Filhos por mulher em 1984, sem a China | 3,95 | 3,73 | 3,53 | 3,85 | 3,86 |
| Filhos por mulher em 1984, África | 6,12 | 4,94 | 4,48 | 5,28 | 5,30 |
| Filhos por mulher em 2015, sem a China | 2,71 | 2,15 | 2,01 | 2,08 | 2,06 |
| Filhos por mulher em 2015, África | 4,55 | 2,39 | 2,15 | 2,15 | 2,15 |
| PIB mundial de 2025 contra o de 95 chaves | | | −0,9 % | +3,4 % | +5,4 % (t 13) |

- **O total de 2025 com a China fica mais longe do real** (de −0,2 % para +5,6 %). O acerto de antes era compensação: sobrava
  gente na China, que no jogo não tem a política do filho único, e faltava no resto. Sem a China, 2025 vai de −9,1 % para
  −4,3 %, 2000 piora (de +0,2 % para +5,2 %) e os nascimentos de 2015 ficam um pouco mais baixos, já abaixo do real.
- **Quem mais pesa:** em 2025 a população sobe 5,7 % (mediana dos países +0,7 %), com a China em +148 milhões (+7,3 %) e a
  União Soviética em +16,4 %. No PIB, a União Soviética (+15,3 %; mediana +2,3 %).
- **Por que a União Soviética cresce tanto.** *Medido:* a queda dos nascimentos dela atrasa. São 5,8 filhos por mulher em 1955
  (5,5 no perfil de 95 chaves), 4,9 em 1965 (4,4), 3,6 em 1975 (3,0) e 2,5 em 1984 (2,2); depois as duas linhas se juntam
  em 1,75. A diferença aparece com a `fertility_custom` sozinha (+10,9 % de gente em 1984) e não com a
  `schools_on_account`. *Lido no código:* a escola ganha desde 1925 passa a pesar 0,20 em vez de 0,57, e o costume sobe devagar,
  em direção ao quanto a própria família de línguas já andou; quem parte de muitos filhos espera mais. *Não medido:*
  quanto cabe a cada um desses dois. O ponto de partida já era errado antes da regra (cerca de 6 filhos em 1950, contra 3,1
  no real), e ela o prolonga. No PIB, +8,2 % vêm com as duas primeiras chaves, menos que os +16,6 % de gente; o resto, até
  +15,3 %, vem com a `taxes_climb_back` (*medido*), por um caminho *não explicado*.
- **A renda por pessoa do mundo não sai do ruído** em 1950, 1984, 2000, 2010 e 2025. A dívida pública de 2025 cai 5,0 pontos do PIB.
- **O imposto perdido por cortes que não voltavam** vai de 2,58 para 1,12 % do PIB mundial em 2010 e de 5,67 para 1,91 % em 2025
  (com as outras duas chaves já ligadas), e nenhum país troca de sentido mais de 5 vezes entre 1996 e 2025.
- **Custo:** nenhum que se meça. Em 101 anos, 912 s de CPU contra 911 s do perfil de 95 chaves (uma rodada de cada, ao mesmo
  tempo, 2 threads). Em 10 anos, três rodadas alternadas de cada: 48 a 70 s contra 53 a 67 s, mais variação entre
  rodadas que diferença entre perfis; a máquina tinha outras cargas.

Versões anteriores: 88 chaves (sem a migração, `main` `133754cb`), na tabela acima; 83 chaves (sem
a WR1, `main` `b9ceeeef`) 10 anos `243cbbb3…`, 101 anos `4c030e02…`; 81 chaves (sem as duas de confiança, `main` `cae6cabd`) 10 anos `b6a930be…`, 101
anos `903c354e…`. A tabela abaixo é da versão de 81 chaves.

### Grupo por grupo

Cada coluna liga um grupo a mais sobre a anterior (101 anos, `main` `00492133`; o #606 não muda
hash). "Com" é com `account_by_people`; "sem" é sem ela.

| | base | c1 com | c2 com | c3 com | c4 com | c2 sem | c3 sem | c4 sem (perfil) |
|---|---|---|---|---|---|---|---|---|
| Mundo 1975 | 30,8 tri | +0,6 % | +4,4 % | +8,8 % | +7,8 % | +3,5 % | +8,9 % | +8,7 % |
| Mundo 2025 | 101,3 tri | −1,7 % | +1,2 % | +5,9 % | +5,1 % | +1,4 % | +5,7 % | +6,5 % |
| Independências (acordo/domínio/revolta) | 79/4/0 | 0/0/324 | 0/0/302 | 0/0/304 | 0/0/305 | 44/25/6 | 43/27/4 | 44/26/4 |
| Ainda colônia no fim | 0 | 24 | 21 | 19 | 20 | 12 | 12 | 12 |
| Erro log. do PIB 2022 | 0,95 | 0,92 | 0,87 | 0,83 | 0,80 | 0,88 | 0,80 | 0,83 |
| Correlação de posto do PIB pc 2022 | 0,59 | 0,58 | 0,61 | 0,64 | 0,64 | 0,64 | 0,64 | 0,64 |
| Hash 101 anos | `5aa148ec` | `58e4d03d` | `8f9f82eb` | `c59b6b3d` | `f4d9492b` | `c07385c3` | `e9b88b5f` | `903c354e` |

Os grupos: c1 = `self_rule_by_bond`, `colony_migration_distance`, `account_full_value` (e
`account_by_people` no "com"); c2 = `split_nontradeables`, `split_state_buyers`,
`secession_trade`, `secession_debt`; c3 = `seed_state_split`, `seed_state_budget`,
`own_input_fix`, `banking_law`, `gradual_switches`; c4 = `claim_held` e H2–H7. A semente (c3) é o
passo que passa dos 5 %.

### Por que `account_by_people` fica fora

Bisseção do c1, uma chave por vez sobre a base (101 anos):

| Chave sozinha | Independências |
|---|---|
| `self_rule_by_bond` | 71 acordo + 12 domínio = 83, sem atraso |
| `colony_migration_distance` | igual à base |
| `account_full_value` | 40 acordo + 30 domínio = 70; 13 ainda colônia, sem revolta |
| `account_by_people` | 306 revoltas em 82 unidades; 20 ainda colônia |

O freio da independência pela alfabetização e pelo vínculo (decisão do dono de 2026-11-18) não
atrasa: o `self_rule_by_bond` sozinho mantém as 83 saídas por acordo. O atraso vem do
`account_by_people`. Ele multiplica o custo internacional pela fatia da unidade no povo colonial do
mundo. O custo fica sempre abaixo do valor, a metrópole sempre recusa e toda saída vira revolta. A
metrópole quase sempre reconquista, o movimento recomeça na metade da marca (GC5) e a unidade
revolta de novo 10 ou 15 anos depois: mediana de 4 revoltas por unidade, até 9. As saídas em bloco
(1989, 2017) são essa coorte somada à conferência anual de 2 de janeiro, não um processo gradual.

Duas variantes, medidas sobre o c1 em ramo descartável:

| | c1 | piso 250 | piso 500 | reinício em 0 |
|---|---|---|---|---|
| Acordo/domínio/revolta | 0/0/324 | 12/21/53 | 26/36/8 | 0/0/227 |
| Revoltas por unidade (mediana, máx.) | 4, 9 | 0, 7 | 0, 4 | 3, 5 |
| Ainda colônia no fim | 24 | 35 | 18 | 40 |
| Mundo 2025 contra a base | −1,7 % | −1,6 % | +0,2 % | −1,8 % |

O piso é o fator por pessoas com um mínimo (por mil). Com piso 1000 a chave é igual a desligada; 250
e 500 são pontos da curva, sem valor histórico medido. O reinício em 0 só alonga o ciclo (19 a 29
anos) e deixa mais colônias. A decisão AB1 do dono (2026-12-05) deixou a chave fora.

## Para a calibração

- **O `walk` sem zona morta decide os EUA dos anos 1960.** É o primeiro item: sem ele, nenhuma
  comparação de 101 anos mede bem os EUA. Ele também segura a `contagion_pull`.
- **A semente corrigida dá +9 % ao mundo sem os EUA.** Ao ligar as regras, a referência de PIB
  muda.
- **`account_full_value` deixa 12 unidades colônia até 2025** no perfil (13 sozinha), sem revolta.
- **Argélia × França:** no perfil, a única revolta; volta a cada 10 anos (1965–95) pelo reinício
  da GC5.
- **Ligar o perfil como padrão do `rules.ron`:** cada teste passa a fixar as suas chaves.

Todas as rodadas estão em `~/Projects/bf-wt-rd1/target/rd1/` e `target/rd2/` (fora do repositório).

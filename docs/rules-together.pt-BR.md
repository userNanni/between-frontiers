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
| `secession_trade` (NLD2) | `trade_gross` e `trade_by_pair` | não, e as duas que ela pede também não | placar do PIB 0,87 → 0,91; posto 0,63 → 0,61 |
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

A `secession_trade` fica inerte nesta rodada: o perfil cheio não liga `trade_gross` nem
`trade_by_pair`. Ligar essas duas é outra conta: muda o comércio do mundo todo.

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

- **Placar de 2025:** 0,53 / 0,82 / 0,62, contra 0,52 / 0,90 / 0,69. O posto fica em 0,64.
- **Independências:** 83 nas duas.

Passa dos 5 %, então foi feita a bisseção.

## A bisseção por grupo

Cada grupo foi ligado sozinho sobre a base. Medido:

| Grupo | Chaves | Mundo 2025 | Sem os EUA 2025 | EUA 1975 | Posto |
|---|---|---|---|---|---|
| Fronteiras | I2, NLD4 | −2,6 % | −2,3 % | −2 % | 0,63 |
| Separação | NLD1, NLD2 (inerte), NLD3 | −1,4 % | −0,3 % | −1 % | 0,57 |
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

## Para a calibração

- **O `walk` sem zona morta decide os EUA dos anos 1960.** É o primeiro item: sem ele, nenhuma
  comparação de 101 anos mede bem os EUA. Ele também segura a `contagion_pull`.
- **A semente corrigida dá +9 % ao mundo sem os EUA.** Ao ligar as regras, a referência de PIB
  muda.
- **A `secession_trade` só vale com `trade_gross` e `trade_by_pair`.** Decidir se essas duas
  entram no perfil é outra rodada.

Todas as rodadas estão em `~/Projects/bf-wt-rd1/target/rd1/` (fora do repositório).

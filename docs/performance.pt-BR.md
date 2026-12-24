# Desempenho do tick

Guia curto para quem escreve ou muda um sistema da simulação. Sai do perfil da rodada de
otimização de 2026-11-17 e é atualizado a cada otimização que entra. A regra de fundo continua a
do `CLAUDE.md`: otimização não muda o hash.

## Onde o tempo vai hoje

Rodada de 101 anos na `main` (`20bb87c1`, 2026-11-30, chaves do `rules.ron`, 2 threads, tempo
de simulação de 227 s, 552 s de CPU de usuário). Entre parênteses, o perfil de 2026-11-17
(`7b10b48`, 229 s): as regras novas, desligadas, não aparecem.

| sistema | cadência | total | parte | média por execução |
|---|---|---|---|---|
| `economy-week` | semanal | 185 s (185) | 81 % | 35 ms |
| `demography` | mensal | 17 s (19) | 8 % | 14 ms |
| `economy-investment` | mensal | 12 s (13) | 5 % | 9,7 ms |
| `economy-labour` | mensal | 3,2 s (3,8) | 1 % | 2,6 ms |
| `forces` | semanal | 2,9 s | 1 % | 0,54 ms |
| `research` | mensal | 2,1 s (2,4) | 1 % | 1,8 ms |
| `politics` | diária | 2,0 s (2,1) | 1 % | 0,05 ms |
| `influence` | mensal | 1,0 s (1,0) | 0,5 % | 0,9 ms |
| `economy-year` | anual | 0,9 s (0,9) | 0,4 % | 8,9 ms |

Com as chaves maiores ligadas, uma rodada de 101 anos de cada, nada passa do orçamento abaixo:
`war,crisis` leva `forces` a 0,72 ms por semana; `independence` leva `influence` a 4,1 ms por
mês e custa 0,02 ms por dia no próprio sistema; `media,media_effects` e `community_support`
(#439) não têm custo visível. A diferença no `economy-week` ficou dentro do ruído (±7 %) em
todas. O bench não imprime as guerras: a rodada `war,crisis` mudou o hash, mas não diz se houve
combate.

- **O custo já não cresce com o século.** O tempo por década fica entre 20 e 21 s de 1935 a 2025
  (parede do passo, 2 threads), embora os níveis de planta cresçam 6×. O guia de 2026-11-17 dava
  de 16 a 35 s. O que crescia eram as plantas paradas, custeadas toda semana; desde o #155 elas
  pulam as somas de zero, e a rodada do #155 já oscilava de 18 a 31 s por década, sem tendência.
  O custo do semanal é por entrada de planta e por pop, não por nível, e o número de entradas
  quase não muda. O tempo por década é de parede e tem ruído: compare a tendência, não uma
  década.
- **Dentro do semanal** (amostragem de pilha, 10 anos desde 1925, 1 thread, 2 435 amostras, em
  `20bb87c1`): `settle_region` 25 %, `plan_pop` 16 %, o comércio por par 20 % (dos quais `swap`,
  a troca de variedades, é 8 % do total), `region_orders` 3 %, `need_mix` 2 %. A demografia dá
  7 % das amostras e o investimento 6 %. Cerca de 35 % do custo próprio é aritmética `Fixed`
  (`div_round_scale` sozinho 21 %) e cerca de 7 % é `malloc`/`free`/`memcpy`.
- **Depois do #447** (par de 101 anos no mesmo slot, sem build na máquina, 2 threads, mesmo
  hash `facbc89b`): o main `cbe42be1` gastou 408 s de CPU e 161 s de simulação; com o #447,
  279 s e 116 s. A rodada de 101 anos ficou 31,6 % mais barata.
- **Fim da rodada de 2026-11-30** (mesmo par, `cbe42be1` contra `3e549fac`, com #447, #448, #449
  e #450, carga de 1,6 a 2,7): 408 → 246 s de CPU (**−39,6 %**) e 161 → 102 s de simulação, hash
  `facbc89b` igual. Com o #445, que já está na base do par, a rodada tirou perto de 42 % da CPU
  do século (conta: os pares de 10 anos multiplicados).
- **Perfil depois da rodada** (10 anos, 1 thread, 1 188 amostras contra 2 348 no `cbe42be1`):
  `settle_region` 15 %, `plan_pop` 12 %, `swap` 7 %, `region_orders` 3 %, `split_exact_into` 3 %.
  Por sistema, o comércio por par dá 20 % das amostras, a demografia 10 %, o investimento 9 % e
  o `apply` do semanal 5 %.
- **Paralelismo do semanal: medido, não feito** (2026-11-30, `3e549fac`, relógio por trecho num
  binário temporário, 10 anos, 520 semanas, uma unidade só, carga de 1,6 a 2,1). A simulação de
  10 anos leva 15,0 s com 1 thread, 9,4 s com 2 e 6,9 s com 4. O `compute` semanal, em ms:

  | trecho | 1 thread | 2 threads | 4 threads | tipo |
  |---|---|---|---|---|
  | pedidos por estado (`region_orders`) | 3 868 | 2 090 | 1 176 | paralelo |
  | soma por mercado | 149 | 149 | 153 | serial |
  | `local::clear` e sobras | 139 | 139 | 145 | serial |
  | comércio por par | 3 382 | 1 953 | 1 313 | paralelo por bem, ~500 ms seriais dentro |
  | `clear_market` por mercado | 184 | 189 | 204 | serial |
  | `local::finish`, estoques, `market_wages`, preço mundial | ~100 | ~100 | ~110 | serial |
  | liquidação por estado (`settle_region`) | 2 651 | 1 443 | 851 | paralelo |

  O `apply` do semanal soma ~580–620 ms seriais. Tudo o que é serial dá ~1,1 s de 9,4 s com 2
  threads (12 %), 18 % com o `apply`. Teto, se tudo ficasse paralelo (conta, não medida): 8 a
  9 % de parede com 2 threads e cerca de 15 % com 4, em quatro ou cinco PRs no `week.rs`. Nenhum
  trecho sozinho passa de 3 % com 2 threads, e a rodada parou aqui. Não baixa a CPU, só a espera.
  Para quem retomar (vale mais numa máquina com mais núcleos): o primeiro alvo é o serial do
  comércio por par (~2,7 % com 2 threads), depois o `apply` (até 3 %), a soma por mercado com o
  `local::clear` (~1,5 %) e o `clear_market` (~1 %). Os ramos `perf/week-apply-parallel` e
  `perf/week-middle-parallel` (base do #186) ficam como registro; reescrever é mais simples que
  rebasear.
- **Opções de build: medidas, não adotadas** (2026-11-30, mesmo hash em 10 e em 101 anos, com
  e sem `war,crisis`). Em 10 anos, 1 thread, 3 rodadas intercaladas com carga ~1, LTO `fat` com
  `codegen-units=1` e `panic=abort` tira 4,2 % da CPU; sem `panic=abort`, 3,4 %; LTO `thin`,
  1,2 %; só `codegen-units=1`, 1,0 %. No par de 101 anos (2 threads, mesmo slot) o LTO `fat` com
  `panic=abort` tira só 2,6 % (465 → 453 s). O build de uma mudança no `bf-sim` vai de 60 s para
  170 s: os 110 s a mais por build de base pagam umas 10 rodadas de 101 anos, e o ganho fica
  abaixo dos 5 % que valeriam para o pacote do jogo. Nem o `release` nem um perfil `bench`
  separado usam LTO.
- **Escala:** os sistemas rodam um de cada vez (quase todo tick tem um sistema só; o semanal
  roda sozinho na segunda-feira). O paralelismo está dentro do sistema: os dois `par_iter` por
  estado do semanal, que somam 82–85 % das amostras. Seriais: o trecho entre os dois (soma por
  mercado, comércio mundial, `clear_market`, `local::finish`, `market_wages`) e todo `apply`,
  15–18 % do tick. Pela lei de Amdahl, o teto é 1,7× com 2 threads, 2,5× com 4 e 2,9× com 6. O
  hash é o mesmo com 1, 2, 4 e 6 threads.
- **O bench conferia o save simulando o século duas vezes.** Desde o #141 a conferência retoma de
  um save feito durante a rodada principal: a CPU de uma rodada é cerca de 1,5 × o tempo de
  simulação impresso (era 2 ×).

### Ganhos das rodadas de 2026-11-17 e de 2026-11-30

Todos com o hash igual ao da `main`. Base de 101 anos: 1174 s de CPU em `7d851c1`, 2 threads.

| PR | mudança | CPU |
|---|---|---|
| #141 | o bench confere o save a partir de um save da rodada principal | −25 % da rodada |
| #146 | `Fixed` em linha entre crates | −8 % (2 e 10 anos) |
| #150 | multiplicação de `Fixed` em 64 bits quando cabe | −6 % em 10 anos, −3,5 % em 101 |
| #155 | planta parada não passa pelas somas de zero | −18 % em 10 e em 101 anos |
| #156 | lista de pedidos do pop alocada uma vez | −7 % em 2 e 10 anos (incerto) |
| #445 | `settle_region` toma os pesos dos empregos, o recíproco da soma e a parte de cada insumo uma vez por semana por método, não por planta | −3,4 % em 10 anos |
| #447 | arredondamento de `Fixed` pela escala na magnitude, sem ramo sobre o resto | −32 % em 10 anos; em 101 anos, 408 → 279 s (−31,6 %) |
| #448 | soma e subtração de `Fixed` em 64 bits, com o mesmo corte | −7,4 % em 10 anos |
| #449 | os pedidos dos pops de um estado numa lista só, cada pop uma faixa | −2,8 % em 10 anos |
| #450 | `split_exact_into` escolhe os maiores restos por uma chave de 128 bits | −1,9 % em 10 anos |
| #445 a #450 | a rodada inteira, par de 101 anos `cbe42be1` × `3e549fac` (o #445 já na base) | 408 → 246 s (−39,6 %) |

Medidos e fechados sem PR, abaixo de 1 % (10 anos, 1 thread, 3 rodadas intercaladas numa
unidade só, 2026-11-30): a troca de variedades lendo a oferta do bem como uma coluna, −0,7 %
(`perf/swap-by-good`); a lista de necessidades do `plan_pop` num buffer por estado, −0,6 %
(`perf/plan-pop-scratch`).

Lições para sistema novo:
- **O que só soma zero, pule.** Somar zero com saturação não muda nada; testar e pular é exato.
  Mas o que a entidade parada ainda precisa atualizar (utilização, razão de insumos) continua.
  O teste compara as duas variantes na transição de zero para não zero.
- **A conta de `Fixed` é o piso, mas o piso tinha folga.** Perto de metade do semanal é
  multiplicação e divisão. O #447 mudou só a forma do arredondamento do produto (a mesma regra,
  na magnitude e sem ramo) e tirou 32 % da CPU. Antes de cortar contas, olhe o custo próprio das
  funções de `fixed.rs` no amostrador: uma função pequena chamada bilhões de vezes vale mais que
  qualquer laço do jogo.
- **Meça numa unidade só.** Três medidas em slots paralelos, com build ao lado, deram de 38 a
  49 s para o mesmo binário. Os pares que valem saem de uma unidade que roda as formas
  intercaladas uma depois da outra, sem build na máquina.

### Rodada de 2026-12-03: o perfil cheio

O **perfil cheio** desta rodada ligava 63 chaves de guerra, IA e diplomacia de uma vez (desde
2026-12-04 são 65, veja abaixo): as do perfil padrão
(`rules.ron`) mais estas, em `BF_RULES` separadas por vírgula: `war` `crisis` `crisis_mobilise` `negotiation` `reputation` `relations` `clause_tests` `ledger_record` `ai_alliance` `ai_agreements` `ai_budget` `ai_cause` `ai_crisis` `ai_denounce` `ai_deterrence` `ai_economic_pressure` `ai_fleet` `ai_fronts` `ai_honour` `ai_join_war` `ai_mobilise` `ai_nuclear` `ai_peace` `anti_war` `arms_abroad` `arms_by_type` `arms_secret` `army_transport` `blockade_grievance` `civil_war` `coalition_peace` `colonial_cost` `colonial_value` `commission_territory` `equip_abroad` `fallout_by_burst` `fallout_deaths` `fleet_fuel` `fleet_missions` `force_aging` `forces_1925_standard` `fronts` `guerrilla_garrison` `loyal_local_forces` `helicopter` `launcher_range` `lost_territory` `merchant_grievance` `occupation_resistance` `occupied_works` `occupier_works` `reserve_cohorts` `resettlement` `revisionist_drive` `rival_aid` `scorched_earth` `shadow_ai` `supply_path` `threat_orders` `war_economy` `war_memory` `warhead_cap` `independence`.

Primeira medida, sobre `2fab01a2`, 101 anos, 2 threads:

| perfil | hash | CPU | simulação |
|---|---|---|---|
| padrão | `facbc89b` | 310 s, com carga de 12 a 13 | 119 s |
| cheio | `ce4035a7` | 1 819 s | 1 213 s |

- No perfil padrão o hash é o mesmo de 30/11. A medida com a máquina carregada não vale
  como comparação; a de 30/11, limpa, deu 246 s.
- No perfil cheio o custo por década crescia: 27 s em 1935, 173 a 219 s depois de 1995.
- Quatro sistemas mensais passavam do orçamento de 8 ms: `ai_crisis` com 284 ms por execução,
  `shadow-ai` com 262 ms, `ai_economic_pressure` com 87 ms e `ai_budget` com 86 ms.
- No perfil de 60 anos com 1 thread, `memcmp` era 49,8 % das amostras.

A causa era uma só: `relations::measure`, chamada por 9 sistemas de IA todo mês, percorria para
cada par de países as listas de causas e de acordos, que só crescem, comparando tags.

| PR | mudança | CPU (perfil cheio, 60 anos, par de 3 rodadas) |
|---|---|---|
| #535 | causas, acordos, suspeitas e reivindicações viram conjuntos montados uma vez por chamada | 577 → 252 s (−56 %) |
| #539 | quebras de tratado agrupadas por quem quebrou, uma vez por mês (`shadow::reparation`) | 214 → 203 s (−5,0 %) |
| #540 | inimigo comum por linhas de bits por país, não por n³ buscas em `BTreeMap` | 220 → 197 s (−10,5 %) |
| #542 | `Lands::of` lê as comunidades de cada região uma vez e só os países da cultura | 182 → 179 s (−1,8 %) |

Depois da rodada, com #535, #539, #540 e #542, 101 anos com 2 threads:

| perfil | hash | CPU | simulação |
|---|---|---|---|
| cheio | `ce4035a7` | 366 s | 175 s |
| padrão | `facbc89b` | 249 s | 103 s |

- O perfil cheio passou de 1 213 para 175 s de simulação. Por década, em segundos de parede,
  o custo era 27, 45, 85, 113, 77, 112, 173, 219, 173 e 173; agora é 12, 12, 13, 17, 15, 16, 16,
  27, 18 e 20.
- No perfil cheio, `ai_crisis` caiu para 8,5 ms por execução e `shadow-ai` para 10,5 ms. Os
  outros sistemas de IA ficaram abaixo de 4 ms.
- O padrão ficou igual ao de 30/11.
- O `economy-week` custa 75 s no perfil padrão e 82 s no cheio, com carga baixa. A guerra quase
  não pesa no semanal, que continua sendo o núcleo já tratado em 30/11.

Lições:
- **Lista que só cresce, lida por par.** A regra 7 abaixo não vale só para o laço por planta. Uma
  varredura de `causes`, `breaches` ou `agreements` dentro do laço de pares de países é O(n² × k),
  e k cresce com o século. Monte o conjunto (ou o índice por quem) uma vez antes do laço. Se o
  conjunto guarda só o sim/não de "existe", o resultado não muda.
- **Tag no laço quente.** `countries.iter().nth(c)` e a comparação de `String` por par custaram
  metade da CPU do perfil cheio. Resolva a tag para índice uma vez; dentro do laço, compare `u16`.
- **Meça o perfil cheio, não só o padrão.** Com as chaves desligadas, o custo dos sistemas de
  IA não aparece. Um perfil de 60 anos com 1 thread e todas as chaves ligadas acha o que o
  perfil padrão esconde.
- **`measure` é chamada por 9 sistemas de IA.** Sistema novo que precise de `Relations` paga a
  medida inteira de novo. Medida de 2026-12-05 (cheio + I1, main `9d468b61`, relógio por trecho):
  - **Custo:** 55,0 s em 5 425 chamadas em 101 anos (~4,5 por mês, 10 ms cada), ~10 % do `%U`.
    Os pares levavam 22,6 s, o `Lands::of` 13,3 s, os componentes 8,5 s e o laço dos países 6,7 s.
  - **Medir uma vez por mês e repartir muda o hash.** Os chamadores rodam em dias diferentes, e
    entre eles o semanal, a demografia e a política diária mudam o que a medida lê (plantas,
    povos, leis, fluxos do ano).
  - **Repartir no mesmo dia também não dá.** Em todo par de chamadores do mesmo dia, um escreve o
    que a medida lê: no dia 6, `ai_alliance` escreve tratados e economia, e `ai_denounce` lê os
    dois; no dia 3, `ai_budget` escreve a economia, e o `shadow` lê. Eles caem em ondas
    diferentes do agendador.
  - **Ficou a medida mais barata, com o mesmo resultado (#606):**
    - as perguntas de cada par (causas e acordos por tag, suspeita, reivindicação, guerra,
      vizinhança, terra perdida) viram tabelas por índice montadas uma vez, com o mesmo sim/não;
    - os povos por comunidade de cada região são lidos uma vez para a cultura principal e para as
      minorias;
    - os componentes pulam a planta que não queima combustível nem faz aço em casa.
  - **Depois:** pares 22,6 → 3,3 s, países 6,7 → 1,4 s, componentes 8,5 → 3,9 s. A medida inteira
    vai de 55,0 para ~26 s em 101 anos (soma dos trechos). Hash igual no padrão, no cheio 65 e no
    cheio + I1, em 10 e 101 anos, com 1 e 4 threads. O `%U` de 101 anos com 2 threads foi de 459,6
    para 393,5 s, numa passada de cada com a carga abaixo de 4.
  - **O que sobra:** o `Lands::of`, com 11,7 e 15,2 s em duas passadas de 101 anos com 2
    threads: 2,2 % do `%U` (528,6 e 673,9 s). Fica, além disso, a montagem das tabelas (5,7 s).
    Trocar os mapas do `Lands::of` por tabelas por cultura e por estado (mesmo hash) só tirou ~20 %
    dele, para 9,5 e 12,1 s, ou ~0,4 % do `%U`. Não entrou: a regra é otimizar acima de 2 %, e
    aqui fica no limiar. O ramo local `perf/lands-of-unused` guarda a tentativa.

### Rodada de 2026-12-05: `economy-week` fora do comércio por par

Foi feito o perfil por sistema do cheio + I1 com H2 a H8 ligadas (mais `historical_pressure`). As
condições foram:
- main `cae6cabd`, com o #606;
- 101 anos, 2 threads;
- valor de cada sistema: mínimo de 3 passadas.

| sistema | compute |
|---|---|
| `economy-week` | 100,9 s |
| `demography` | 11,3 s |
| `shadow-ai` | 8,9 s |
| `ai_crisis` | 7,7 s |

Duas coisas ficaram fora do escopo da rodada: o comércio por par (`trade_by_pair` e `swap`, #603)
e a `relations::measure`. Fora deles, o amostrador pôs o `settle_region` em ~16 % das amostras
ocupadas e o `plan_pop` em ~11 %.

Em todos os PRs abaixo, a hash ficou igual com 1 e 4 threads nos 30 anos. As hashes de referência
foram estas:

| perfil | hash |
|---|---|
| padrão, 30 anos | `6218b3d9` |
| cheio 65, 30 anos | `b4c8073a` |
| cheio + I1, 30 anos | `90e6382b` |
| cheio + I1 com `historical_pressure`, 101 anos | `f20b748e` |

| PR | mudança | CPU 101 anos, 2 threads (mínimo de 3) | sistema |
|---|---|---|---|
| #615 | `apportion`: quociente e resto em 64 bits; `select_nth_unstable` no lugar da ordenação inteira | 402,0 → 394,1 s (−2,0 %) | `demography` 11,0 → 9,8 s |
| #619 | `plan_pop` divide por constante; insumo que não desvanece pula a participação; o consumo faz uma soma só; o acerto usa as escalas das plantas que os pedidos já calcularam | 402,7 → 384,2 s (−4,6 %) | `economy-week` 97,7 → 90,8 s |
| #621 | as misturas de necessidade ficam numa lista só por estado; o plano do pop fica na pilha (~55 alocações a menos por estado e semana) | 380,7 → 377,5 s (−0,8 %) | `economy-week` 92,3 → 90,9 s |

O alvo `settle_region`/`plan_pop` ficou encerrado no #621.

**O que sobra muda a hash.** No perfil do #619, as linhas quentes são multiplicações de `Fixed`, e
todas já passam pelo caminho rápido de 64 bits:
- no plano do pop, quantidade × parte e unidades × bem (`week.rs`, laço de `need_cost`);
- no acerto, pedido × preço × compra por pedido de pop.

Cortar mais exige juntar produtos, por exemplo `q × (preço × compra)` no lugar de
`(q × preço) × compra`, ou mudar a ordem das somas. Os dois mudam o arredondamento e, com ele, a
hash. Fica como candidato para quando a calibração aceitar troca de hash.

**Rodada encerrada (2026-12-05).** `demography` (2,6 % do total, sem o `apportion`) e `shadow-ai`
(2,3 %) ficaram sem PR: o corte possível em cada um não chega à regra de 2 % por corte. O que
resta é `trade_by_pair`/`swap` no comércio por par e `plan_pop`/`settle_region`, este último
trocando a hash (acima).

### Rodada de 2026-12-22: o rd1 para a calibração

CPU de usuário + sistema, os dois lados sempre ao mesmo tempo, hash igual nos dois perfis.

| Mudança | rd1 | padrão |
|---|---|---|
| jemalloc por `LD_PRELOAD` no `run-long.sh` (#638), 5 anos, 2 threads | −8 % | não medido |
| `need_mix` uma vez por mercado e `region_orders` com menos alocação (#640), 5 anos, 1 thread | −3,5 % e −3,8 % | −5,2 % e −3,4 % |
| rd1 sem a `shadow_ai`, 10 anos, 2 threads, uma passada | −3,8 % | não se aplica |

A `shadow_ai` só anota o que a IA faria, e nada na rodada lê o registro. Sem ela o rd1 dá a mesma
hash em 10 (`8b65f2f4`) e em 101 anos (`cb5444ad`).

Medidos e fechados sem PR:
- **mimalloc no código:** no bench, −4,2 % no rd1 e −0,7 % no padrão (10 anos, 2 threads). No
  cliente (thread da simulação com as leituras de tela, velocidade 5, 5 anos, três passadas) não
  ajuda: 21,4 s contra 21,9 s com ele no padrão, 24,4 s contra 25,0 s no rd1.
- **`swap` com a oferta do bem em coluna e a parte da preferência lida da lista esparsa:** 0 % (rd1
  32,6 contra 32,5 s; padrão 24,9 contra 25,1 s; 5 anos, quatro passadas). Confirma a medida de
  2026-11-30: o custo é a conta por par, não a memória.

Não feitos, por estimativa (conta sobre o perfil dos últimos anos do rd1, não medida):
- **`relations::measure`** (5,1 % com a `shadow_ai`): cada chamador roda num dia diferente do mês,
  com outro mundo, e por isso não dá para guardar o resultado entre eles. Enxugar por dentro
  renderia menos de 2 %.
- **`settle_region`, muda a hash:** o gasto de cada pop faz `quantidade × preço × parte comprada`,
  com um arredondamento por produto (3,7 % da CPU). Com `preço × parte comprada` calculado uma vez
  por bem e estado, renderia perto de 1 %.

### Hashes de referência desde a DV1 (#582, 2026-12-04)

A DV1 (#582) dá à dívida privada de 1925 um valor de desenho por renda, e ela vem com
`private_debt`. Isso muda o caminho dos dois perfis cheios. As tabelas abaixo do #567 valem só
até o main antes dela. Medidas no main `f33e92af` (#590), 2 threads, com `BF_DATA_ROOT` numa cópia
de `data/` e `assets/` daquele commit:

| perfil | 10 anos | 60 anos | 101 anos |
|---|---|---|---|
| padrão | `71d55cda` | — | `facbc89b` |
| cheio, 65 chaves | `46532c70` | `79f78daa` | `67cf528b` |
| cheio + I1, 66 chaves | `9331e6ef` | — | `4479e4e7` |

A padrão não mudou. Todas as rodadas conferem o determinismo com outro número de threads e a
recarga. As chaves que entraram depois do #567 (I2, NLD1 a NLD4, `seed_state_split`,
`banking_law`, H2 e H3) estão desligadas e não entram nos perfis.

### Custo da H5 e da H6 (2026-12-05)

Mesmo método: cheio + I1 com a H2 a H4 ligadas (`casus_belli`, `history_entries`,
`history_pressure`), 101 anos, 2 threads, CPU de usuário, 3 passadas intercaladas e Nice 19. O
bench é do main `1769ef8e`. Cada linha dá o mínimo das passadas com carga abaixo de 12; na
prática, a terceira passada, com carga abaixo de 2.

| regra | chave | CPU (s) | contra a base | hash 101 anos | sistemas que mudam (101 anos) |
|---|---|---|---|---|---|
| base | — | 418,6 | — | `89c31073` | — |
| H5 | `history_war_push` | 418,2 | −0,1 % | `89c31073` | nenhum |
| H6 | `history_agendas` | 421,6 | +0,7 % | `e556e447` | `ai_crisis` 11 912 → 12 120 ms (+1,7 %), `ai_join_war` 297 → 361 ms (+22 %), `ai_alliance` +2,5 % |
| H5 + H6 | as duas | 420,4 | +0,4 % | `e556e447` | como a H6 |

- **As duas primeiras passadas saíram lentas** (base de 459 a 635 s), com o empacotamento, uma
  rodada de guerra e outra de comércio ao lado. A terceira, com a máquina vazia, bate com a base
  de 2026-12-04 (416 a 419 s).
- **A H5 não custa nada medível hoje.** O dado não tem marco de guerra, então `war_push` volta
  vazio, e a hash fica igual à da base.
- **A H6 muda a hash**, então parte da diferença vem de outra partida, não da conta da agenda.
  O `ai_join_war` sobe 64 ms em 101 anos (0,05 ms por mês), acima dos 2 % do sistema. Pela
  minha conta, quase tudo é trajetória, e isto é inferência, não medida: as oito agendas só
  leem leis e uma fração de importação, sem o desemprego por país, e a H5 + H6 dá 354 ms com a
  mesma hash da H6. O total fica dentro dos 5 % da simulação, então só registro. Se a fila de
  otimização chegar ao `ai_join_war`, um perfil com e sem a chave na mesma partida separa as
  duas partes.

### Custo das regras da fase 7 já no main (H2 a H4, 2026-12-05)

Mesmo método da seção abaixo: cheio + I1, 101 anos, 2 threads, CPU de usuário, 3 passadas
intercaladas, unidade com Nice 19. O bench é do main `38c18585`, e cada linha dá o mínimo das
passadas.

| regra | chaves | CPU (s) | hash 101 anos | sistema próprio (101 anos) |
|---|---|---|---|---|
| base | — | 466,8 (416,4 na rodada de 2026-12-04) | `4479e4e7` | — |
| H2 | `history_entries` | 431,4 | `46caa3b9` | 92 ms (0,08 ms por mês) |
| H3 | `history_entries`, `history_pressure` | 420,5 | `57b1c6ed` | 85 + 96 ms (0,08 ms por mês) |
| H4 | `casus_belli` | 421,0 | `78e73eb8` | 1 242 ms (1,0 ms por mês) |

- **A base desta rodada saiu lenta nas três passadas** (467 a 541 s, com a carga abaixo de 3,3).
  O `economy-week` gastou de 113 a 147 s, contra 102 a 111 s nas outras linhas. Uma rodada de
  guerra rodava ao lado. A referência boa é a base de 2026-12-04, com a mesma hash. Contra ela,
  a H3 e a H4 ficam a até 1,1 %. A H2 deu 431,4 s aqui, mas 416,5 s na rodada de 2026-12-04, a
  0,0 % da base de então: a diferença é ruído.
- **Nenhuma passa do orçamento.** As três são sistemas novos e mensais, dentro dos 8 ms por
  execução e dos 5 % da simulação: o `casus_belli`, o maior, gasta 1,2 s de 187 s. Os sistemas
  que elas leem (`ai_crisis` e `politics`) não sobem.

### Custo das regras de 2026-12-04

Medidas com o perfil cheio + I1 de 101 anos e 2 threads. O tempo é a CPU de usuário
(`/usr/bin/time %U`), com 3 passadas intercaladas numa unidade com Nice 19. Vale o mínimo das
passadas com carga abaixo de 12. O tempo de parede da mesma rodada variou de 188 a 333 s e não
serve para isso.

| regra | chave | CPU (s) | contra a base | sistema que muda |
|---|---|---|---|---|
| base `b95018bf` | — | 416,9 | — | — |
| I2 | `self_rule_by_bond` | 418,8 | +0,5 % | `independence`: 356 → 396 ms (+11 %) |
| NLD2 | `secession_trade` | 416,4 | −0,1 % | `economy-week` +0,1 % |
| NLD3 | `secession_debt` | 416,0 | −0,2 % | — |
| semente do Estado | `seed_state_split` | 419,4 | +0,6 % | `economy-week` +0,2 % |
| C3a | `banking_law` | 415,2 | −0,4 % | `confidence`: 531 → 857 ms (+61 %) |
| DV1 (contra `92a41749`) | `private_debt` | 414,1 sem ela | +0,7 % | `confidence` +0,3 % |
| base `f33e92af` | — | 416,4 | — | — |
| H2 | `history_entries` | 416,5 | 0,0 % | sistema novo: 84 ms em 101 anos (0,07 ms por mês) |
| NLD1 | `split_nontradeables` | 419,7 | +0,8 % | `economy-week` +0,5 % |

Nenhuma passa de 5 % da simulação. Duas passam do teto de 2 % do sistema que alteram:

- **`banking_law`.** O `insures` montava todo mês, para cada país, o vetor inteiro de efeitos
  declarados só para ler `deposit_insurance`. A correção, com a mesma hash, lê só aquele efeito
  (`Politics::declared_one`).
- **I2.** O sistema diário sai na primeira linha, e o acréscimo vem da passada anual: +0,4 ms
  por ano, contra um orçamento de 100 ms. Com a hash diferente, parte disso é o caminho
  diferente da partida, não custo da regra (estimativa, não medida). Fica registrado.

Uma regra que muda a hash muda a partida inteira. Por isso a comparação do total mistura o custo
da regra com o caminho diferente. Olhe também o tempo do sistema que a regra toca, na tabela por
sistema do bench.

### Hashes de referência desde o #567 (2026-12-04)

O #567 mudou o caminho do perfil cheio: a tendência do lucro na confiança começa no primeiro mês
com lucro. As hashes do cheio das tabelas abaixo valem só até o main antes dele. Medidas no main
`b182d2c7` (#574, depois do #567), 2 threads, com `BF_DATA_ROOT` numa cópia de `data/` e `assets/`
daquele commit:

| perfil | 10 anos | 60 anos | 101 anos |
|---|---|---|---|
| padrão | `71d55cda` | — | `facbc89b` |
| cheio, 65 chaves | `ce9e2330` | `35a2fcf0` | `5440dcc9` |
| cheio + I1, 66 chaves | `a3af7b1b` | — | `25a1bb00` |

A padrão não mudou. Todas as rodadas conferem o determinismo com outro número de threads e a
recarga.

O bench lê `data/` da worktree quando roda, não quando compila. Trocar de branch durante uma
rodada longa quebra a rodada: o `data/rules.ron` novo traz chaves que o binário não conhece. Para
medir enquanto se trabalha em outro branch, copie `data/` e `assets/` do commit medido
(`git archive <commit> data assets`, mais os arquivos gerados de `assets/map/`) e aponte
`BF_DATA_ROOT` para a cópia.

### Perfil cheio com C1, C2 e C3 (2026-12-04)

Desde o main `d238a6d5` (#534, #536 e #541), o perfil cheio tem **65 chaves**: as 63 acima mais
`private_debt` e `confidence`. Use as 65 nas próximas medidas. Hashes de referência:

| perfil | 10 anos | 60 anos | 101 anos |
|---|---|---|---|
| padrão | `71d55cda` | — | `facbc89b` |
| cheio, 63 chaves | `6907186f` | `11e20efb` | `ce4035a7` |
| cheio, 65 chaves | `966f9ea3` | `a53ba31b` | `b69a83dc` |

O hash é o mesmo com 1, 4 e 12 threads, e a recarga confere.

O custo das duas chaves fica dentro do ruído:
- No par de 60 anos com 2 threads (3 rodadas intercaladas numa unidade, carga de 1,3 a 2,1), a
  mediana é 178,4 s com 63 chaves e 177,6 s com 65.
- Em 101 anos (uma rodada de cada), a simulação vai de 141,9 para 148,2 s.
- `confidence` é mensal e custa 0,43 ms por execução, bem dentro do orçamento de 8 ms.
- O `economy-week` vai de 15,4 para 16,0 ms por semana (+3,8 %, uma rodada só, sem par). Essa
  diferença não aparece no par de 60 anos.
- O custo por década fica em 13 a 15 s de parede, sem tendência.

### Perfil cheio + I1 (2026-12-04)

O **perfil cheio + I1** usa as 65 chaves do perfil cheio mais `self_rule_literacy` (#553). Com
ela a onda da independência volta: 83 países novos, e o jogo passa de 93 a 166 mercados no fim do
século. Use este perfil para medir o que cresce com o número de países.

Hashes de referência:

| perfil | 10 anos | 101 anos |
|---|---|---|
| padrão | `71d55cda` | `facbc89b` |
| cheio, 65 chaves | `966f9ea3` | `b69a83dc` |
| cheio + I1, 66 chaves | `38c25be1` | `4489d9b7` |

O hash é o mesmo com 1, 4 e 12 threads, e a recarga confere.

No perfil de 101 anos com 1 thread (main `36a9893b`), o custo estava assim:
- a troca de variedades do comércio por par (`swap`) dava 14,6 % das amostras;
- `relations::measure` com `Relations::pair`, perto de 7 %;
- `by_community`, 3,8 %;
- a busca da diáspora na migração, 2 %.

| PR | mudança | CPU (cheio + I1, 101 anos, 2 threads, par de 3 rodadas) |
|---|---|---|
| #556 | a troca de variedades reserva a lista de valores de uma vez | 454,7 → 447,1 s (−1,7 %) |
| #557 | `Relations::pair` por índice denso `a × n + b`, não por busca binária | 453,3 → 438,5 s (−3,3 %) |
| #558 | `by_community` soma por lista ordenada, não por `BTreeMap` | 453,3 → 442,9 s (−2,3 %) |
| #560 | as chegadas da migração acham a diáspora por índice, não por varredura | 420,9 → 415,1 s (−1,4 %) |

Com os quatro, a simulação de 101 anos com 2 threads foi de 207,5 para 187,1 s, cerca de −10 %
(conta: as rodadas 2 do par do #556 e do par do #560).

| sistema | antes | depois |
|---|---|---|
| `economy-week` | 21,6 ms por semana | 21,0 ms por semana |
| `shadow-ai` | 16,7 ms por mês | 11,1 ms por mês |
| `ai_crisis` | 12,5 ms por mês | 10,8 ms por mês |
| `demography` | 15,1 ms por mês | 12,0 ms por mês |

O custo por década, em segundos de parede, sobe de 11–12 s em 1935 para 23–24 s depois de
2005. Ele cresce com o número de mercados, não com o tempo de jogo.

Lições:
- **O que é n² em países dobra o custo com a independência.** De 93 para 166 mercados, os
  sistemas de IA quase dobraram (1,8 a 2,2×) e o semanal subiu 1,4×. Sistema novo que percorra
  pares de países precisa caber no orçamento com 166 países, não com 93.
- **Busca por par em laço de pares vira índice.** Uma busca binária ou um `find` por pergunta,
  dentro de um laço que pergunta por todos os pares, custa mais que montar uma vez um índice
  denso `a × n + b`. Confira o achado pela chave e mantenha a busca como volta.
- **Mapa pequeno montado por região é caro.** Um `BTreeMap` por chamada, para somar meia dúzia
  de comunidades, aloca a cada nó. Uma lista ordenada uma vez dá as mesmas somas.
- **O semanal continua o piso.** O `economy-week` é 60 % da simulação neste perfil, e a troca de
  variedades é O(bens × compradores × vendedores). Cortá-la é trabalho de desenho (só os pares que
  comerciam de fato, ou uma cadência mais lenta para a preferência), não de otimização com o
  mesmo hash.

## Orçamento de CPU por sistema novo

- **Sistema novo:** até **5 % da simulação** (cerca de 10 s em 101 anos).
- **Mudança dentro de um sistema que já existe:** até **2 % do custo daquele sistema**.
- Acima disso, o PR traz a justificativa e o ganho que compensa, ou a regra entra desligada.
- **Como provar o 2 %.** Com ruído de ±7 % uma medida só não prova nada.
  - Use **5 pares** intercalados no mesmo slot (`main`, branch, `main`, branch…), 10 anos em 1
    thread, e compare as **medianas**.
  - O par vale se a carga ficar abaixo de 12.
  - Para regra desligada, prefira a **prova estrutural**: o sistema sai na primeira linha, antes
    de tocar em estado ou alocar, e o hash é igual ao da `main`. Isso vale mais que uma medida.
- **Regra desligada custa zero.** A chave em `game::Switches` (ou `rules.*`) vem desligada por
  padrão. Desligada, a regra não aloca estado, não pré-calcula nada e o sistema sai na primeira
  linha. A CPU com a regra desligada fica a até 2 % da `main`.

Em média por execução, medido em 1 thread:

| cadência | execuções em 101 anos | orçamento por execução |
|---|---|---|
| diária | 36 890 | 0,25 ms |
| semanal | 5 270 | 2 ms |
| mensal | 1 212 | 8 ms |
| anual | 101 | 100 ms |

Exemplo do livro de rodadas: com o capital ligado (#117), `economy-investment` vai de 14 para
43 s em 101 anos, 23 ms por execução mensal contra o orçamento de 8 ms. A causa são 220 mil pares
fundo × lugar avaliados por mês, quando a conta do lugar não depende do fundo.

Código novo dentro de `economy-week` (comércio, capital, guerra) entra no orçamento do semanal:
diga no PR quanto o `economy-week` subiu, em 10 anos e nos últimos anos do século.

## O que evitar

1. **Cadência mais rápida que o dado.** Tabela que só muda por mês, por ano ou quando um evento
   acontece (preferência de comércio, tratados vigentes, relações, participação estrangeira por
   região) não se recalcula toda semana ou todo dia. Guarde a tabela derivada e refaça quando o
   dado de origem mudar. Sistema diário que só age em certas datas devolve na primeira linha.
2. **Alocação em laço quente.** Nada de `Vec`, `String`, `format!`, `collect` ou mapa novo por
   pop, por planta, por bem ou por par de países em sistema diário ou semanal. Use um buffer por
   estado ou por mercado, um array fixo (`[Fixed; P]`) ou uma matriz plana `n × m` alocada uma vez
   por execução e reaproveitada entre bens.
3. **`clone` de estrutura grande que quase não muda.** O `compute` lê o mundo por referência e
   as `Changes` levam o que muda.
   - Copiar um `Market` inteiro para mudar três campos é desperdício.
   - Quando o sistema reescreve todo campo da estrutura toda semana (o `country_week` da guerra
     com o `CountryWar`), devolvê-la nova é o certo: a cópia é o próprio resultado.
   - Separe as partes que não mudam (catálogo, tabelas, nomes) e passe-as por referência ou por
     índice; elas não entram na cópia.
4. **Mapa onde vetor serve.** Id denso (país, mercado, estado, bem, profissão) indexa `Vec` ou
   matriz plana. `BTreeMap` só para chave esparsa; `HashMap` não entra no estado (a ordem de
   iteração muda o resultado).
5. **Busca linear e chave por nome no tick.** `iter().position(|c| c.tag == ...)`, `find` por
   chave, `== "military"`, `law("...")`: o índice se resolve na carga (regra do `CLAUDE.md`).
   Uma busca dentro de laço por planta ou por país vira O(n²).
6. **Pares O(n²) por semana.** 83 países dão 6 889 pares; 870 estados, 757 mil. Par país × país
   por semana só com trabalho trivial por par, e o que depende só de um lado sai do laço interno.
   - Guarde só os pares acima do piso, numa lista esparsa ordenada por id.
   - Não expanda a esparsa em matriz densa toda semana. O `dense()` do #113 fazia isso; uma tabela
     de preferência que muda por mês se refaz no mês.
   - Medida do comércio por par (#113 ligado, 2026-11-18): o custo não estava nos pares que
     comerciam, e sim nas varreduras da matriz inteira. Por bem e por semana, eram montar e
     normalizar a matriz vendedor × comprador (uma divisão por célula) e, em cada passada, zerar,
     somar por linha, somar por coluna e acumular, umas 12 varreduras de ~300 mil células. Zerar
     metade das preferências não baixou o tempo. O que baixa é varrer menos: acumular as somas no
     mesmo laço que escreve, não zerar o que não se usou e não somar coluna de matriz por linha. A
     divisão de 128 bits e os pesos zero não eram o custo. Meça com relógio por trecho antes de
     otimizar: com a máquina carregada, o amostrador de pilha pega poucas amostras.
   - Os bens do comércio por par já fecham em paralelo desde o #231. A rodada de 2026-12-05 tirou
     de série o que sobrava em volta deles: o equilíbrio e o passo mensais das preferências
     (`trade::equilibrium` e `trade::step`, um comprador ou uma linha por tarefa, juntados na
     ordem), a tabela densa da semana (`dense_flat`, uma linha por tarefa) e a junção dos bens. Na
     junção, a tarifa de cada fluxo passa para a tarefa do bem, e cada thread soma um bloco de bens
     numa tabela de pares própria; as tabelas se somam par a par. São somas de inteiros longe dos
     limites, então a ordem não muda o total: hash igual com 1, 2 e 4 threads.
   - Ordenar os fluxos de cada bem por par, para achar a linha de cada vendedor por bisseção,
     custou mais do que ganhou (o trecho paralelo subiu de 4,3 para 6,4 s em 10 anos, 1 thread).
     Somar em tabelas por bloco não ordena nada.
   - Medido (cheio + I1, 10 anos, relógio por trecho, uma passada cada): com 4 threads, o comércio
     por par vai de 2 288 para 1 707 ms: preferências 528 → 198 ms, tabela densa 85 → 71, junção
     288 → 140. A passada de 2 threads pegou a máquina carregada e não vale. Tempo de
     parede da simulação, mediana de 5 passadas intercaladas com a carga abaixo de 4:
     1 thread 16,8 → 16,7 s, 2 threads 11,4 → 10,9 s, 4 threads 8,9 → 9,0 s (mínimos 16,6 → 16,5,
     11,1 → 10,8 e 8,8 → 8,6). O ganho fica no ruído: o serial em volta dos bens era ~0,9 s de 10 s
     de simulação (medido), e o relógio por trecho tira ~0,6 s dele com 4 threads. Nada mais de
     grande fica em série no comércio por par; o que pesa é o próprio fechamento de cada bem.
7. **Lista que só cresce percorrida no tick.** Histórico, coorte por ano de construção, fila nunca
   podada: o custo por ano não pode crescer com o tempo de jogo. Funda, pode ou indexe.
   - Vale também para o que o jogador faz crescer, como a fila de encomendas e os pedidos: ponha
     um teto ou pode.
   - Fundir coortes ou podar uma lista quase sempre muda o hash (a regra 9 vale). Então entra
     atrás de regra desligada, como toda mudança de resultado, e se julga pelos agregados.
   - Também vale para listas de tratados lidas dentro do laço de pares de países: o #535 tirou
     56 % da CPU do perfil cheio só montando o conjunto antes do laço.
   - Exemplo medido: plantas que perderam todos os níveis ficavam na lista do estado e eram
     custeadas toda semana, 11 % das plantas a partir de 2000. Pular as somas de zero, sem tirar a
     planta da lista, não mudou o hash e tirou 18 % da CPU de 101 anos (#155).
8. **Trabalho pesado no `apply`.** O `apply` é serial e a conta vai no `compute`, que é paralelo
   por estado. Exemplo: um `apply` semanal que soma num vetor de mercados × mercados (o
   `trade.add` do #113) é O(n²) serial toda semana. Prefira somar por mercado no `compute` e
   aplicar a linha pronta.
9. **Ordem de soma.** Reduções em ordem de id, sem `rayon::reduce`. Trocar a ordem de uma soma ou
   o ponto de arredondamento de um produto de `Fixed` muda o hash: é mudança de comportamento, não
   otimização.
10. **Estado global ou atômico dentro de `par_iter`.** Contador estático, `AtomicU64` ou
    `Mutex` tocado por tarefa paralela tem contenção entre núcleos e é compartilhado entre
    simulações do mesmo processo. Devolva o número na saída da tarefa e some em ordem.
11. **Tabela plana grande lida fora de ordem no laço quente.** Uma matriz de fundo × lugar ou de
    mercado × mercado varrida por coluna dentro do laço por linha erra o cache a cada leitura;
    no investimento do capital (#117) isso deu cerca de 10 % das amostras do mensal. Percorra na
    ordem da memória, ou transponha uma vez por execução.

## Regra que muda o hash

Regra nova que muda o resultado de todos entra **desligada**, num campo de `rules.*` (ou do
catálogo) com o valor que deixa o hash da `main` igual. Ligar é um PR separado, com o teste de
100 anos contra a `main`. Assim o PR do código prova que não mexeu no resto, e o PR que liga mede
só o efeito da regra.

## Como medir

- **Custo do sistema, não da trajetória.** Ligar uma regra muda o mundo: com o capital ligado o
  século termina com 1,4× os níveis de planta, e o semanal fica mais caro só por isso. Comparar a
  rodada ligada com a desligada mistura as duas coisas. Para isolar o custo do código:
  - compare no mesmo mundo: 10 anos a partir de 1925, quando as duas trajetórias ainda quase não
    se separaram, e olhe a tabela por sistema (`BF_SYSTEMS=1`), não só o total;
  - dentro do sistema, use o amostrador (`sample.sh` e `profile.py`) e some a parte das funções
    do próprio sistema;
  - a medida que vale é o relógio no trecho. Num binário temporário (numa worktree descartável,
    nunca no ramo), some `Instant::elapsed` em volta da chamada do sistema num `AtomicU64` e
    imprima no fim. Rode três medidas por forma, alternando as formas, 10 anos com 1 thread pelo
    slot. A parte do sistema é o tempo do trecho sobre o `%U` da mesma rodada. Com a máquina
    carregada, o amostrador pega poucas amostras (35 em 2 anos no #203). A diferença de `%U`
    entre ligado e desligado mistura o código com a trajetória: no comércio por par, o trecho dava
    9 % da simulação e o `%U` dava ora +8 %, ora +13 %, conforme a carga;
  - o resto da diferença em 101 anos é o mundo maior. Ele entra no julgamento dos agregados, não
    no orçamento do código.
- **Carga à parte.** O `%U` do `/usr/bin/time` inclui a carga dos dados (`GameData::load`). O
  que não é simulação sai de `%U − 1,5 × simulação impressa`; uma conta pesada na carga aparece
  ali, em toda rodada e em todo jogo aberto. Conta de carga de regra desligada é preguiçosa: no #113, `Geography::build` calculava as
  distâncias em toda carga, mesmo com o comércio desligado.
- **CPU, não parede.** A máquina é dividida com outras sessões e a carga passa de 15:
  `BF_SYSTEMS=1 /usr/bin/time -f '%U s' target/release/bf-bench --game --years 2 --threads 1`.
  Compare com um binário da `main` compilado por você, os dois em seguida, e repita (3 a 5 vezes,
  use a mediana).
  - O ruído chega a ±7 % com a máquina cheia, e passa disso com os três slots ocupados.
  - Rode as duas medidas no mesmo slot, uma depois da outra (`bf-bench-slot sh -c 'A; B'`).
  - **`user` de momentos diferentes não se compara.** Duas rodadas de 101 anos do mesmo binário
    deram 1 785 s e 1 080 s, com carga de 75 na mais lenta. Só vale o par no mesmo slot, um
    binário depois do outro.
  - **1 thread ou 2.** O orçamento por sistema é a média por execução em 1 thread. A rodada de 10
    anos em 1 thread mede o começo do século, e o fim custa cerca de 1,45× o começo por ano. Para
    o fim do século, compare a parte de cada sistema (custo do sistema sobre a simulação) na
    rodada de 101 anos em 2 threads contra a base guardada com as mesmas threads. A parte não
    depende do número de threads do jeito que o tempo depende.
  - Descarte o par se a carga de 1 min (`/proc/loadavg`) passar de **12** em qualquer das duas:
    acima disso há mais threads prontas que núcleos lógicos.
- **Por sistema:** a tabela que o `bf-bench` imprime e grava no JSON;
  `python3 tools/bench/compare.py base.json novo.json` compara duas rodadas. `BF_VERBOSE=1`
  imprime o tempo de cada ano.
- **Dentro de um sistema:** `perf` não roda nesta máquina. Use o amostrador de pilha:

  ```
  SKIP=6 GAP=0.05 tools/bench/sample.sh target/prof target/release/bf-bench --game --years 2 --threads 1
  python3 tools/bench/profile.py target/prof target/release/bf-bench
  ```

  A saída dá o custo próprio por função e por linha e, mais útil, a linha do jogo mais interna de
  cada amostra. O terceiro argumento filtra (`week::`, `demography`).
- **Rodada longa** (mais de 10 anos) vai por `bf-bench-slot` (atende por ordem de chegada) e
  numa unidade `systemd-run --user`, com arquivo de status no fim. Use
  `tools/bench/run-long.sh OUTDIR BIN [argumentos]`. Ele grava `game.json`, `history.json`,
  `cpu.txt` e `status`, e acrescenta uma linha ao livro de rodadas.
- **Alocador:** o `run-long.sh` carrega o jemalloc do sistema (`LD_PRELOAD`) quando ele existe, e a
  primeira linha do `run.txt` e o livro dizem qual rodou. A hash é a mesma. No rd1, dois pares ao
  mesmo tempo, CPU de usuário mais sistema: −10 % em 4 anos com 1 thread (30,3 → 27,0 s) e −8 % em
  5 anos com 2 threads (38,0 → 35,0 s). Não compare a CPU de rodadas com
  alocadores diferentes; `BF_JEMALLOC=0` volta ao da glibc.
- **A base da `main` não se roda de novo.** `tools/bench/baseline.sh [commit]` devolve
  `~/Projects/between-frontiers/target/baseline/<sha>/`, com `bf-bench`, `game.json`,
  `history.json`, `hash.txt`, `cpu.txt` e `systems.txt`. Só roda se ainda não existe, com
  `flock` por sha: dois threads que pedem o mesmo commit esperam um pelo outro.
- **Saída cedo:** a cada década a rodada confere que o mundo tem gente e produto; com
  `BF_BAND=<base>/game.json[:PCT]` confere também a população e o PIB mundiais contra a base, a
  ±PCT % (padrão 50), e sai com código 3 na primeira década fora. A faixa larga pega mundo
  quebrado (uma regra que zera o PIB em 1935), não o efeito de uma regra; para isso, a seção de
  agregados abaixo.
- **Livro de rodadas:** `~/Projects/between-frontiers/target/runs/ledger.jsonl`, uma linha por
  rodada longa. Tem commit, ramo, hash, threads, CPU, CPU por sistema, PIB e população por década
  e a carga da máquina. `python3 tools/bench/ledger.py show [--branch B]` mostra a tendência de
  CPU por commit e a dispersão dos agregados por década.

## Julgar agregados em 101 anos

Uma mudança de regra muda o mundo. A pergunta é se a mudança sai da faixa que um empurrão
mínimo já produz. Essa faixa cresce muito ao longo do século: o 2σ do PIB da Itália é de 0,3
ponto em 1935 e de 33 pontos em 2024.

- **Três amostras não decidem.** Com 3 rodadas, o desvio-padrão estimado erra por até ±50 %; com
  8, por cerca de ±25 %. Use **pelo menos oito amostras** (`BF_PERTURB_PERMILLE` = ±1, ±2, ±3,
  ±4) sobre a `main` atual, e não sobre a `main` de quando a branch nasceu.
- **A faixa sai da base guardada, não de cada thread.** Ela é feita uma vez por commit da `main`
  que muda a simulação, guardada ao lado da base (`target/baseline/<sha>/`) e registrada no livro
  de rodadas. Cada PR roda só a própria rodada e compara país a país, por década, com a faixa.
  Oito rodadas de 101 anos ocupam um slot por cerca de 3 h, uma vez por commit, em vez de 3 h por
  thread.
- **Como:** `tools/bench/band.sh [commit]` faz as oito amostras ao lado da base (em
  `target/baseline/<sha>/band/p±N/`), uma vez por sha. `tools/bench/band.py <base> <nova>/history.json`
  compara território a território, por década, com a média ± 2σ da base e das amostras, e
  resume quantos ficam fora por série. Por acaso, cerca de 5 % ficam fora a 2σ.
- **As amostras variam o tipo de empurrão** (desde `8eb5b08`): quatro no investimento de todos
  (`BF_PERTURB_PERMILLE` ±2, ±4), duas no investimento com o sinal sorteado por país
  (`BF_PERTURB_SIGNED`), quatro no custo de toda tecnologia (`BF_PERTURB_RESEARCH` ±20, ±50 por
  mil) e quatro nas datas históricas de cada tecnologia, um ano antes ou depois por sorteio
  (`BF_PERTURB_TECH`): catorze, cerca de 2 h de slot. Só investimento dava faixa estreita para
  mudança de meio de século (três mudanças diferentes moveram 1965 em cerca de 3σ cada).
- **Fora da faixa não é erro:** é efeito da regra, e o PR diz qual e por quê.
- **A faixa não amostra a perturbação pequena e local.** O `BF_PERTURB_PERMILLE` empurra o fundo
  de todos os mercados na mesma direção. Uma mudança que mexe num par só (a união de San Marino
  com a Itália, #222) separa países longe muito além da faixa: a Turquia a 4,4× em 2025, com o
  PIB mundial na faixa. É a instabilidade de trajetória, o primeiro item da fila de equilíbrio
  (docs/economy.pt-BR.md). Território longe fora da faixa, sem o agregado sair, é esse caso.

### Casos × repetições: `tools/bench/cases.py`

Uma rodada por caso não separa o efeito da regra do ruído. O `cases.py` lê um arquivo de casos
(base, chaves ligadas, anos, repetições), roda só o que ainda não está guardado e compara cada caso
com a base. O começo do script traz o formato do arquivo.

- **Triagem com 60 anos × 4 repetições; confirmação com 101 × 8.** Com 4 contra 4, o teste
  (Mann-Whitney exato, dos dois lados) só marca uma diferença quando as quatro rodadas de um lado
  ficam todas acima das quatro do outro (p = 0,029). Com 3 contra 3 nada pode ser marcado.
- **Os números que decidem são escritos antes**, em `numbers`. O resto do placar aparece como pista,
  com a conta de quantos passariam do ruído sem efeito nenhum.
- **`acts_from` é o ano em que a regra começa a agir.** Se ela age depois do fim da rodada, ou nos
  seus últimos dez anos, o relatório avisa que a triagem não serve para reprovar.
- **Cada par aparece**, além da mediana. O relatório diz também quanto parear pelo mesmo empurrão
  reduz a variância; o teste não usa os pares.
- **Onde fica:** `~/Projects/bf-study-data/runs/<chave>` (`BF_RUNS` muda). A chave é o hash do
  binário, o hash dos dados que o bf-bench imprime, o perfil, as chaves, os anos e o empurrão. Uma
  rodada usada dez vezes é refeita, e o hash final tem de bater.
- **De que commit é:** o `meta.json` guarda o commit do checkout onde o binário está. Se o binário é uma
  cópia fora de um checkout, escreva `commit` no arquivo de casos.
- **O `run.txt` fica comprimido** (`run.txt.zst`) depois que a rodada fecha. `tools/bench/runtxt.py
  CAMINHO/run.txt` lê os dois formatos.
- **Não mexa no `data/` da raiz com a leva rodando.** Se a worktree vai mudar, aponte `root` para uma
  cópia de `data/` e `assets/`.
- **Um thread por processo.** Seis rodadas de 10 anos do rd1 com três processos ao mesmo tempo, em
  2026-12-22, na ordem 2, 1, 1, 2 threads:

  | threads | parede das 6 rodadas | rodadas por hora | CPU de usuário |
  |---:|---:|---:|---:|
  | 1 | 146 s | 148 | 203 s |
  | 2 | 167 s | 129 | 238 s |

  A máquina estava cheia (carga 12 a 27: duas compilações e o trem de merge), e as parcelas de cada
  forma variaram de 68 a 78 s e de 75 a 92 s. Não medi com a máquina
  vazia.
- A conferência do save é feita no último mês (`--save-at`), e não na metade da rodada, onde ela
  repetiria metade da simulação.

## Compilar

- `~/.local/bin/bf-cargo` é o `cargo` com `sccache` (`~/.cache/sccache-bf`). Reaproveita as
  dependências de terceiros entre worktrees, mas não os crates do workspace: o `sccache` põe no
  hash as variáveis `CARGO_*`, e `CARGO_MANIFEST_DIR` muda de worktree para worktree.
  - **Não force o reaproveitamento.** `bf-bench`, `bf-client` e `bf-mapgen` gravam no binário o
    caminho dos dados (`env!("CARGO_MANIFEST_DIR")`), e um acerto de cache vindo de outra
    worktree leria os dados dela.
- `bf-build-governor` segura em 4 os `rustc` simultâneos do projeto; os excedentes ficam parados.
  Compile com `-j 2`. Com 8 compilações ao mesmo tempo a máquina fica sem memória.
- **Teste e clippy em release:** `cargo test --release -j 2` e
  `cargo clippy --release -j 2 ...`. Os `target/debug` das worktrees chegaram a 20 GB; o build de
  release já existe para o bench e é reaproveitado.
  - **Mas o CI testa em debug**, com checagem de estouro. Um teste de propriedade que estoura
    `i64` passa em release e cai no CI (o #447). Nesses testes use `checked_*`/`saturating_*`,
    reduza a varredura em debug com `cfg!(debug_assertions)` e rode a crate uma vez sem
    `--release` antes do push; depois apague o `target/debug`.

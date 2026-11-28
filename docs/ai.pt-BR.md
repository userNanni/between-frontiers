# IA estratégica (fase 6): desenho

Desenho, sem código; a fatia 1 (as medidas) está autorizada, as outras esperam o dono. Este documento
junta o que a fase 6 precisa: o que a IA lê, o que decide e com que frequência, o que já existe e
ela só precisa chamar, a ordem das fatias e as decisões que são do dono.

A base é a seção "IA estratégica: países que interpretam o papel" de
`docs/history-rails.pt-BR.md` (interesse medido, papel, agenda histórica; nenhuma estratégia
sorteada), com o que as fases 4 e 5 construíram desde então.

## Princípio

**A IA reage ao que mede, não a um roteiro.** Calibração sem forçar a história: nenhuma ação
acontece porque aconteceu em 1935. A Alemanha reintroduz a conscrição se a ameaça medida e os
grupos no poder pedirem, não porque o placar espera 1935.

As agendas históricas de `history-rails.pt-BR.md` continuam como foram decididas: somam ao valor das
ações que servem a meta, só enquanto as condições medidas da agenda valem, e nunca escolhem a ação.

**A IA usa os comandos do jogador** (`GameCommand`), com as mesmas restrições e os mesmos limites.
O enum já diz "What players (and later the AI) can do" (`game.rs`). Uma ação que o jogador não pode
tomar a IA também não toma.

## Hoje: o que um país sem jogador já decide

Tudo por regra fixa, sem olhar adiante.

| Onde | O que decide | Quando | Código |
|---|---|---|---|
| Crise | o alvo cede ou recusa pela razão de forças contra a parte pedida; nunca cede metade do país | na primeira semana | `war::crisis::crisis_week`, `weigh_crisis` |
| Crise | quem exigiu sempre recua depois da recusa; nunca declara | na recusa | `crisis.rs` (o recuo) |
| Chamada à guerra | sempre honra e entra mobilizado | na declaração | `war::third` (o comentário diz "its choice comes with the strategic AI") |
| Apoio à guerra | pede paz abaixo de 300; cai o governo abaixo de 100, depois de 6 semanas | semanal | `war::support::support_week` (a única proposta de tratado que a IA faz) |
| Frente | ataca o segmento onde tem 1,5 vez o fogo (G5) | semanal | `fight.rs`, `AI_ATTACK_RATIO` |
| Encomendas | navios e aviões com a sobra do teto | anual | `war::ai_orders` (`share` 0: desligado) |
| Guarnição | encomenda formações de guarnição depois de 4 semanas de falta | semanal | `occupation::garrison_order` |
| Expedição colonial | desembarca até cobrir 20 por mil (O3) | semanal | `war::colonial::week` |
| Independência | recusa, governo próprio, domínio ou independência pela conta | anual | `borders::independence::answer` |
| Arma nuclear | retalia no mesmo degrau (N5); primeiro uso quando ocupado além do limiar (N7) | semanal | `nuclear_use::answer`, `first_uses` |
| Mesa de tratados | aceita se a conta fecha, contrapropõe, recusa | semanal | `treaty_table::respond` |
| Leis | cede ao empurrão do movimento mais forte, ou os grupos mudam a lei | anual | `polity::system::year` |
| Orçamento, impostos, banco central, pesquisa | regra histórica (`None` nas alavancas), regra de Taylor, "a mais barata aberta" | — | `econ::levers`, `money.rs`, `research_system.rs` |
| Padrão-ouro | sai abaixo do piso, volta quando calmo | semanal | `econ::gold::step` |
| Prazo de serviço | fixo no de 1925 | — | `war::reserve` |
| Mobilização | só quando a guerra abre ou quando entra numa | na guerra | `open_war`, `third::join` |

**O que nenhum país sem jogador faz:** exigir, declarar, embargar, começar ou mudar programa
nuclear, testar a arma, mobilizar numa crise, mudar o prazo de serviço ou a lei de conscrição, mexer
no orçamento militar, propor tratado (fora o pedido de paz), quebrar ou denunciar acordo, escolher
defender ou desvalorizar no ouro. Por isso, na rodada de 101 anos com a guerra ligada, nenhuma
guerra começa.

## O que ela lê

**Já medido:**
- **Influência** (`influence.rs`, mensal): `interest` (dependência, boa vontade, afinidade,
  influência; a struct já diz "what the AI of phase 6 takes"), `dependence`, `trade_dependence`,
  `investment_dependence`, `affinity`, `worth` por tema, `goodwill`, blocos (`blocs_on`,
  `bloc_views`, `alliance_label`).
- **Reputação** (`treaty.rs`): geral e de segurança, com o decaimento e o corte na troca de regime;
  a mancha do uso nuclear.
- **Quebras e causas** (`TreatyState::breaches`, `causes`, `cause(holder, against)`): o casus belli
  que a exigência já lê.
- **Avaliação de proposta** (`treaty::evaluate`, `treaty_table::account`), termo a termo
  (dinheiro, comércio, território, segurança, soberania, política, confiança).
- **Balanço nuclear** (`war::balance::balance`): dissuasão (segura, mútua, incentivo ao primeiro
  golpe, segundo golpe) e os tetos da escada (`EscalationLimits`, `Rung`: tensão, rivalidade,
  corrida armamentista, crise, guerra, coerção nuclear, uso nuclear).
- **Forças e crise:** `crisis::land_men`, `weigh_crisis`, `states_asked`, `money_asked`,
  `third::who_would_join`, `forces_cost_year`.
- **Guerra em curso:** apoio por grupo, queda, contagem, controle, ocupação, perdas, o movimento
  contra a guerra (rascunho #362).
- **Política:** legitimidade, movimentos, o revisionismo.

**A medir (não existe no código):**
- **Hostilidade por par** (`history-rails.pt-BR.md`, "Hostilidade"): a escada tensão → guerra por
  par de países, que sobe com causas, disputa de território, interesses opostos e corrida, e desce
  com comércio, acordos e tempo.
- **Ameaça:** o poder militar dos vizinhos hostis (terra por fronteira, mar por zona, ar, arma
  nuclear) contra o próprio, e a tendência.
- **Território perdido:** o indicador `lost_territory` está declarado sem função que o calcule;
  o `revisionism` não cresce por isso.
- **Papel:** a posição no sistema (ranking e tendência), como `history-rails.pt-BR.md` descreve.

## O que decide, e com que frequência

Cada decisão pontua as ações candidatas pela soma dos interesses ponderados pelos grupos no poder,
mais a agenda se as condições dela valem, menos o custo medido (o mesmo `evaluate` dos tratados
onde couber). Toma a ação se o valor passa do custo; senão, não faz nada.

| Decisão | Frequência | Lê | Chama |
|---|---|---|---|
| Medir hostilidade, ameaça e papel | mensal | influência, causas, forças, balanço | — (estado novo, só leitura) |
| Orçamento militar pela ameaça | anual | ameaça, apoio dos grupos, caixa | `SetStatePurchases` (parcela militar) |
| Lei de conscrição e prazo de serviço | anual | ameaça, grupos (os militares e os camponeses), legitimidade | `SetLaw`, `SetServiceMonths` |
| Encomendas de navios e aviões | anual | ameaça no mar e no ar, tetos dos tratados | `ai_orders` com `share` pela ameaça |
| Programa nuclear e teste | anual | balanço nuclear do rival, ameaça, custo | `NuclearProgramme`, `NuclearTest` |
| Exigir (abrir a crise) | mensal | hostilidade, interesse no que pede, causa, força prevista (`weigh_crisis` com uma crise hipotética), quem entraria (`who_would_join`), teto nuclear | `Demand` |
| Escalar ou recuar na crise | semanal, dentro do prazo | força, aliados, apoio previsto | `Mobilize`, `Declare` (ou o recuo) |
| Ceder ou recusar (alvo) | na crise | o que já existe (W3), mais aliados e ameaça | `AnswerCrisis` |
| Honrar a chamada | na chamada | preço de trair (reputação), força relativa, prontidão, interesse no aliado | `AnswerCall` |
| Frentes | semanal, em guerra | ameaça por frente, objetivo pelo interesse | `SetFrontShare`, `SetFrontObjective`, `SetReserve` (rascunho #371) |
| Pedir ou aceitar a paz | semanal, em guerra | o que já existe (apoio), mais a guerra que vai mal | `ProposeTreaty`, `AnswerProposal` |
| Expedição colonial | mensal | custo, apoio, cobertura | `SetExpedition` |
| Propor acordo (aliança, garantia, comércio) | mensal | ameaça comum, interesse, reputação do outro | `ProposeTreaty` |
| Quebrar ou denunciar acordo | mensal | quebrar vale mais que o custo (`treaties.pt-BR.md`) | `Denounce` |
| Embargo | mensal | hostilidade, dependência do alvo, custo próprio | `Embargo` |
| Ouro: defender ou desvalorizar | semanal, abaixo do piso | reservas, desemprego, grupos | `SetGoldPosture` |

## O que já existe e ela só precisa chamar

- A avaliação de proposta e a resposta provável (`treaty_table::respond`, `account`), com o
  bloqueio de 6 meses depois de recusa igual e os limites de cláusula.
- A previsão de quem cede numa crise (`weigh_crisis`; precisa de uma crise hipotética).
- A escada de crise inteira: exigência, prazo, resposta, declaração (`crisis_decide`), terceiros
  pelos acordos (`third::who_would_join`, `join`, `betray`), o teto nuclear (`nuclear.blocked`).
- A mobilização (`Mobilize`), as encomendas (`OrderForces`, `ai_orders`), a postura (`SetPosture`),
  a expedição (`SetExpedition`), o programa, o teste e o uso nuclear, o prazo de serviço, as leis,
  o embargo, a tarifa por parceiro, o ouro e o controle de capital.

## Ordem das fatias

Cada fatia atrás da sua chave, desligada, com a série de 101 anos contra a faixa.

1. **Medidas, só leitura:** hostilidade por par, ameaça, papel, o `lost_territory`. Uma tela que
   mostra cada par e por quê. Não muda a simulação.
2. **Armar-se pela ameaça, sem guerra:** orçamento militar, conscrição e prazo, encomendas. Resolve
   as dependências da fase 5 que não pedem guerra (abaixo).
3. **Alianças:** honrar a chamada pela conta, propor aliança e garantia contra a ameaça comum,
   quebrar e denunciar pela conta.
4. **Crise e guerra:** exigir, escalar, declarar. É a fatia em que alguma guerra começa.
5. **Guerra conduzida:** frentes pela ameaça, mobilização na crise, expedição dosada, paz pedida
   antes do colapso.
6. **Arma nuclear:** programa e teste pela ameaça, a escada nuclear com o risco semanal.
7. **Economia de poder:** embargo, tarifa por parceiro como arma, ouro.

## Decisões

**Já decididas pelo dono** (`history-rails.pt-BR.md`):
- **IA2, sem sorte:** pontuação determinística, empate pelo índice do país; nenhuma estratégia
  sorteada.
- **IA3, a agenda histórica:** soma ao valor das ações que servem a meta, só enquanto as condições
  medidas dela valem; nunca escolhe a ação.

**Decididas pelo orquestrador (2026-11-24),** por serem engenharia ou regra do dono já existente:
- **IA1, frequência:** medidas mensais; exigir e propor, mensal; o que está em curso (crise e
  guerra), semanal; orçamento e leis, anual.
- **IA6, comandos:** a IA usa só os comandos do jogador, com as mesmas restrições.
- **IA7, chaves:** uma por fatia, desligadas, ligadas uma a uma depois da faixa.

**Abertas, com o dono:**

| # | Pergunta | Recomendado | Alternativa |
|---|---|---|---|
| IA4 | Honrar a chamada: conta ou taxa? | a conta (preço de trair contra o custo de entrar); a taxa de cerca de 75 % de alianças honradas (Leeds, Long e Mitchell) mede, não fixa | uma probabilidade fixa de 75 % |
| IA5 | Orçamento militar pela ameaça: como? | uma parcela do PIB que segue a razão entre o poder dos vizinhos hostis e o próprio, com teto e devagar (anos), e que cai na paz | a corrida simétrica de Richardson (cada um responde ao gasto do outro) |

**Fatia 1 autorizada** (o orquestrador, 2026-11-24), depois do helicóptero: as medidas, só leitura,
atrás de chave desligada. O desenho, as fórmulas e a conferência estão em `relations.pt-BR.md`. As fatias 2 em diante esperam o dono.

## Honrar a chamada pela conta (IA4, atrás de `ai_honour`, desligada)

O dono decidiu a IA4 na recomendada (2026-11-28): a conta, e não uma taxa fixa. A taxa histórica
de cerca de 75 % de alianças honradas (Leeds, Long e Mitchell, 2000) confere a regra, não a fixa.
Código em `war::third::honour_account`; dado em `data/military/crisis.ron`, `ai_honour`.

- **A conta:** a IA honra quando o preço de trair cobre o custo de entrar.
  - O preço de trair é o valor da cláusula que ela quebraria (as suas forças por um ano,
    `forces_cost_year`, o mesmo valor que a quebra grava), vezes `trust`.
  - O custo de entrar é uma guerra de `war_years` dessas forças, pela razão entre o poder de
    combate do lado inimigo e o do próprio lado, dividida pela prontidão do país (o poder que ele
    tem sobre o que teria com o equipamento e o treino cheios: a Itália de 1939).
  - Como os dois lados usam o mesmo valor, a conta lê: honra se o poder inimigo sobre o do próprio
    lado, vezes `war_years`, é no máximo `trust` vezes a prontidão. `trust` e `war_years` são
    **valores de desenho** (1).
- **O caminho:**
  - Com a chave ligada, a declaração deixa a IA chamada como chamada pendente.
  - O passo semanal da crise decide pela conta. Honrar entra na guerra, como antes. Não honrar é
    a quebra da cláusula (`third::betray`: causa, reputação de segurança, boa vontade).
  - Desligada, a IA entra na hora, como antes.
- **Medido** (`tests/war_ai_honour.rs`):
  - contra uma Hungria fraca, os aliados da Tchecoslováquia honram;
  - quando a URSS ataca a Polônia, cada chamada da IA ou entra na guerra ou grava a quebra;
  - **taxa:** em todo ataque de 1925 que chama um aliado, 1.443 de 1.539 chamadas honradas
    (**94 %**), com a prontidão cheia de hoje. Trai quem enfrenta um inimigo mais forte que o
    próprio lado: os EUA pelo Panamá contra o Reino Unido; a Romênia e a Iugoslávia pela
    Tchecoslováquia contra a França; os bálticos um pelo outro contra qualquer grande potência.
  - Com a qualidade de 1925 (`forces_1925_quality`, #399), a prontidão cai abaixo de 1 e a taxa
    deve descer. A medida com as duas chaves vem quando o #399 entrar.

## Orçamento militar pela ameaça (IA5, atrás de `ai_budget`, desligada)

O dono decidiu a IA5 na recomendada (2026-11-28): uma parcela do PIB que segue a ameaça, com teto,
devagar, e que cai na paz. Código em `war::budget`; dado em `data/military/peace.ron`, `ai_budget`.
A chave carrega as medidas de relações que lê (não precisa ligar `relations`).

- **A meta**, em bens militares sobre o PIB, de cada país sem jogador:
  - **piso:** o que as suas forças consomem e o que repõe o equipamento (`needs_of`), aos preços
    da semana. Vem das forças de 1925 (`forces.ron`, os homens em serviço do COW) e da manutenção
    do catálogo;
  - **na paz:** o piso mais `peace_cap` (10 % do PIB) vezes a ameaça (`relations::measure`, o poder
    hostil que o alcança sobre o próprio), inteira em `threat_full` (4.000 ‰, quatro vezes o
    próprio poder). Sobe no máximo `peace_step` (0,5 ponto) por ano e cai `cut_share` (um décimo)
    da diferença por mês: rearmar leva anos, desmobilizar, meses;
  - **na guerra:** `war_cap` (50 % do PIB) vezes o apoio à guerra sobre `support_full` (600), no
    mínimo o piso; sobe no máximo `war_step` (2 pontos) por mês. A ameaça deixa de contar.
  - Todos são **valores de desenho**. As páginas da economia de guerra (Harrison, 1998) não
    puderam ser lidas aqui; os tetos são ordens de grandeza, não números citados.
- **As alavancas são as do jogador:** a meta vira a parcela militar do orçamento de bens (D3);
  passando de 80 %, as compras sobre a regra (até o dobro); e, na guerra, o teto de déficit (D5)
  sobe a 10 % do PIB. O dinheiro sai de onde sairia o do jogador: a regra do orçamento, a da
  dívida, o banco central. O crédito freia pelas regras que já existem: os freios de dívida e de
  juros do `deficit_room`, a austeridade com o caixa no vermelho, os tetos das alavancas. A
  memória são as próprias alavancas: nada novo no save. No primeiro mês a IA vai direto à meta,
  porque o teto da regra não é um orçamento que alguém escolheu.
- **Ritmo de leitura:** a ameaça é lida uma vez por trimestre (as medidas de relações são quase
  todo o custo, cerca de 12 ms); quem está em guerra replaneja todo mês.
- **Painel do país**, em "Poder e relações": a meta, o gasto de agora e o piso; o que a segura
  (a ameaça, o teto de paz, o apoio, o teto de guerra); e se ela sobe aos poucos ou se o crédito
  a segura. No país do jogador, a meta que a IA fixaria no lugar dele.
- **Medido** (`tests/war_ai_budget.rs`):
  - **Fevereiro de 1925:** bens militares do mundo sobre o PIB caem de 3,0 % (a regra da cesta) para
    2,1 %; nenhuma meta passa do piso mais o teto de paz.
  - **O piso de 1925 contra o COW** (`the_floor_of_1925_against_the_cow`). O piso das dez maiores
    economias, só bens, fica entre 0,1 % (EUA, Alemanha) e 0,6 % (China); o soldo, que está na
    folha, soma de 0,2 % a 0,9 %. Sem a parte da ameaça, o jogo fica abaixo do `milex` de 1925: os
    EUA reais gastavam cerca de 0,6 % (o PIB nominal de 1925 é número lembrado, não lido aqui).
    Com a ameaça, as metas ficam entre 0,3 % (EUA) e 2,9 % (Japão). A ordem entre os países, com os
    EUA como 1, sai assim:

    | | Reino Unido | França | Japão | Itália | Alemanha | Holanda | China | URSS |
    |---|---|---|---|---|---|---|---|---|
    | COW, sobre o PIB do jogo | 2,9 | 2,1 | 1,7 | 1,9 | 0,9 | 0,6 | 0,8 | 12,9 |
    | meta e soldo do jogo | 4,6 | 6,1 | 6,2 | 5,4 | 1,9 | 5,1 | 4,2 | 6,4 |

    A ordem do topo bate (Reino Unido, França, Japão e Itália acima da Alemanha), mas o jogo
    exagera os pequenos ameaçados (Holanda) e a China, cujo exército de 1925 é enorme. O número
    soviético do COW é conhecido por ser alto pela taxa de câmbio. O PIB do jogo é por poder de
    compra, e o `milex` é nominal; por isso a comparação é de ordem, não de nível.
  - **Um ano da URSS contra a Polônia**, as duas da IA, com a guerra em terra:
    - URSS: o orçamento militar sobe de 3,9 % para 22,1 % do PIB, 2 pontos por mês, e o teto de
      déficit vai a 10 %. Mas as forças compram só de 0,8 % para 4,0 %: o mercado faz poucos bens
      militares (a razão de compra fica em 18 %), e o que não se compra fica no caixa (de 3,4 % para
      5,7 % do PIB). A receita sobe de 13,4 % para 15,7 %. A dívida não sobe (30,3 % → 27,6 %) e a
      inflação vai de 0,5 % a 1,7 %.
    - Polônia: compra de 1,0 % para 5,8 %. Paga em dívida (30,4 % → 35,1 % do PIB), parte com o
      banco central (5,2 % → 7,9 %), com emissão além da regra de 0,4 ponto e inflação de 0,9 %
      a 2,6 %.
    - Com `--features saturation-count`, nenhuma conta satura no ano de guerra.
  - **O que isso mostra:** o dinheiro da guerra fecha pelas regras de dívida e de banco central.
    O que segura a economia de guerra é a produção de bens militares, não o crédito. Converter a
    indústria é outra regra (anotada abaixo).

## Dependências da fase 6 anotadas nas fases anteriores

- **O gasto militar não cai na paz:** com a guerra ligada, sem nenhuma guerra, o gasto militar
  sobe a 8 a 13 % do PIB em 2000, pelo teto do orçamento (`war.pt-BR.md`, roteiro de calibração).
  O orçamento pela ameaça (IA5, `ai_budget`) o baixa; a medida de 101 anos está na seção da IA5.
- **A economia de guerra esbarra na produção:** com o orçamento de guerra da IA5, a URSS compra
  menos de um quinto do que encomenda, porque o mercado faz poucos bens militares. Falta uma regra
  que converta a indústria civil (os anos de 1940 a 1942).
- **A conscrição alemã de 1935:** a Alemanha fica com 95 mil homens em 1939, porque a lei e o prazo
  não mudam sem jogador (reserva por coorte, #356).
- **Rearmamento:** a encomenda da IA (`ai_orders`) está em `share` 0 até o orçamento militar ser
  recalibrado; a fatia 2 a liga pela ameaça.
- **Orçamento militar pela ameaça:** citado nas forças em paz e na encomenda.
- **A legitimidade é anual:** o movimento contra a guerra pesa pouco numa guerra curta (#362).
- **O ocupante constrói só o que decidir:** construir em terra ocupada é decisão futura do jogador
  e da IA (obras em terra ocupada, #367).
- **A Europa como refém, a razão de forças no teatro (variante b da N10), terceiros na guerra
  colonial, o risco semanal de escalada, o custo de reputação do teste nuclear** (`war.pt-BR.md`,
  "Dependências de outros donos").
- **A IA recusa a própria vitória** (defeito aberto em `treaties.pt-BR.md`): a fatia 5 o corrige,
  com a correção já proposta lá.
- **`lost_territory` sem medida:** o revisionismo não cresce pela terra perdida; a fatia 1 o mede.
- **A pesquisa militar não responde à ameaça** (`war.pt-BR.md`): entra na fatia 2.
- **Neutros prejudicados pelo bloqueio como casus belli** (os EUA de 1917): entra na fatia 4.

## Custo de CPU

Minha conta, sem medida: 83 países dão 3.403 pares. Medir a hostilidade de cada par uma vez por
mês, com leituras que já existem, é da ordem das medidas de influência, que já rodam mensais. As
decisões de exigir e propor olham poucos pares por país (os vizinhos e os hostis). A fatia 1 mede o
custo antes de qualquer decisão entrar.

## Fatia 4 em sombra (rascunho; chave `shadow_ai`, desligada)

Autorizada pelo orquestrador (2026-11-24) enquanto IA4 e IA5 esperam o dono: a lógica de crise e
guerra roda todo mês e **só anota** o que a IA faria; nenhum comando sai, e o mundo fica idêntico
(mesmo hash e mesma série de 101 anos com a chave ligada). Código em `crates/bf-sim/src/shadow.rs`;
limiares em `data/diplomacy/shadow.ron`, todos **valores de desenho**; o registro vai para
`target/shadow.csv`, fora do repositório.

**A regra.** Cada país sem jogador, uma exigência por mês no máximo, contra o par em que o valor do
que pede mais passa do custo esperado, se:
- há o que pedir: uma reivindicação aberta (`claims.ron`), ou a sua gente na metrópole do outro, ou a
  sua terra de 1925 com o outro, acima de `stake_min` (20 por mil da própria população);
- a hostilidade do par passa de `hostility_min` (400);
- o poder militar alcançável passa de `power_ratio` (1,5) vezes o do lado do alvo, somados os que
  entrariam por ele (`who_would_join`): o poder de combate de cada um (o mesmo do W3, como a frente
  lê), o de quem exige pelo alcance da ameaça (inteiro com vizinho ou entre duas potências,
  `reach_far` nos outros);
- a ameaça de terceiros fica abaixo de `threat_max`;
- o valor (a parte da gente em jogo × `value_weight`) cobre o custo (o custo das forças por ano sobre
  o PIB, vezes os anos esperados de guerra pela razão de poder).

O alvo responde pela regra W3 (`crisis::weigh`), com o poder de combate do #390 (antes, os homens
de terra); recusada, a IA declararia com a razão de poder em `war_ratio` (2,0) e sem o teto nuclear.
Um par só abre outra crise depois de `cooldown_months` (60).

**O que a sombra não cobre, por desenho:**
- exigência que não é de território: esfera de influência, regime, colônia, pagamento;
- a cadeia em que uma guerra muda as seguintes: nenhuma guerra acontece;
- **depois de 1939**: a lista de reivindicações cobre 1925–1939 (as abertas depois só pelo que
  continuava aberto), e o motivo de terra perdida nasce só de terra perdida no jogo, que na sombra
  nunca acontece. **Os números de 1950 em diante dizem pouco.**

**Medido** (101 anos, a regra do dado; a história, as guerras entre Estados que começaram em cada
década pela lista do Correlates of War v4.0, lida na hora e fora do repositório, até 2007):

| Década | Exigências | Cedidas | Guerras declaradas | Guerras na história |
|---|---|---|---|---|
| 1920 | 1 | 1 | 0 | 1 |
| 1930 | 9 | 9 | 0 | 8 |
| 1940 | 6 | 6 | 0 | 4 |
| 1950 | 6 | 6 | 0 | 6 |
| 1960 | 6 | 6 | 0 | 5 |
| 1970 | 6 | 6 | 0 | 8 |
| 1980 | 6 | 6 | 0 | 5 |
| 1990 | 6 | 6 | 0 | 7 |
| 2000 | 6 | 6 | 0 | 2 |

- **A IA seria pacífica demais: nenhuma guerra em 101 anos.** Todas as 61 exigências foram cedidas,
  então a escalada nunca chega à declaração.
- **Quem exige:** quase só a China, contra o Japão (a Manchúria), a Mongólia e o Tibete, de cinco
  em cinco anos pelo intervalo entre crises; a Alemanha, o Sarre três vezes e Memel uma. Todas por
  reivindicação; nenhuma por minoria nem por terra perdida.
- **A semelhança dos números por década com a história é coincidência:** seis por década são as três
  reivindicações chinesas a cada cinco anos.
- **Por que cedem:** a regra W3 pesa a força contra a parte pedida. Com os homens (a primeira
  medida) e depois com o poder de combate do #390, o resultado é o mesmo: as forças de 1925 entram
  todas plenamente equipadas e treinadas, na mesma geração, e o poder de combate sai igual aos
  homens. A China, com o maior exército do mundo, faz o Japão ceder a Manchúria (os dois têm
  fronteira terrestre pela Coreia e por Kwantung, então o mar não entra).
- **Por que só a China:** pelo mesmo motivo, o poder alcançável da China passa o dos vizinhos; e a
  hostilidade mínima de 400 deixa de fora pares como Alemanha e Polônia (253 em 1925, com Locarno e
  o comércio pesando para baixo), o que é calibração, anotada e não mexida.
- **Sensibilidade:** com a hostilidade mínima e a razão de poder 20 % acima ou abaixo, as contagens
  não mudam. Os dois limiares não são o que segura a IA: o que segura são as forças de 1925 iguais
  em equipamento e treino.

**O que isso diz ao dono, antes de ligar qualquer coisa:**
- a regra de quem cede e a exigência já usam o poder de combate (#390 e esta fatia); o que falta
  é o dado: o equipamento e o treino de cada exército em 1925, com fonte, para a China dos senhores
  da guerra não valer o mesmo por homem que o Japão;
- sem exigências que não são de território (esfera, regime, colônia) e sem a cadeia de guerras, a
  sombra não reproduz os anos 1930 nem a Guerra Fria; essas entram com as fatias seguintes.
- **Custo:** a rodada de 101 anos com a sombra levou 541 s de CPU contra 548 s da base: dentro
  do ruído.

**Qual filtro barra cada par (2026-11-28; `Step::Barred*`, só a variante do dado).** De 64 pares
com motivo, em 101 anos (pares-mês por década; a tabela inteira na saída de `a_century_in_shadow`):

| Década | Hostilidade < 400 | Poder < 1,5× | Ameaça de terceiros | Valor < custo | Exigências |
|---|---|---|---|---|---|
| 1920 | 2.197 | 610 | 24 | 0 | 1 |
| 1930 | 4.093 | 1.486 | 0 | 0 | 9 |
| 1940 | 4.174 | 959 | 0 | 0 | 6 |
| 1950 a 2010 | 3.290 a 4.074 | 960 a 1.270 | 0 | 0 | 6 por década |
| 2020 | 2.016 | 792 | 0 | 0 | 3 |

- **Hostilidade, 46 pares,** quase todos por minoria. A Alemanha tem hostilidade 0 com a
  Tchecoslováquia e com a Polônia (minoria). O termo de minoria existe: os alemães dos Sudetos
  são cerca de 50 ‰ do povo alemão, o termo fica perto de 250 (inteiro em `people_full` = 200 ‰,
  vezes o quanto a Alemanha fala por eles) e, com peso 300, dá uns 75 pontos. O comércio e o
  acordo (as arbitragens de Locarno de 1925) descontam até 400. Fica para a **fila de equilíbrio**
  (o peso da minoria contra os alívios, com o termo de regime), decisão do orquestrador de
  2026-11-28; não é regra nova nem pergunta ao dono. Um 1925 calmo é plausível, e a crise dos anos
  1930 depende do regime e da terra perdida, que a história não forçada pode não dar.
- **Poder, 25 pares:** as reivindicações dos fracos (URSS → Romênia 0,78× com a aliança
  romeno-polonesa; Lituânia → Polônia; Hungria → Tchecoslováquia). Bolívia, Peru, Colômbia e Etiópia
  aparecem com poder 0 porque não têm exército no `forces.ron` (a chave `forces_1925_minor`).
- **Ameaça de terceiros:** 1 par (Turquia → Iraque). **Valor menor que o custo:** nenhum.

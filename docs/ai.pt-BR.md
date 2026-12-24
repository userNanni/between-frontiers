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
- **Território perdido:** com a chave `lost_territory` (FN18, desligada) o indicador do
  revisionismo é a medida da fatia 1 (`relations.pt-BR.md`, "Território perdido"); desligada, fica
  sem medida e o `revisionism` não cresce por isso.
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
  - **Com a qualidade de 1925** (`forces_1925_quality`, com o dado do *Armaments Year-Book*,
    #443; `BF_HONOUR_QUALITY=1` no mesmo teste): **1.409 de 1.539 (92 %)**. A prontidão cai abaixo
    de 1 onde o orçamento por homem é baixo, e quem trai mais são a Iugoslávia, a Romênia e os
    bálticos. A taxa continua acima dos ~75 % do registro: a conta só compara poderes e prontidão,
    e a prontidão de 1925 se refaz em poucos anos, porque as forças compram o equipamento que
    falta com o orçamento (ver a sombra, abaixo).

## Orçamento militar pela ameaça (IA5, atrás de `ai_budget`, desligada)

O dono decidiu a IA5 na recomendada (2026-11-28): uma parcela do PIB que segue a ameaça, com teto,
devagar, e que cai na paz. Código em `war::budget`; dado em `data/military/peace.ron`, `ai_budget`.
A chave carrega as medidas de relações que lê (não precisa ligar `relations`).

- **A meta**, em bens militares sobre o PIB, de cada país sem jogador:
  - **piso:** o que as suas forças consomem e o que repõe o equipamento (`needs_of`), aos preços
    da semana. Vem das forças de 1925 (`forces.ron`, os homens em serviço do *Armaments Year-Book* da Liga e
    de outras fontes com página) e da manutenção
    do catálogo;
  - **na paz:** o piso mais `peace_cap` (10 % do PIB) vezes a ameaça (`relations::measure`, o poder
    hostil que o alcança sobre o próprio), inteira em `threat_full` (4.000 ‰, quatro vezes o
    próprio poder). Sobe no máximo `peace_step` (0,5 ponto) por ano e cai `cut_share` (um décimo)
    da diferença por mês: rearmar leva anos, desmobilizar, meses;
  - **na guerra:** `war_cap` (50 % do PIB) vezes o apoio à guerra sobre `support_full` (600), no
    mínimo o piso; sobe no máximo `war_step` (2 pontos) por mês. A ameaça deixa de contar.
  - Todos são **valores de desenho**. O teto e o ritmo de guerra foram conferidos nas fontes:
    - **o teto de guerra (50 %) fica abaixo dos picos da guerra total.** Gasto militar sobre a
      renda nacional no pico (Harrison, "The economics of World War II: an overview", 1998,
      tabela 1-8, p. 34):

      | País | Pico | Ano |
      |---|---|---|
      | Reino Unido | 55 % | 1943 |
      | Alemanha | 70 % | 1943 |
      | EUA | 42 % (45 % a preços de 1958) | 1943–44 |
      | URSS | 61 % (custo de fatores de 1937) | 1942–43 |
      | Japão | 76 % | 1944 |
      | Itália | 23 % | 1941 |

      Na Primeira Guerra, o gasto do governo sobre o PIB (Broadberry e Harrison, "The economics
      of World War I: an overview", 2005, tabela 5, p. 27) foi de 63,7 % no Reino Unido (1916),
      59,0 % na Alemanha (1917), 53,5 % na França (1918) e 16,6 % nos EUA (1918). Esses números
      incluem o soldo; o teto do jogo é só de bens militares, e o soldo está na folha. O teto
      de 50 % fica, portanto, como valor de desenho que deixa as potências um pouco abaixo dos
      picos de 1943–44; subi-lo é calibração;
    - **o ritmo de guerra (2 pontos por mês) fica perto do mais rápido registrado:** a URSS
      passou 44 % do PNB do uso civil ao militar em dois anos, 1940–42 (Harrison, 1998, p. 9),
      cerca de 1,8 ponto por mês. Os outros, no melhor biênio: Itália 15, Alemanha 29, Reino
      Unido 38 (1939–41), EUA 31 ou 32 (1941–43) e Japão 43 (1942–44);
    - **o teto e os ritmos de paz** (10 % acima do piso; 0,5 ponto por ano para subir, um décimo
      da diferença por mês para cair) ficam sem página lida. A tabela de Harrison mostra até onde
      foi o preparo antes da guerra: Alemanha 23 % e Japão 22 % em 1939, Reino Unido 15 %.
- **As alavancas são as do jogador:** a meta vira a parcela militar do orçamento de bens (D3);
  passando de 80 %, as compras sobre a regra (até o dobro); e, na guerra, o teto de déficit (D5)
  sobe a 10 % do PIB. O dinheiro sai de onde sairia o do jogador: a regra do orçamento, a da
  dívida, o banco central. O crédito freia pelas regras que já existem: os freios de dívida e de
  juros do `deficit_room`, a austeridade com o caixa no vermelho, os tetos das alavancas. A
  memória são as próprias alavancas: nada novo no save. No primeiro mês a IA vai direto à meta,
  porque o teto da regra não é um orçamento que alguém escolheu.
- **O passo da paz** (chave `peace_budget_pace`, desligada). Sem ela, o código não cumpre os ritmos de
  paz escritos acima, por duas causas:
  - **o arredondamento:** as contas têm três casas, e um doze avos de 0,005 (0,5 ponto por ano) dá zero.
    O mesmo zero é o mínimo da descida, que por isso para antes da meta. No perfil rd1, em 25 anos e
    cinco potências (Japão, China, França, Alemanha e URSS), 115 planos de paz tinham a meta acima do
    gasto, e só 2 subiram;
  - **o calendário:** em paz a IA planeja uma vez por trimestre, mas o passo era o de um mês. Mesmo sem o
    arredondamento, o gasto subiria um terço do que a regra manda. A descida, um décimo da distância
    por mês, também saía três vezes mais lenta.

  Com a chave, o passo da paz é contado em dinheiro da semana e vale os três meses do plano: sobe até um
  quarto de `peace_step`; desce o que três meses de `cut_share` dão, no mínimo o mesmo quarto de ponto, e
  chega à meta. As alavancas vão ao milésimo mais próximo, e não ao de baixo. A guerra não muda, e nada
  novo vai ao save. A medida está em `docs/war.pt-BR.md` ("O passo da paz, medido"). O erro que sobra é o grão da alavanca: até meio milésimo do orçamento de bens por
  plano (0,015 ponto do PIB quando o Estado gasta 30 % do PIB em bens).
- **A distância até a meta** (GV4, chave `peace_budget_gap`, desligada; precisa de `peace_budget_pace`). Meio
  ponto por ano serve a país calmo e não comporta os rearmamentos dos anos 1930 e da Coreia: em um ano, o gasto
  subiu 1,6 a 1,7 ponto no Japão (1932), 2,1 no Reino Unido e 5,7 nos Estados Unidos (1952). Com a chave:
  - **o ritmo:** o orçamento fecha um terço da distância até a meta por ano (`gap_share`, 33 ‰ por mês), no
    mínimo o meio ponto de antes. A ameaça já fixa a meta, então quem está longe dela corre e quem está perto
    anda como hoje. Acima da meta não há distância a fechar: a descida é a do passo da paz;
  - **quem paga** (`war::rearm`): meio ponto por ano sai das outras compras do Estado, como antes. O que passa
    disso é dinheiro novo: imposto primeiro, dívida no que faltar;
  - **o imposto** é revisto em janeiro, junto com as alíquotas do ano, e para no teto da correção fiscal da
    regra (2,2 vezes a alíquota histórica) e nos tetos da lei tributária. O que a lei corta do imposto de renda
    vai para o consumo, como sempre;
  - **a dívida** cobre o ano até o próximo janeiro, e o que o imposto não alcança. O teto de déficit sobe com a
    ameaça, de 5 % do PIB (a regra) até 10 % (o de guerra) com a ameaça cheia, sob os mesmos freios de dívida e
    de juros;
  - **sem margem de imposto nem crédito**, o ritmo volta a meio ponto;
  - **na descida**, o que o gasto cai abate primeiro o que imposto e dívida pagam, e os dois nunca pagam mais
    do que o orçamento militar inteiro. Em guerra a parte paga por
    imposto e dívida fica parada, e vale a regra da guerra.

  O save guarda, por país, a parte do PIB que imposto e dívida pagam e a parte da receita que vem da sobretaxa
  (`GameWorld::rearmament`, versão 93). Um save antigo com a chave ligada começa sem nada disso: o que o país
  já gasta continua saindo das outras compras. O país que o jogador assume perde a sobretaxa no janeiro
  seguinte. **Limite:** com o dividendo da paz (`peace_dividend`) ligado, a queda do gasto baixa o imposto pelas
  duas regras; medir antes de ligar as duas juntas.
  Com `taxes_climb_back` ligada, a receita que essa regra compara com o caixa já inclui a sobretaxa: enquanto
  o país se rearma, o corte de imposto fica mais difícil e a volta às alíquotas históricas, mais fácil.
- **O rival hostil** (GV2, chave `rival_race`, desligada; precisa de `ai_budget` e só aparece com
  `peace_budget_pace`). A ameaça multiplica hostilidade e poder, e por isso uma potência do tamanho do rival quase
  não se arma. Com a chave, a ameaça que o orçamento lê é no mínimo a do maior rival:
  - **a conta** (`relations::CountryMeasures::race`, de 0 a 1): hostilidade sobre 400 (`race_full`), no máximo 1,
    vezes o poder do rival sobre o próprio, no máximo 1, vezes o alcance. Vale 1 com `threat_full`;
  - **o alcance** é inteiro entre vizinhos, entre duas grandes potências e diante de quem tem ogivas; nos outros
    casos, 300 por mil (`reach_far`);
  - **conta só o maior rival**, sem somar: muitos inimigos pequenos já estão na ameaça;
  - o painel do país mostra essa ameaça no orçamento, e a medida de "Poder e relações" continua a somada;
  - os 400 são valor de desenho, o mesmo limiar que marca um país como inimigo (`enemy_from`).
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
    folha, soma de 0,2 % a 0,9 %. Sem a parte da ameaça, o jogo fica abaixo do `milex` de 1925.
    Com a ameaça, as metas ficam entre 0,3 % (EUA) e 2,9 % (Japão). A meta e o soldo do jogo, com
    os EUA como 1:

    | | Reino Unido | França | Japão | Itália | Alemanha | Holanda | China | URSS |
    |---|---|---|---|---|---|---|---|---|
    | meta e soldo do jogo | 4,6 | 6,1 | 6,2 | 5,4 | 1,9 | 5,1 | 4,2 | 6,4 |

    Contra o `milex` do COW (os valores ficam fora do repositório: o teste os lê de `BF_COW_DIR`,
    ver `war.pt-BR.md`, "Dados do Correlates of War"), a ordem do topo bate (Reino Unido, França,
    Japão e Itália acima da Alemanha), mas o jogo exagera os pequenos ameaçados (Holanda) e a
    China, cujo exército de 1925 é enorme. O número soviético do COW é conhecido por ser alto pela
    taxa de câmbio. O PIB do jogo é por poder de compra, e o `milex` é nominal; por isso a
    comparação é de ordem, não de nível.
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

### O que substitui a demanda militar do Estado (o que trava ligar `ai_budget`)

Com a IA5 ligada, a compra militar do mundo cai de cerca de 9 % para cerca de 1 % do PIB, e o PIB
mundial fica 16 % abaixo em 2000. Abaixo, para onde vai o dinheiro, medido nas duas rodadas de
101 anos do #406 (desligada → ligada, % do PIB; "PIB" é a razão ligada/desligada).

| País e ano | PIB | Bens militares | Bens (todos) | Impostos | Gasto | Caixa | Dívida |
|---|---|---|---|---|---|---|---|
| EUA 1955 | 0,87 | 7,5 → 0,4 | 16,3 → 17,1 | 18,2 → 22,2 | 18,9 → 19,8 | 4,4 → 8,9 | 29,7 → 16,9 |
| EUA 1975 | 0,68 | 9,9 → 0,4 | 21,4 → 14,7 | 23,1 → 16,8 | 23,3 → 17,1 | 7,8 → 4,2 | 18,4 → 19,5 |
| EUA 1995 | 0,58 | 8,2 → 0,5 | 17,3 → 14,2 | 19,3 → 16,3 | 19,2 → 16,5 | 4,8 → 7,7 | 9,6 → 9,5 |
| EUA 2015 | 0,72 | 8,1 → 0,4 | 17,4 → 11,7 | 19,0 → 13,5 | 19,2 → 13,4 | 4,8 → 6,9 | 8,9 → 4,1 |
| URSS 1955 | 0,99 | 7,7 → 1,4 | 17,2 → 16,2 | 21,2 → 20,9 | 22,3 → 21,1 | 5,3 → 5,2 | 17,5 → 10,7 |
| URSS 1975 | 1,02 | 10,7 → 1,2 | 25,6 → 21,6 | 28,7 → 23,5 | 29,9 → 25,5 | 6,9 → 5,9 | 29,8 → 23,4 |
| URSS 1995 | 0,98 | 10,4 → 0,9 | 23,1 → 17,4 | 27,1 → 21,0 | 27,2 → 21,3 | 6,9 → 10,4 | 19,1 → 14,4 |
| URSS 2015 | 0,88 | 10,7 → 1,0 | 23,7 → 16,1 | 27,1 → 19,8 | 27,2 → 19,8 | 7,0 → 9,9 | 9,0 → 6,5 |
| Dinamarca 1955 | 1,00 | 7,9 → 0,8 | 17,9 → 13,5 | 19,0 → 15,4 | 20,8 → 16,3 | 4,8 → 3,8 | 26,2 → 19,5 |
| Dinamarca 1995 | 0,95 | 5,7 → 0,7 | 12,6 → 16,0 | 15,4 → 17,9 | 16,1 → 18,5 | 3,8 → 5,1 | 31,6 → 17,4 |
| Dinamarca 2015 | 0,98 | 6,3 → 0,6 | 13,5 → 14,9 | 15,9 → 20,0 | 16,5 → 17,7 | 4,0 → 9,3 | 28,9 → 7,8 |

**O que as séries mostram:**
- **O dinheiro que sai do militar não vira compra civil por inteiro:**
  - primeiro **acumula no caixa** (EUA de 4,4 % para 8,9 % do PIB em 1955; URSS de 6,9 % para
    10,4 % em 1995; Dinamarca de 4,0 % para 9,3 % em 2015);
  - e **paga dívida** (EUA de 29,7 % para 16,9 % em 1955; Dinamarca de 28,9 % para 7,8 % em 2015).
- A cesta civil fica com a parte que era militar (`levers::fixed_basket`). Mesmo assim, o total
  de bens que o Estado compra cai com o tempo (EUA de 21,4 % para 14,7 % em 1975).
- **O Estado tira demanda da economia, e o PIB cai onde essa demanda era grande:** os EUA
  ficam 32 % a 42 % abaixo de 1975 em diante. Com o PIB menor, os impostos e o gasto caem
  junto. A URSS e a Dinamarca, onde o Estado gasta a parte civil, ficam perto do PIB de antes.
- **O mesmo vício aparece com as forças menores (#420):** na Etiópia o soldo sobe a folha em 3
  pontos do PIB e tira da compra de bens (de 11,7 % para 6,5 %), e o PIB por cabeça para de
  crescer. A economia do jogo depende da compra do Estado mais do que deveria; é o que se acerta
  antes de ligar `ai_budget` e `forces_1925_minor`.
- **Por que a cesta civil não gasta o orçamento inteiro** (medido: `tests/war_ai_budget.rs`,
  `where_the_money_goes`; EUA, médias de cinco anos, % do PIB, desligada → ligada):

  | Período | Planejado | Pago | Não gasto | No fim: caixa acima de 2 reservas | Caixa | Dívida |
  |---|---|---|---|---|---|---|
  | 1935–39 | 14,8 → 15,0 | 13,1 → 12,1 | 1,8 → 2,9 | 0 → 0 | 3,7 → 3,5 | 29,0 → 23,6 |
  | 1945–49 | 17,2 → 17,3 | 15,0 → 13,7 | 2,2 → 3,6 | 0 → 0 | 4,1 → 5,3 | 33,2 → 20,2 |
  | 1955–59 | 19,8 → 19,3 | 17,2 → 15,3 | 2,7 → 4,0 | 0 → 0 | 4,8 → 6,7 | 26,5 → 13,4 |
  | 1960–64 | 21,3 → 16,5 | 19,0 → 14,5 | 2,3 → 2,1 | 0 → 0 | 6,1 → 3,8 | 21,6 → 15,4 |
  | 1970–74 | 26,0 → 17,2 | 22,1 → 14,6 | 3,9 → 2,6 | 0 → 0 | 8,7 → 4,3 | 19,7 → 20,5 |

  - **A regra do excedente não morde:** o caixa acima de duas reservas fica em 0 nos dois casos.
  - **O abatimento acima de 60 % não dispara:** a dívida americana fica entre 13 % e 33 %. Ela
    cai porque o que não se gasta não precisa ser tomado emprestado.
  - **O vazamento é a oferta:** de 1935 a 1959, o planejado é o mesmo, mas o não gasto sobe de
    1,8–2,7 para 2,9–4,0 pontos do PIB. A cesta civil que fica com a parte militar pede bens que o
    mercado não entrega na mesma medida, e o dinheiro fica no caixa (de 4,8 % para 6,7 % do PIB
    em 1955–59).
  - **Depois, a volta:** menos compra dá menos PIB, menos receita e um orçamento planejado menor
    (21,3 → 16,5 em 1960; 26,0 → 17,2 em 1970).
  - **Para a opção 1:** como o que trava é a oferta da cesta civil, o dividendo tem de ir ao que
    o país consegue comprar: obras (construção, que a fila de obras absorve), serviços (escola e
    saúde, pagos em salário) e imposto menor. Mudar só a cesta de bens não basta.

**Opções de regra para o dono** (recomendada primeiro; o que cada uma faria é estimativa minha,
não medida; os exemplos históricos saíram até haver fonte lida):

| # | Regra | O que faria com o PIB |
|---|---|---|
| **1 (recomendada)** | O dividendo da paz segue a agenda do governo: o que o Estado deixa de gastar em armas vai, na proporção da agenda, a serviços e obras (escola, hospital, a fila de obras) e a imposto menor, e não à cesta de bens, que esbarra na oferta. O que não vira gasto no mês não fica parado no caixa além da reserva. | Mantém a demanda do Estado no nível de antes, com outra composição: o PIB deve ficar perto do desligado, e a escola e a saúde sobem |
| 2 | Imposto menor: a alíquota cai pelo tamanho da compra militar que saiu | A demanda passa às famílias; o PIB depende de quanto elas poupam (no jogo, a poupança vai ao fundo de investimento). Menos Estado, mais consumo e investimento privado |
| 3 | Abater dívida devagar (um teto ao ritmo; hoje a dívida já cai porque o não gasto não é tomado emprestado) | O PIB ainda cai, menos e mais devagar; a dívida cai |

- **A 1 é a recomendada** porque é a mais próxima do jogador: as alavancas do governo (D3, D8)
  já escolhem serviços e obras, e a agenda do governo diz para onde vai o dinheiro.
- **A 2 encaixa na 1** como parte da agenda (governos de direita cortam imposto, os de esquerda
  gastam).
- **A 3 sozinha** é o que o jogo já faz e o que derruba o PIB.

### O dividendo da paz (DP1, chave `peace_dividend`, desligada)

O dono escolheu a opção 1. Feito assim (`econ::public`, `data/economy/dividend.ron`; save novo
pela referência guardada no mundo):
- **O dividendo é a queda recente:** cada país guarda a média de cerca de um ano da sua sala
  militar (cada semana anda 1/52 até a da semana, `GameWorld::dividend`). O dividendo da semana é
  quanto a sala está abaixo dessa média. Uma queda antiga deixa de pagar dividendo: o orçamento
  já se ajustou a ela.
- **A cesta civil não fica com ele** (`fixed_basket_with`).
- **A agenda:** a lei de propriedade diz a divisão até as agendas dos regimes existirem (fase 7):
  sob `laissez_faire`, um terço a obras e o resto a imposto; nas outras leis, dois terços a obras.
  **Valores de desenho**, sem fonte.
- **Obras:** a parte de obras de um mês entra no orçamento das obras públicas do mês, acima da
  regra da reserva (`dividend_works`).
- **Imposto:** em janeiro, as alíquotas do ano caem pela parte do imposto sobre a receita,
  arredondado para baixo: o imposto cede no máximo o que a queda paga (`dividend_taxes`).
- **Teste:** `tests/peace_dividend.rs`.

**O erro do primeiro desenho** (medido em 2026-11-30, `target/exp/dp-*.txt` do ramo de
experimento): o dividendo era a distância entre a parcela militar fixada e o peso militar da
regra, todo ano, e a parte do imposto cortava até 30 % das alíquotas por ano. Como a IA baixa a
parcela de quase todos os países e a mantém baixa, o corte se repetia ano após ano; com a receita
menor, o orçamento seguinte encolhia, e o Estado do mundo caiu de 21,5 % para 12,5 % do PIB em
1975 (imposto de 20,5 % para 12,6 %). A parte de obras ficava no caixa, à espera da regra da
reserva, e não virava gasto. O PIB dos EUA subiu, o do mundo caiu (−1,9 % em 2000, −4,6σ). O
desenho de agora mede só a queda recente, põe as obras no orçamento do mês e limita o imposto
ao que a queda paga.

**Medido** (rodadas de 76 anos com `ai_budget`, `target/exp/{base-on2,dp3-on,fix-on,dp3-fix-on}`
do ramo de experimento; σ da faixa de 15 amostras do `17782c2`; PIB em trilhões; países acima de
40 % de poupança parada em algum janeiro dos anos 1950 / 1970 / 1990):

| Rodada | PIB dos EUA 1975 | 2000 | PIB do mundo 1975 | 2000 | Acima de 40 % |
|---|---|---|---|---|---|
| `ai_budget` | 5,629 | 9,462 | 33,508 | 67,202 | 16 / 14 / 13 |
| DP1 | 6,674 (+7,9σ) | 12,709 (+31,5σ) | 34,548 (+4,8σ) | 70,424 (+11,7σ) | 14 / 13 / 14 |
| conserto do laço | 7,446 (+13,8σ) | 13,809 (+42,2σ) | 36,683 (+14,5σ) | 75,839 (+31,3σ) | 15 / 13 / 12 |
| DP1 e conserto | 7,328 (+12,9σ) | 13,691 (+41,0σ) | 36,821 (+15,1σ) | 75,969 (+31,8σ) | 13 / 11 / 12 |

- **Sem o conserto, o resultado da DP1 não é estável:** uma versão anterior do mesmo desenho,
  com outro arredondamento do imposto e a referência guardada no orçamento, deu os EUA de 2000
  em 8,946 (−5σ) em vez de 12,709. O laço é biestável: uma perturbação pequena põe ou tira os
  EUA dele. Com o conserto, as duas versões dão o mesmo (13,797 e 13,691; mundo 75,503 e 75,969).

- **Só faz sentido ligada junto com `construction_loop_fix`:** o que derrubava o PIB com
  `ai_budget` era o laço do comprometido (`economy.pt-BR.md`, "A causa medida"), não o destino
  do dinheiro militar; a compra militar do mundo é cerca de 1 % do PIB.

## A paz pela razão de forças e pela própria vitória (IA14, chave `ai_peace`, desligada)

Decisão do dono em 2026-12-02 ("recomendadas"). Duas regras, só para o país sem jogador:

- **Pede a paz pela razão de forças:** além do apoio à guerra abaixo de `peace` (como hoje), o
  país quer sair quando a força de combate do seu lado cai abaixo de `peace_ratio` por mil da do
  lado inimigo (`support.rs`, `side_ratio`; `peace_ratio: 333` em `data/military/war.ron`, um
  terço). A força é a mesma do combate (`Military`), somada pelos dois lados da guerra. O pedido
  segue o caminho de hoje: a proposta vai à mesa (`negotiation`).
- **Aceita a própria vitória:** a parte que declarou aceita, sem a conta da cláusula, a proposta
  que é a demanda da guerra ou parte dela (`part_of`), vinda do inimigo
  (`treaty_table::own_victory`). Corrige a pendência de `treaties.pt-BR.md` ("A IA recusa a
  própria vitória").
- **Desligada:** `peace_ratio` vai a 0 ao carregar e a mesa chama `week_with(.., false)`; o hash de
  dez anos com tudo desligado é o do main.
- **Medida:** `tests/ai_peace.rs`. França contra Bélgica, as duas sem jogador, com a exigência de
  um pagamento: sem a chave a Bélgica não propõe a paz até abril de 1925; com ela, propõe.
- **Fica para depois:** a conta que soma o fim da guerra (o custo semanal que para) a qualquer
  proposta, e não só à própria demanda; a paz entre coalizões continua como está em
  `treaties.pt-BR.md`. Feito no FN9 (chave `coalition_peace`, `treaties.pt-BR.md`, "A paz entre
  coalizões").

## Conscrição, serviço e pesquisa pela ameaça (IA15, chave `ai_mobilise`, desligada)

Decisão do dono em 2026-12-02 ("recomendadas"): a conscrição, o prazo de serviço e a pesquisa
seguem a meta de gasto pela ameaça (IA5), com atraso de anos. Código em `war/mobilise.rs`;
valores em `data/military/peace.ron`, `ai_mobilise` (todos VALORES DE PROJETO).

- **O impulso:** a cada janeiro, o país sem jogador lê quanto o seu gasto militar está acima do
  piso das forças, como parcela do teto de paz (`peace_cap`), de 0 a 1000; em guerra, 1000. O
  gasto da IA5 sobe no máximo meio ponto do PIB por ano, e por isso o impulso vem anos depois da
  ameaça. Lê só as alavancas que a IA5 fixou: sem `ai_budget`, nada se move. O primeiro janeiro é
  o de 1926 (`first_year`), porque no primeiro mês o orçamento salta direto para a meta.
- **A lei:** num país de ao menos 1 milhão de habitantes (`min_population`), acima de `law_up`
  (500) o governo pede a lei de conscrição seguinte, mais dura, se os grupos que contam não a
  barram (apoio de ao menos `up_backing`, −300); abaixo de `law_down` (100), em paz, a mais
  branda, se eles a apoiam (ao menos 300). Um degrau por vez e não dentro dos cinco anos de
  descanso do grupo (`polity::COOLDOWN_YEARS`). A lei passa pelo pedido de lei (`SetLaw`) e o
  exército de paz cresce pela regra que já existe (`law_scaling`).
- **O serviço:** com a reserva por coorte (`reserve_cohorts`), os meses de serviço vão dos da lei
  (ou do número de 1925 do país, sob a lei de 1925) até `months_full` (24) pelo impulso, no
  máximo `months_step` (6) por ano, para cima e para baixo. Exército de voluntários não tem
  serviço.
- **A pesquisa:** com impulso de ao menos `research_up` (300), a ciência nova vai para a técnica
  militar aberta mais barata (o foco da pesquisa); abaixo, o foco militar é solto. É o primeiro
  passo: o foco muda a direção da ciência nova, não o esforço total.
  - **O defeito:** a mais barata da tabela pode estar décadas adiantada. A ciência adiantada custa
    1 + (anos/5)² vezes a tabela, e o foco não larga a escolha. O Japão de 1936 mirava o míssil
    balístico (demonstrado em 1957) e, enquanto isso, não estudava mais nada.
  - **A regra** (chave `military_focus_in_time`, desligada): o foco só vale para a técnica militar que já
    não paga por estar adiantada (três anos antes de ser demonstrada, a data do próprio custo). Sem
    nenhuma, o foco militar é solto e a ciência nova volta para a mais barata de qualquer campo, até
    outra militar chegar à sua hora. Nada novo no save.
- **Nada novo no save:** a lei, os meses e o foco são a memória (com `law_by_years`, abaixo, a conta de
  anos entra no save).

### Medida de 101 anos (IA15 com `ai_budget` e `reserve_cohorts`)

Saídas: `target/ia15/plain.txt` e, com `war,crisis,ai_crisis,forces_1925_quality,
forces_1925_standard`, `target/ia15/war.txt` (`tests/ai_mobilise.rs`, `a_century_of_mobilisation`,
ignorado).
- **A guerra move tudo:** a China entra na guerra contra o Japão em 1942. Em 1943 passa ao serviço
  seletivo; os meses vão a 18 em 1944 (os 12 da lei mais um passo de 6) e, com a paz, descem a 16
  em 1946 e a 13 em 1951. A China põe a ciência nova em mísseis de 1943 a 1946, e o Japão em
  foguetes e mísseis de 1943 a 1951.
- **As grandes potências não mudam a lei em paz:** o impulso fica abaixo de 500 (a URSS 420 em
  1926, a Polônia 360 em 1933, o Japão 330 em 1956). A pesquisa militar entra quando passa de 300.
- **A Alemanha de 1935 não acontece:** o impulso alemão fica entre 60 e 110, porque a ameaça da
  IA5 mede o poder hostil que alcança o país, não o revisionismo. A conscrição alemã depende de o
  orçamento ler a reivindicação (IA13) como motivo de rearmar. Fica anotado como dependência; a
  FN21, abaixo, soma o revisionismo ao impulso.
- **Países médios e fracos se armam em 1926:** 14 países, entre eles Irlanda, México, Pérsia,
  Iraque, Etiópia, África do Sul e Nova Zelândia, endurecem a lei em 1926 e de novo em 1931–36.
  Eles estão no teto de paz da IA5 (a ameaça é a de vizinhos muito mais fortes). A Pérsia (1925)
  e o Iraque (1935) tiveram mesmo a conscrição; a Irlanda e a Nova Zelândia (que a aboliu em
  1930), não. É calibração da ameaça da IA5 para países pequenos, para a fila de equilíbrio.

### A lei por anos de ameaça (MB1, chave `law_by_years`, desligada; ligada no perfil rd1)

**O defeito medido** (perfil rd1 de 92 chaves, 101 anos): a lei só sobe. São 43 subidas e nenhuma descida
em um século. Quatorze das subidas são em janeiro de 1926, o primeiro mês em que a regra corre: o
orçamento de 1925 salta para a meta no primeiro mês, e um único janeiro acima de `law_up` basta. A descida pede um
apoio de 300 à lei mais branda, que nenhum país teve em nenhum ano daquele século.

**A regra** (`war::mobilise`, `next_run` e `law_step`; valores em `data/military/peace.ron`, `law_by_years`):
- Cada país guarda quantos janeiros seguidos o impulso passou acima de `law_up` ou, em paz, abaixo de
  `low` (300). Um ano no meio zera a conta. A guerra conta como impulso cheio.
- Com `up_years` (5) janeiros acima, a lei sobe um degrau; com `down_years` (5) abaixo, desce um.
- Entre duas leis do grupo passam ao menos os cinco anos de descanso da política ou os `up_years`/`down_years` da
  direção pedida, o que for maior. A conta não zera depois de um degrau, porque diz há quanto tempo a ameaça
  dura; sem essa espera, com um prazo de dez anos o segundo degrau viria cinco depois do primeiro. Com cinco e
  cinco nada muda.
- A lei não desce além daquela com que o país começou. Sem esse piso, a conta desarmaria a França e
  outros por volta de 1930–35, só porque o impulso deles é baixo em paz.
- Para descer, os grupos que contam não podem ser contra no total (`down_backing`, 0).
- A reserva já formada envelhece pela regra que existe (`reserve_cohorts`); nada é apagado.
- A conta entra no save (versão 84, `GameWorld::drive_years`); vazia com a chave desligada.

**Por que cinco:** dos 24 países de ao menos 1 milhão de habitantes acima de 500 em janeiro de 1926, cinco (Suíça,
Guatemala, Nova Zelândia, URSS e Venezuela) caem antes do quinto janeiro. O salto do primeiro mês era só
isso para eles. Cinco é também o descanso que a política já dá entre duas leis.

**Medida** (2026-12-22, mesma base; hashes finais `d34e01d4` sem e `6ce85a02` com; dados em
`bf-study-data/war-cal/rd1/mb1`):

| década | sobe, sem | desce, sem | sobe, com | desce, com |
|---|---|---|---|---|
| 1926–29 | 14 | 0 | 0 | 0 |
| 1930–39 | 10 | 0 | 20 | 0 |
| 1940–49 | 4 | 0 | 2 | 3 |
| 1950–59 | 3 | 0 | 3 | 4 |
| 1960–69 | 3 | 0 | 1 | 3 |
| 1970–79 | 4 | 0 | 2 | 2 |
| 1980–89 | 2 | 0 | 3 | 1 |
| 1990–2025 | 3 | 0 | 3 | 0 |
| **século** | **43** | **0** | **34** | **13** |

- Descem México (1944 e 1949), Pérsia (1945 e 1950), Iêmen (1952 e 1957), África do Sul (1953), Israel (1963 e
  1968), Serra Leoa (1968 e 1973) e Etiópia (1979 e 1984).
- Em 2025, 69 dos 128 países de ao menos 1 milhão têm o serviço universal, em vez de 79.
- O mundo tem 19,4 milhões de soldados em 2022, em vez de 22,1. O México de 1985 tem 361 mil, em vez de 1,11
  milhão; a Pérsia, 156 mil, em vez de 594 mil.
- O PIB do mundo em 2022 fica em 102,9 trilhões, contra 103,3 sem a chave. A faixa de ruído das nove rodadas do
  rd1 vai de 103,0 a 105,0: está 0,1 % abaixo dela. O gasto em bens militares fica dentro da faixa.

**O que ela não resolve:** onze dos quatorze países de 1926 continuam acima de 500 e sobem em 1930. A ameaça
que a IA5 lê para o vizinho fraco é persistente, e não um salto. Contra as fontes de 1926 (*Statesman's
Year-Book* de [1928](https://archive.org/details/in.ernet.dli.2015.101693) e [1935](https://archive.org/details/in.ernet.dli.2015.85575)):
- a Nova Zelândia, que suspendeu o treino obrigatório (1935, p. 428), já não endurece a lei;
- a Pérsia, com lei de 1925 ([Cronin, 1998](https://www.cambridge.org/core/services/aop-cambridge-core/content/view/75F219B341B0E40C7F6E2591E2F28FAF/S002085909800025Xa.pdf/div-class-title-conscription-and-popular-resistance-in-iran-1925-1941-div.pdf)), sobe mais tarde do que na história;
- a Irlanda, de voluntários, continua subindo. É a calibração da ameaça da IA5, e nenhum país é forçado.

**Contra o rd1, em dez pares** (2026-12-23, 60 anos, perfil rd1 de 95 chaves, critério escrito antes de rodar). Reprova se
o mundo de 1984 piorar com |t| > 2,8 em população, PIB, alfabetizados, expectativa de vida ou mortes por mil, ou se algum
dos 18 países de `forces_minor.ron` perder mais de 10 % do PIB em 1930:

| Mundo em 1984, diferença contra o rd1 | `law_by_years` | t | com `forces_1925_quality` e `training_by_class` | t |
|---|---:|---:|---:|---:|
| População | −0,06 % | −2,1 | −0,42 % | −7,2 |
| PIB | +0,27 % | +1,3 | +0,30 % | +1,2 |
| Alfabetizados | +0,05 % | +1,4 | +0,34 % | +2,0 |
| Expectativa de vida | +0,01 % | +0,1 | −0,15 % | −1,9 |
| Mortes por mil | +0,04 % | +0,4 | +0,38 % | +1,8 |
| Soldados, milhões (rd1: 15,86) | 14,67 | | 15,06 | |
| Pior dos 18 países, PIB de 1930 | −0,3 % | | −1,1 % | |

- **Sozinha, passa. Com o treino por classe, reprova pela população.** Dos países que perdem gente na combinação, a China vem
  muito à frente: 18,2 milhões a menos em 1984; o segundo é o Raj, com 3,3 milhões.
- **A China muda a lei em paz** em zero de dez pares com a chave sozinha e em dez de dez com o treino: nove em 1951 e uma em
  1971. Em todas ela volta ao exército voluntário depois, em 1957 ou 1980; numa das nove, a lei sobe de novo em 1974 e desce
  em 1981. Só com o treino, sem esta chave, são também dez de dez, em 1942 ou 1947, sem volta.
  *A previsão escrita antes de rodar estava errada:* era zero de dez nos dois casos, supondo que o impulso de uma guerra curta
  durava um janeiro só.
- **Por que cinco janeiros não bastam aí** (medido numa das rodadas): depois da guerra, o orçamento militar desce devagar.
  Fica em 13,2 % do PIB em janeiro de 1949, 9,0 % em 1950, 6,6 % em 1951 e 5,2 % em 1952, com alvo de 1,3 a 1,5 %. A conta lê
  esses anos de paz como ameaça que dura. *Candidata, sem código nem medida:* deixar de contar
  os janeiros em que o orçamento só desce de uma guerra.
- **Medida de novo sobre o perfil com `forces_1925_minor`, passa,** e em nenhum dos dez pares a China muda a lei. O dono a ligou
  no rd1 sozinha (MB2, 2026-12-23); a tabela está em `rules-together.pt-BR.md`.
- **Pergunta aberta:** por que os nascimentos chineses ficam abaixo do rd1 daí em diante (39,6 contra 40,0 por mil em 1960).

## O revisionismo no impulso (FN21, chave `revisionist_drive`, desligada)

Decisão do dono em 2026-12-03 ("recomendadas"): o revisionismo da FN18 alimenta o impulso de
rearmar da IA15. Código em `war/mobilise.rs` (`MobiliseSetup::drive`); valor em
`data/military/peace.ron`, `ai_mobilise.revisionism_weight`.

- **A regra:** ao impulso do orçamento soma-se o apoio do movimento `revisionism` (por mil de
  quem ele atrai) vezes `revisionism_weight` (2000, VALOR DE PROJETO), até 1000. Com um quarto
  desse povo atrás do movimento, o impulso ganha 500, o `law_up`. Precisa de `ai_mobilise`; o
  apoio só cresce com `lost_territory` (FN18). A lei, o serviço e a pesquisa leem o impulso
  somado, como antes.
- **Medido** (`tests/revisionist_drive.rs`): a Alemanha de fevereiro de 1926, com o apoio posto
  em 100 por mil, vai de 60 a 260 com a chave e fica em 60 sem ela.
- **Conferência** (`tests/lost_territory.rs`, `revisionism_with_the_lost_territory`, ignorado,
  `BF_YEARS=10`, com `lost_territory,ai_budget,ai_mobilise,reserve_cohorts`): o apoio
  revisionista alemão sobe de 2 por mil em 1926 a 17 em 1935. O impulso alemão vai de 100 a 134
  em 1935 com a chave (de 60 a 64 em 1926), e a Alemanha segue no exército de voluntários.
- **Dependência anotada:** a regra funciona, mas a Alemanha de 1935 ainda não acontece. O apoio
  da FN18 é de 17 por mil em 1935; o NSDAP teve 37 % dos votos em julho de 1932. O gargalo é o
  crescimento do movimento (o desemprego e a perda de território da FN18), que fica para a fila
  de equilíbrio, não o peso deste passo.
- **Na tela** (painel do país, print 420): com `ai_mobilise`, o "Impulso de rearmar" de cada país
  da IA, com os limites da lei (`law_up`, `law_down`) e da pesquisa (`research_up`); com a chave,
  a parte que vem do revisionismo. O país do jogador não tem impulso: a IA não fixa o orçamento
  dele.

## Tarifa e embargo como arma (EP1, chave `ai_economic_pressure`, desligada)

Decisão do dono em 2026-12-02 ("recomendadas"): tarifa em degraus contra quem a IA hostiliza e de
quem depende pouco; embargo só em guerra ou crise; nunca contra fornecedor sem substituto. Código
em `crates/bf-sim/src/pressure.rs`; valores em `data/diplomacy/relations.ron`, `pressure`
(VALORES DE PROJETO). Carrega as relações com ela.

- **A tarifa:** a cada trimestre, o país sem jogador mede as relações. Contra cada parceiro, a
  sobretaxa sobre todos os bens dele (CT2) vai em direção ao degrau que a hostilidade alcança, um
  degrau por trimestre, para cima e para baixo: 10 pontos desde 150, 25 desde 400, 50 desde 600.
  Só contra parceiro que lhe vende no máximo 10 % das importações (`dependence_max`, fluxos do
  ano anterior). Preferência (valor negativo) fica como está, e os acordos em vigor seguem
  limitando a tarifa: a IA não quebra cláusula por ela.
- **O embargo** (CT6): só em guerra com o parceiro ou com crise aberta entre os dois; suspenso
  quando nenhuma das duas vale.
- **Nunca contra fornecedor sem substituto:** o parceiro que é, em algum grupo de edifícios, o
  único vendedor acima da metade do favorito na preferência do país (`TradeState::pref`). Sem as
  preferências (`trade_by_pair` desligada), vale só a dependência.
- **Nada novo no save:** as tabelas e os embargos são a memória.
- **O país do jogador** fica de fora, salvo com `folder_delegation`: aí a mesma conta move os pontos
  dele enquanto a alavanca for da pasta do Comércio, e o embargo vira proposta (`delegation`).

### Medida de 101 anos

Saídas: `target/ep1/plain.txt` e `target/ep1/duties.txt` (com `trade_by_pair,customs_duties`), de
`tests/ai_pressure.rs`, `a_century_of_pressure` (ignorado); cada uma roda sem e com a chave.
- **Sobretaxas:** 60 em vigor em 1930 (56 com as tarifas por par), 74 a 78 em 1940 e cerca de 100
  de 1970 em diante; nenhum embargo, porque as rodadas não têm guerra nem crise. Os pares mais
  altos são rivais: URSS e Romênia, Iugoslávia e Albânia, Paraguai e Bolívia, Polônia e Lituânia,
  China e Tibete ou Mongólia, Japão contra a China.
- **O comércio cai pouco:** o comércio do mundo sobre o PIB fica até 0,002 abaixo da rodada sem a
  chave (0,0599 contra 0,0588 em 2020; com as tarifas por par, 0,0778 contra 0,0775).
- **Dependência do modelo de comércio:** a Irlanda sobretaxa a Grã-Bretanha porque, no comércio do
  jogo, só 3,6 % das suas importações vêm dela em 1940 (na história, cerca de metade). A regra lê
  o que o comércio mede; o desvio é do comércio entre pares, para a fila de calibração.

## O neutro prejudicado pelo bloqueio (NB1, chave `blockade_grievance`, desligada)

Decisão do dono em 2026-12-02 ("recomendadas"): o neutro prejudicado por bloqueio acumula
ressentimento e a relação piora; entrar na guerra fica com a IA13. É o caso dos EUA de 1915–17.
Código em `crates/bf-sim/src/war/grievance.rs`; valores em `data/diplomacy/relations.ron`
(VALORES DE PROJETO). Precisa de `war`. Guarda os agravos: save 61.

- **O agravo:** a cada mês, o país em paz cujo comércio com um país bloqueado é cortado
  (`SeaWar::cut`: os pares cujas rotas por mar passam todas por uma zona do bloqueador) acumula
  um agravo contra o bloqueador. O agravo cresce pela parte do seu comércio que o corte leva (os
  fluxos do ano anterior, nos dois sentidos): `gain` (300) por mês com todo o comércio cortado.
  Sem corte, cai `decay` (50) por mil por mês, no mínimo 1. Vai de 0 a 1000.
- **A relação:** o maior agravo entre os dois é um termo próprio da hostilidade (`weights.
  grievance`, 400: um agravo inteiro sozinho leva o par ao limiar da exigência da sombra). Só o
  neutro guarda agravo: o bloqueado está em guerra.
- **A guerra:** não há guerra automática; a hostilidade maior pode virar exigência pela IA13.
- **Medida** (`tests/blockade_grievance.rs`): a Grã-Bretanha bloqueia a Alemanha em 1926, e os EUA,
  em paz, perdem o comércio com ela (cerca de 8 % do seu comércio). O agravo dos EUA contra a
  Grã-Bretanha sobe 24 por mês, a 288 em um ano, e a hostilidade do par vai de 48 a 163. Um ano
  depois de o bloqueio acabar, o agravo está em 160. No ritmo, o agravo inteiro leva três anos e
  meio (os EUA de 1914 a 1917).
- **Fica para depois:** o ataque ao comércio (MF5) como corte, e o agravo do neutro que perde
  navios. O ataque ao comércio já entra como bloqueio (o atacante é bloqueador do país que
  ataca); o navio perdido entrou no MF5b, abaixo.

### O mercante afundado (MF5b, chave `merchant_grievance`, desligada)

Decisão do dono em 2026-12-03 ("recomendadas"): o navio mercante afundado soma ao agravo do NB1
pela tonelagem. Código em `crates/bf-sim/src/war/grievance.rs` (`raiders`, `sunk`); valores em
`data/diplomacy/relations.ron`, `grievance.sunk` (VALORES DE PROJETO). Precisa de
`blockade_grievance`. Nada novo no save: a tonelagem sai das missões e do corte a cada mês.

- **Quem afunda:** a força-tarefa com a missão de atacar o comércio (MF5), na zona, sem viagem, e
  com o ataque cortando (o atacante está nos bloqueios contra o inimigo). Conta a parte dela dos
  submarinos do país.
- **Quanto:** `per_sub` (5.000) toneladas por mês por submarino, sobre todas as bandeiras que
  comerciam com o inimigo. Cada neutro perde a sua parte do comércio do inimigo, entre os pares
  que o ataque corta.
  - Caso: em abril de 1917, o pior mês dos U-boats, foram afundadas cerca de 860 mil toneladas
    por cerca de 130 submarinos em serviço, umas 6.600 por submarino.
- **O agravo:** cada mil toneladas valem `per_kilotonne` (20), somados ao agravo do corte contra
  quem atacou.
  - Caso: os navios americanos afundados de fevereiro a março de 1917 (umas 30 mil toneladas)
    vieram sobre o agravo de 1915 e 1916 e trouxeram a declaração de abril. As 30 mil toneladas
    valem 600, três quintos de um agravo inteiro.
- **Medida** (`tests/merchant_grievance.rs`; a Itália ataca o comércio britânico em janeiro de
  1926, e os EUA, em paz, perdem o comércio com a Grã-Bretanha):
  - os 43 submarinos italianos afundam 19.135 toneladas americanas por mês;
  - o agravo dos EUA contra a Itália vai a 410 no primeiro mês e ao teto de 1.000 no terceiro;
  - só com o corte, ele fica em 28 no primeiro mês e em 168 no sexto.
  - A regra lê o comércio entre pares do jogo; os EUA de 1917 tinham pouco navio na zona de
    guerra. A parte do neutro no comércio do inimigo é a medida, não a bandeira dos navios.
- **A tela** (painel do país, relações, "Agravos pelo bloqueio", junto do NB1).
  - Abaixo da linha do agravo do neutro contra quem ataca vêm as toneladas de navios mercantes
    afundadas no mês e quanto elas somam ao agravo, por exemplo "19.135 t (+382 ‰)". A conta é
    `war::grievance::sunk`, a mesma da regra.
  - Uma nota dá a regra: cada mil toneladas somam `per_kilotonne`.
  - Prints 432 (`tests/shots_grievance.rs`); layout em `tests/grievance_layout.rs`, com o caso da
    medida acima.

## Aliança contra o mesmo inimigo (IA16, chave `ai_alliance`, desligada)

Decisão do dono em 2026-12-02 ("recomendadas"): a IA propõe aliança a quem tem o mesmo maior
inimigo, pela conta que decide se honra (IA4). Código em `crates/bf-sim/src/alliance.rs`; valores
em `data/diplomacy/shadow.ron`, `alliance` (VALORES DE PROJETO). Precisa de `war`.

- **O maior inimigo:** a cada janeiro as relações são medidas. O maior inimigo de um país é aquele
  contra quem a hostilidade é a maior, desde `hostility_min` (150: uma rivalidade; em 1925 a
  Alemanha e a Polônia estão em 263, a URSS e a China ou o Japão entre 154 e 172). Com o 400 da
  exigência quase não há inimigo comum: em 1925, só o Peru, de Equador e Chile, e ele não tem
  forças.
- **O par:** dois países sem jogador com o mesmo maior inimigo, nenhum deles súdito que deu a
  política externa (o Raj, um protetorado), sem guerra entre eles e sem defesa mútua já em vigor.
- **A conta:** cada um honraria a chamada pela conta da IA4 (`third::would_honour`): o poder de
  combate do inimigo sobre o dos dois juntos, vezes os anos de guerra, no máximo a confiança vezes
  a prontidão de cada um. Os dois precisam passar. Cada país assina no máximo uma aliança nova por
  ano, o par mais hostil ao inimigo primeiro.
- **O acordo:** defesa mútua (`Defence`, de todos para todos) por `term_years` (10), com
  `notice_years` (1) de aviso. Passa pela mesa (`treaty_table::sign_now`), que o fecha como
  assinado: o registro e os deveres (`duties`, a chamada da W4) são os da mesa. O prazo vence pelo
  `TreatyMonth`, que roda com `clause_tests` ou `reputation`; vencido, o par que ainda tem o mesmo
  inimigo assina de novo.
- **Fica para depois:** a proposta ao jogador (feita pela FN15, abaixo), o alcance no
  lugar do poder de combate total (a conta da IA4 também não o lê) e os aliados do inimigo.

### Medida de 101 anos

Saídas: `target/ia16/plain.txt` (`war,crisis,forces,ai_alliance`) e `target/ia16/crisis.txt`
(com `ai_crisis,forces_1925_quality,forces_1925_standard`), de `tests/ai_alliance.rs`,
`a_century_of_alliances` (ignorado).
- **Sete alianças em cada:** Romênia e China contra a URSS (1925; com a qualidade, EUA e Japão),
  Iugoslávia e Grécia contra a Albânia (1926), França e Bulgária contra a Turquia (1936), Alemanha e
  Polônia contra a Lituânia (1939), URSS e Bulgária contra a Romênia (1939), Romênia e Turquia
  contra a Bulgária (1941), Suécia e URSS contra a Finlândia (1941; 1943 com a crise).
- **A guerra de 1942 some:** com `ai_crisis`, a guerra da China contra o Japão de 1942 (IA13) não
  acontece. A causa provável, não medida termo a termo: o Japão aliado aos EUA desde 1925 conta,
  na razão de forças da China, com quem se juntaria a ele.
- **Nenhuma aliança depois de 1943:** as relações mudam pouco depois disso no jogo, e os pares
  com inimigo comum já estão aliados. Nenhuma vence nas duas rodadas, que não ligam
  `clause_tests` nem `reputation`.

### Garantia, não agressão e o jogador (FN15, chave `ai_agreements`, desligada)

Decisão do dono em 2026-12-03 ("recomendadas"): a IA16 se estende a garantia e não agressão, e a
IA propõe acordos ao jogador pela mesa. Código em `alliance::deals`; os mesmos valores da IA16.
Precisa de `ai_alliance`. Desligada, a IA16 fica como era.

- **Garantia:** o par com o mesmo maior inimigo em que só o mais forte honraria a defesa mútua
  (a conta da IA4 de cada um). O mais forte garante as fronteiras do mais fraco
  (`BorderGuarantee`, de um lado só), como a Grã-Bretanha e a França à Polônia em 1939. Se os dois
  honram, é aliança, como na IA16.
- **Não agressão:** dois países hostis entre si (desde `hostility_min`), cada um com o maior
  inimigo em outro lugar, prometem não se atacar (`NonAggression`, de todos para todos). Cada um
  fica com as mãos livres contra o seu maior inimigo, como no pacto soviético-polonês de 1932 e no
  germano-soviético de 1939. O par mais hostil vai primeiro.
- **Um acordo novo por país por ano**, de qualquer tipo: primeiro as alianças e garantias contra o
  inimigo comum, depois a não agressão.
- **O jogador:** o par com o jogador vira proposta na mesa (`treaty_table`), e o jogador responde
  lá, no prazo da mesa.
  - **Só com `negotiation` ligada** (decisão do orquestrador em 2026-12-03, pelo critério da
    NEG1): sem a mesa, o jogador não tem onde responder, e a IA não lhe propõe nada
    (`AllianceSetup::ask_player`). Entre IAs, nada muda: a escolha dos pares é a mesma.
  - Só a conta do lado da IA decide se ela propõe:
    - aliança, se a IA honraria;
    - se não honraria e é a mais fraca, ela pede a garantia do jogador;
    - não agressão, como entre países sem jogador.
  - Uma proposta recusada ou vencida não se repete (`refused_recently` da mesa).
- **Teste** (`tests/ai_agreements.rs`):
  - `it_needs_the_alliances`;
  - `guarantees_and_non_aggression_are_signed`: em janeiro de 1925, ligada, sai não agressão
    além das defesas da IA16;
  - `the_clauses_of_each_kind`;
  - `the_player_is_asked_at_the_table`: com a Polônia jogando, a Alemanha lhe propõe a não
    agressão, que fica aberta na mesa, sem assinar.
  - `without_the_table_the_player_is_not_asked`: sem `negotiation`, nenhuma proposta à Polônia,
    e os acordos entre IAs são os mesmos que com a mesa.
- **Conferência 1925–1950** (`agreements_1925_1950`, ignorada, `war,crisis,forces,ai_alliance,
  ai_agreements`): 21 acordos, 8 defesas e 13 de não agressão.
  - **As defesas são as da IA16**, menos Grã-Bretanha e Chile (1934), que entra no lugar de uma
    não agressão.
  - **Não agressão:**
    - Alemanha e Polônia, e Grã-Bretanha e URSS (1925);
    - Polônia e URSS (1926; a história a assinou em 1932);
    - França e Itália, e Hungria e Romênia (1939);
    - URSS e Romênia (1942);
    - e pares sul-americanos (Bolívia e Chile, Argentina e Uruguai, Chile e Argentina).
  - **França e Iraque (1925) e Turquia e Iraque (1934):** o Iraque é mandato britânico, mas não é
    súdito que deu a política externa no dado, então assina.
  - **A Alemanha e a Polônia assinam em 1925**, nove anos antes da história, porque a
    hostilidade de 263 passa o mínimo de 150 e cada uma tem o maior inimigo em outro lugar.
- **Dependências anotadas:**
  - **Nenhuma garantia em 25 anos.** A conta da IA4 só difere entre os dois do par pela confiança
    e pela prontidão de cada um, e em nenhum par o mais forte honra sozinho.
  - **Nenhum acordo vence.** Os prazos vencem pelo `TreatyMonth`, que a conferência não liga.
  - **A não agressão ainda não pesa na escolha da IA de exigir (IA13).** Quebrá-la ao declarar
    já é quebra registrada (`third`, `NotAttack`). Quem entra numa guerra não entra contra o
    parceiro do pacto (`join`).
- **Na tela** (prints 425 e 426): no painel Acompanhamento, acima das seções, cada proposta à
  espera da resposta do jogador ("Alemanha propõe: Não agressão", "Responder em 3 semanas"). O
  clique, ou Z + A, abre a proposta nas Agendas, onde o jogador aceita, recusa ou contrapropõe.
  Só com a chave; a mesa só aparece no cliente com `negotiation` (ver a dependência abaixo). Teste
  `proposal_layout` (com e sem a chave).
  - **Dependência:** com `ai_agreements` e sem `negotiation`, a IA propõe ao jogador, mas o
    cliente não mostra a mesa, e a proposta vence sem resposta.

### Denunciar ou quebrar pela conta (FN16, chave `ai_denounce`, desligada)

Decisão do dono em 2026-12-03 ("recomendadas"): a IA denuncia ou quebra um acordo quando ele
custa mais que a reputação perdida. Código em `crates/bf-sim/src/denounce.rs`; os valores são os
da IA16 e da IA4. Precisa de `ai_alliance`.

- **Quem pesa:** a cada janeiro, o país sem jogador pesa cada pacto em que promete defesa
  (`Defence` ou `BorderGuarantee`). Fora ficam o súdito que deu a política externa e o pacto
  contra um inimigo com quem ele já está em guerra.
- **Só pactos de segurança:** acordos feitos apenas de defesa, garantia, não agressão e consulta.
  Sair de um deles nunca leva junto uma base, uma dívida ou uma fronteira.
- **O custo de manter:** o custo de entrar da IA4 contra o maior inimigo do parceiro, pela
  chance de a chamada vir. A chance é a hostilidade desse inimigo ao parceiro, por mil; é valor
  de desenho meu, e a decisão diz só "pela conta".
- **O preço de sair:** o preço de trair da IA4, a reputação perdida. Os dois termos são a conta
  da IA4 (`third::would_honour`) com o poder do inimigo pesado pela chance. Sai quem não honraria.
- **Como sai:**
  - **com aviso** (`notice_years` acima de zero), denuncia: o prazo do pacto passa a acabar quando
    o aviso vence, sem quebra;
  - **sem aviso**, quebra agora: uma quebra (`Denounced`) por cláusula que dá, e a de defesa vale
    o custo de um ano das suas forças. É o valor da cláusula na conta da IA4, e com `reputation`
    pesa na reputação de segurança.
- **A mesa não serve para essa conta:** ela dá valor zero à defesa e ao limite de armas para
  todas as partes. Só a soberania e o controle financeiro têm preço, e o prejudicado não perde
  nada. Pela mesa, a Alemanha sairia do Plano Dawes e Cuba do tratado de 1903 sem custo nenhum de
  reputação. Por isso a FN16 cobre só os pactos de segurança.
- **Teste** (`tests/ai_denounce.rs`):
  - `it_needs_the_alliances`;
  - `a_pact_it_would_not_honour_is_broken`: em janeiro de 1925 a Iugoslávia quebra o pacto com a
    Romênia. A quebra tem valor e pesa na sua reputação de segurança. Desligada, nada;
  - `with_notice_it_is_denounced`: o mesmo pacto com um ano de aviso é denunciado em 1925, segue
    em vigor e acaba em 1926 sem quebra.
- **Na tela** (só com a chave; prints 436 e 437):
  - a tela de acordos (Agendas) ganha **Pactos deixados por outros países**: data, quem saiu, o
    pacto, os parceiros e o valor da quebra, a mais nova primeiro. A que toca o país fica em
    vermelho (`agreements_view::ExitLine`);
  - o Acompanhamento avisa por doze meses quando um país deixa um pacto com o jogador ("Pacto
    rompido: …"); o clique, ou Z e D, abre a tela de acordos;
  - teste em `bf-client/tests/exit_layout.rs`: a Romênia jogando, a Iugoslávia sai em janeiro de
    1925; vista da Polônia, a mesma saída, sem aviso; desligada, nada.
  - **A denúncia com aviso não aparece**: o sim só encurta o prazo, sem registro de quem
    denunciou (anotado no ui-refinement).
- **Conferência 1925–1950** (`exits_1925_1950`, ignorada; `war,crisis,forces,treaties_in_force,
  reputation,ai_alliance,ai_denounce`): quatro saídas, todas pelo maior inimigo do parceiro ser a
  URSS, e todas quebras (os pactos de 1925 não têm aviso):
  - a Iugoslávia deixa a Romênia (1925);
  - a Tchecoslováquia deixa a Romênia (1926);
  - a Estônia e a Letônia deixam uma à outra (1926).
  - O sistema francês fica inteiro até 1950, e as oito alianças da IA16 também.
- **Dependências anotadas:**
  - **A cláusula de defesa não diz contra quem.** A Pequena Entente era só contra a Hungria; o
    pacto romeno da Tchecoslováquia e o da Iugoslávia excluíam a URSS. Como o dado não tem
    `against` na defesa, a conta lê o maior inimigo da Romênia, a URSS, e a Pequena Entente se
    parte em 1925–1926. Os bálticos fazem o mesmo, e o pacto deles durou até 1940.
  - **O prazo só vence com `clause_tests`** (o `TreatyMonth`). Sem ela, um pacto denunciado com
    aviso não acaba nunca. É a mesma dependência da IA16.
  - **A quebra pela mesa** (Dawes, os tratados com os súditos) espera a mesa dar preço à
    cláusula para o prejudicado.

## A escada nuclear pela ameaça (IA17, chave `ai_nuclear`, desligada)

Decisão do dono em 2026-12-02 ("recomendadas"): programa nuclear, teste e escada pela razão de
ameaça, com piso de PIB. Código em `crates/bf-sim/src/war/nuclear_ai.rs`; valores em
`data/military/peace.ron`, `ai_nuclear` (VALORES DE PROJETO). Precisa de `war`; carrega as
relações com ela.

- **A ameaça:** a cada janeiro, o país sem jogador mede a sua (o poder hostil que o alcança sobre
  o próprio, por mil, `relations::CountryMeasures::threat`). Um rival (hostilidade de ao menos
  `rival_hostility`, 150) que testou conta como ameaça de ao menos o degrau do teste: a bomba do
  rival pede a própria.
- **Os degraus:** desde 1500, o programa (`NuclearProgramme`) a 0,4 % do PIB por ano (`share`, o
  ritmo do Projeto Manhattan); desde 2000, o teste (`NuclearTest`) assim que tiver uma ogiva;
  desde 3000, o arsenal, com o programa no máximo que um governo pode fixar (2 % do PIB). O
  arsenal só desce abaixo do degrau do teste, para o orçamento não oscilar ano a ano.
- **O piso de PIB:** nenhum programa começa abaixo de 1 % do PIB do mundo (`gdp_floor`).
- **A parada:** abaixo de `threat_stop` (750), sem bomba de rival e sem ogiva, o programa para.
- **O uso** fica com a regra da N7 (`nuclear_use::first_uses`).
- **Nada novo no save:** os programas e os testes são a memória.

### Medida de 101 anos

Saídas: `target/ia17/plain.txt` (`war,crisis,forces,ai_nuclear`) e `target/ia17/crisis.txt` (com
`ai_crisis,forces_1925_quality,forces_1925_standard`), de `tests/ai_nuclear.rs`,
`a_century_of_the_nuclear_ladder` (ignorado).
- **A cadeia:** o Japão abre o programa em 1931 (ameaça acima de 1500; na história, o Ni-Go de
  1941) e testa em 1951 (1952 com a crise). A China, sua rival, abre em 1952–53 e testa em 1958.
  O México testa em 1976–77, e os EUA, rivais dele, abrem o programa no ano seguinte. A URSS abre
  em 1959–60.
- **Em 2025:** 12 programas, 3 testes (Japão, China, México) na rodada simples; na história,
  nove países testaram.
- **Os EUA e a URSS chegam tarde:** a ameaça medida dos EUA fica abaixo de 100 o século inteiro,
  e a bomba de 1945 não acontece sem um rival com bomba. O revisionismo e a guerra mundial não
  entram na ameaça (a mesma dependência da IA15).
- **Programas que não acabam:** com a bomba de um rival, o programa não para; dez países ficam
  com um programa a 0,4 % do PIB sem testar até 2025.

## De onde nasce a bomba (EN1 a EN4, cinco chaves, desligadas)

Decisão do dono em 2026-12-24 ("recomendadas"). A escada da IA17 só dá a bomba a quem se sente
ameaçado; a ameaça é o poder hostil dividido pelo próprio, e por isso as grandes potências quase
não a sentem. Cada parte abaixo é uma chave sobre `ai_nuclear` (`war::nuclear_ai::Ladder`):

| Chave | Regra |
|---|---|
| `nuclear_needs_fission` (EN2) | o programa só abre depois de o país entender `nuclear_fission` pela própria pesquisa (etapa `Science`); um programa já aberto segue |
| `nuclear_from_war` (EN1) | uma grande potência em guerra com outra abre programa; na paz valem a parada e a permanência da IA17 |
| `nuclear_from_powers` (EN1) | a bomba testada de uma grande potência conta como a de um rival para outra desde a hostilidade 100 (`power_hostility`), ou com rivalidade aberta no par, se não há promessa de defesa ou garantia de fronteira entre as duas |
| `nuclear_doubt` (EN4) | o guarda-chuva de um aliado não segura uma grande potência: ela abre e testa se tem motivo; os menores seguem protegidos |
| `nuclear_test_when_ready` (EN3) | quem tem uma ogiva inteira testa, sem esperar o degrau do teste |

- **Grande potência** é a medida das relações (`great_power`, 25 por mil do poder do mundo). O piso
  de 1 % do PIB do mundo continua valendo para abrir.
- **A hostilidade 100** saiu da contagem dos pares de potências no perfil rd1, antes de medir a
  regra: com 150, só China e Japão contam; com 50, quase todos os pares.
- **O guarda-chuva na guerra não muda:** `nuclear_doubt` só diz se ter um aliado com a bomba impede
  de fazer a própria, não quando a bomba do aliado conta na dissuasão (NU1).
- **EN5:** um mundo sem guerra entre potências pode chegar tarde à bomba, ou não chegar. Não há ano
  marcado.
- **O jogador** não passa por estas regras: abre programa quando quer. Nada novo no save.
- **Testes** (`tests/nuclear_ladder.rs`): a guerra entre potências abre com a ciência e não abre sem
  ela, nem contra um país pequeno; a ameaça espera a ciência; a bomba de outra potência conta a 100 e
  não a 99, nem entre aliados, nem para um país menor; quem tem ogiva testa; a grande potência duvida
  do protetor e a Polônia não.

## O guarda-chuva e o risco de escalada (N-IA, chave `ai_deterrence`, desligada)

Decisão do dono em 2026-12-03 ("recomendadas"): primeiro o guarda-chuva do aliado e o risco de
escalada; o resto nuclear depois. Código em `war::nuclear_ai::protector` e
`shadow::escalation_chance`; valores em `data/diplomacy/shadow.ron`, `escalation` (VALORES DE
PROJETO).

- **O guarda-chuva na proliferação (com `ai_nuclear`):**
  - Um país é protegido quando um aliado lhe promete defesa ou guarda suas fronteiras num acordo
    em vigor, tem ogiva inteira e já testou.
  - O protegido não começa programa nem testa. Um programa já em curso segue as regras da IA17.
  - É a Alemanha Ocidental, o Japão e a Coreia do Sul sob a bomba americana.
  - A França e a Grã-Bretanha, que fizeram a própria bomba sob o mesmo guarda-chuva, ficam como
    dependência: a regra não lê a dúvida sobre o protetor.
- **O risco de escalada na guerra (com `ai_crisis` ou `ai_join_war`):**
  - **A chance:** a de a guerra virar nuclear em `weeks` (52), lida pelo balanço de quem decide:
    o risco por semana (`escalation_risk_per_week`, 5 por mil quando os dois lados são
    nucleares), as ogivas alheias opacas antes do teste (N3) e os protetores somados (N9).
  - **A conta:** um menos a chance de nenhuma semana escalar, cerca de 229 por mil num ano.
  - **A regra:** a IA não declara (IA13) nem entra numa guerra em curso (FN11) quando essa chance
    passa de `max` (100 por mil) contra o alvo ou contra qualquer país do lado que perde.
  - **O que a regra soma:** o teto da escada já bloqueava a guerra de quem não tem segundo golpe
    contra quem tem. A regra nova cobre os casos que o teto deixava abertos à guerra: os dois
    lados com segundo golpe, ou nenhum garantido, mas os dois armados. É a paz armada entre as
    potências nucleares.
- **Teste** (`tests/ai_deterrence.rs`):
  - `off_nothing_changes`;
  - `the_chance_over_a_year`: 229 por mil entre dois arsenais; zero com um só;
  - `the_risk_stops_the_declaration`: a Alemanha com arsenal exige o Sarre, que ganha duas ogivas
    num bombardeiro quando a crise abre. Sem a chave a Alemanha declara; com ela, recua;
  - `under_the_umbrella_no_programme`: com o degrau do programa a 1000 em 1926, a Polônia abre
    um programa, e não abre mais quando os EUA, armados e testados, a defendem.
- **Na tela** (prints 433 e 434; `tests/nuclear_reach_layout.rs`, no caso da Polônia que exige
  um estado soviético sob o guarda-chuva americano):
  - na aba Forças, a seção "Guarda-chuva nuclear" diz qual aliado defende o país por acordo e já
    testou, e que o arsenal dele conta do lado do país no balanço. Com `ai_nuclear`, uma segunda
    linha diz que, sob o guarda-chuva, a IA não abre programa nem testa;
  - no "Balanço de dissuasão" da crise e da guerra, com `ai_deterrence`, uma linha dá a chance de
    a guerra direta escalar ao uso da arma em `weeks` semanas, lida do lado do jogador, contra o
    `max` em que a IA para (22,9 % contra 10,0 % no caso de teste). Passou do `max`, a linha fica
    em destaque.
- **Conferência de 101 anos** (`a_century_of_deterrence`, ignorada; IA13, FN11, IA17 e os
  tratados de 1925, com e sem a chave): os dois séculos saem iguais.
  - **As guerras:** as mesmas três, todas antes de qualquer bomba: Alemanha contra o Sarre
    (1925), China contra a Mongólia (1933) e China contra o Tibete (1936).
  - **A bomba:** o Japão abre o programa em 1931 e testa em 1952; a China testa em 1959.
    Em 2012 há dez programas, e só esses dois testaram.
  - **A chave fica dormente:** nenhum par com bomba chega a uma crise, e nenhum dos que abrem
    programa tem um protetor que testou. Os dois que testam não defendem ninguém por acordo.
  - **Dependência anotada:** a regra pesa quando houver aliança com uma potência nuclear ou
    crise entre dois armados. As duas coisas esperam a calibração da ameaça (os EUA e a URSS
    sem bomba no século, ver a IA17).

## Dependências da fase 6 anotadas nas fases anteriores

- **O gasto militar não cai na paz:** com a guerra ligada, sem nenhuma guerra, o gasto militar
  sobe a 8 a 13 % do PIB em 2000, pelo teto do orçamento (`war.pt-BR.md`, roteiro de calibração).
  O orçamento pela ameaça (IA5, `ai_budget`) o baixa; a medida de 101 anos está na seção da IA5.
- **A economia de guerra esbarra na produção:** com o orçamento de guerra da IA5, a URSS compra
  menos de um quinto do que encomenda, porque o mercado faz poucos bens militares. Falta uma regra
  que converta a indústria civil (os anos de 1940 a 1942).
- **A conscrição alemã de 1935:** a Alemanha fica com 95 mil homens em 1939, porque a lei e o prazo
  não mudam sem jogador (reserva por coorte, #356). A IA15 (`ai_mobilise`) os move pelo
  orçamento, mas o orçamento alemão não sobe sem uma ameaça medida (ver a IA15).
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
- **`lost_territory` sem medida:** o revisionismo não cresce pela terra perdida; a fatia 1 o mede,
  e a FN18 (chave `lost_territory`, desligada) o leva à política.
- **A pesquisa militar não responde à ameaça** (`war.pt-BR.md`): a IA15 (`ai_mobilise`) põe a
  ciência nova na técnica militar pelo orçamento.
- **Neutros prejudicados pelo bloqueio como casus belli** (os EUA de 1917): o agravo é a NB1
  (`blockade_grievance`); entrar na guerra fica com a IA13.

## Custo de CPU

Minha conta, sem medida: 83 países dão 3.403 pares. Medir a hostilidade de cada par uma vez por
mês, com leituras que já existem, é da ordem das medidas de influência, que já rodam mensais. As
decisões de exigir e propor olham poucos pares por país (os vizinhos e os hostis). A fatia 1 mede o
custo antes de qualquer decisão entrar.

## Fatia 4 em sombra (chave `shadow_ai`, desligada)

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

## Fatia 4 agindo: a IA exige, escala e declara (IA13, chave `ai_crisis`, desligada)

O dono decidiu a IA13 na recomendada (2026-12-02): ligar a sombra como ação, com os limiares
dela, só por reivindicação territorial. Código em `shadow::AiCrisis`; dado em
`data/diplomacy/shadow.ron` (os mesmos limiares da sombra) e `claims.ron` (`states`).
- **Com `war`, `crisis` e `forces`:** cada mês, a IA faz a exigência que a sombra faria (a
  variante do dado), só pelo motivo reivindicação e só se a reivindicação nomeia estados.
- **Os estados da reivindicação** (`claims.ron`, `states`, codificação nossa): só quando o
  território é um estado inteiro do mapa (o Corredor é Pomorze; Vilna, Wilno; o Sarre, o Saarland;
  Irlanda do Norte; a Bessarábia; Mosul; o Sanjak; a Rutênia na reivindicação húngara; o Oriente
  peruano na equatoriana; Belize; as Malvinas; a Mongólia; o Tibete; e Kwantung na reivindicação
  chinesa sobre a Manchúria, a parte que o Japão tem em 1925). Território menor que um estado
  (Memel, Teschen, a Dobruja do Sul, Tacna e Arica, o Chaco, Letícia, as faixas da América Central,
  Walwal, Zinta) fica sem estados: a IA não o exige no jogo, só na sombra.
- **A exigência:** cessão dos estados; se eles são todos os estados do alvo (o Sarre, a Mongólia,
  o Tibete), a união com o reivindicante (a operação de fronteira recusa ceder todos os estados).
- **O ritmo:** cada par exige uma vez a cada `cooldown_months` (60), no seu mês do ciclo, fixado
  pelo par (sem estado novo).
- **A resposta:** o alvo responde como a IA já responde (W3); o jogador, como quiser.
- **A escalada:** recusada, a crise fica com a IA (`CrisisSetup::ai_declares`), que no mês declara
  se o poder alcançável (o da sombra: poder de combate, quem entraria, o alcance) é ao menos
  `war_ratio` (2.000) e a dissuasão nuclear não a barra; senão recua.
- **Desligada:** a IA só responde a crises, como antes.
- **Teste** (`tests/ai_crisis.rs`, `the_ai_demands_a_claim_and_the_target_weighs_it`): a
  Alemanha exige a união do Sarre, o Sarre a pesa como existencial, recusa, e a Alemanha declara
  em junho de 1925; o Sarre pede a paz da união, a Alemanha aceita (IA14), e o Sarre é alemão
  antes de julho. Desligada, nada.
- **Conserto da leitura da exigência (2026-12-03):**
  - **O defeito:** a exigência da IA nomeia o alvo na cláusula (`Side::Parties([alvo])`), e
    `war::crisis::target_gives` só lia `Junior` e `All`. A crise lia a exigência como vazia
    ("Parcela do país pedida 0,0 %", "Nenhuma cláusula ainda"), e o alvo cedia de graça: o Sarre
    em maio de 1925, a Mongólia em 1933, o Tibete em 1936.
  - **O conserto:** `target_gives` lê também as partes nomeadas do lado B. Teste:
    `the_ai_demand_is_read_with_its_named_target`.
  - **Conferência de 1925 a 1950** (`ai_crises_1925_1950`, `war,crisis,forces,ai_crisis`):
    - **Antes:** 6 crises, todas fechadas na mesma semana e sem guerra. Quatro mudanças de dono:
      Sarre para a Alemanha (1925), Mongólia para a China (1933), Tibete para a China (1936) e
      Kwantung do Japão para a China (1937).
    - **Depois:** 11 crises, das quais 9 viram guerra: Alemanha contra o Sarre em 1925, 1930 e
      1935; China contra a Mongólia em 1933, 1938, 1943 e 1948; China contra o Tibete em 1941 e
      1946. Todas pedem a união.
    - **Nenhuma guerra anexa:** as oito que acabam até 1950 duram de um ano e meio a quatro anos
      e meio e acabam sem nada assinado na mesa, quando quem declarou desiste. A única mudança de dono é Kwantung do Japão para a
      China, cedida sem guerra em 1942.
    - **Dependência:** sem `negotiation`, a mesa não roda e o pedido de paz de quem perde nunca
      é assinado.
- **A IA13 precisa da mesa** (decisão do orquestrador, 2026-12-03): `ai_crisis` só age com
  `negotiation` ligada (teste `ai_crisis_needs_the_table`). Conferência `ai_crises_1925_1950`
  refeita:
  - **Com a mesa** (`war,crisis,forces,negotiation,ai_crisis`): igual à rodada sem ela. São as
    mesmas 9 guerras, nenhuma anexa e todas acabam sem nada assinado. O perdedor pede a união,
    mas quem declarou a recusa pela conta da cláusula (a pendência "A IA recusa a própria
    vitória", que o IA14 corrige), até desistir.
  - **Com a mesa e o IA14** (`ai_peace`): 3 guerras, cada uma assinada no mês em que começa, com
    a união:
    - o Sarre para a Alemanha (junho de 1925);
    - a Mongólia para a China (novembro de 1933);
    - o Tibete para a China (setembro de 1936).
    - Sem guerra, o Japão cede Kwantung à China em maio de 1937.
      - **Por quê (dependência anotada, não mexida):** a W3 lê a força errada. O poder de combate
        soma o exército inteiro de cada lado, sem qualidade nem alcance: a China tem 1.946.457
        homens e o Japão 242.931, e a razão sai 7.282‰. Kwantung é 18‰ do povo do Japão, então
        a razão exigida é 3.112‰ (3.000 × 500 / 482). A fronteira terrestre por Kwantung faz o
        exército chinês contar inteiro, sem o mar. Medido em maio de 1937, com a mesa e o IA14.
  - **Toda exigência é união:** as reivindicações com estados no mapa que a IA exige até 1950
    (Sarre, Mongólia, Tibete) cobrem o alvo inteiro, e a exigência de todos os estados vira
    união.
- **Decisões do dono (2026-12-03):**
  - **NEG1 (a):** `ai_crisis` exige também `ai_peace`. Teste: `ai_crisis_needs_the_table`. A
    conferência que vale é a com o IA14.
  - **NEG2 (a):** a reivindicação que cobre o alvo inteiro segue pedindo a união.
- **O século** (`a_century_of_ai_crises`, com e sem a qualidade e o padrão de 1925): ver o PR.

### Terra perdida e minoria (GV1, chave `ai_land_demands`, desligada)

Decisão do dono em 2026-12-23, que amplia a IA13: além da reivindicação, a IA passa a exigir de
verdade pelos motivos "terra perdida" e "minoria", que antes ficavam só na sombra. Os limites são os
mesmos (`hostility_min`, `power_ratio`, `threat_max`, custo). Código em `shadow::AiCrisis` e
`relations::states_at_stake`.
- **Terra perdida:** os estados com alguma região que o país tinha em 1925 e que hoje é do outro.
- **Minoria:** os estados da metrópole do outro, na fronteira terrestre, onde mais da metade das pessoas
  é da cultura principal de quem exige. Minoria espalhada não vira exigência.
- **O que isso alcança em 1925** (estados de fronteira com maioria, na parte da população do estado): Irlanda do
  Norte (Irlanda, 99 %), Ticino (Itália, 91 %), Catalunha (Andorra, 86 %), Alsácia (Alemanha e Suíça, 85 %),
  Suíça francesa (França, 77 %), Fronteira Noroeste do Raj (Afeganistão, 76 %), Kosovo (Albânia, 66 %), Sikkim (Nepal,
  59 %) e Arabistão (Iraque, 54 %). O tamanho mínimo abaixo tira parte deles, como Ticino e Suíça francesa.
- **Os Sudetos ficam de fora:** os estados do jogo são maiores que a faixa alemã. A Boêmia tem 32 % de alemães
  e a Morávia, 24 %. Pelo mesmo motivo faltam os húngaros da Romênia (29 % na Transilvânia) e os
  austríacos do Tirol do Sul (28 %). Exigir uma parte de um estado pede fronteira mais fina que a de hoje.
- **Quem fica de fora:** país que não existia em 1925 (a metrópole não exige a ex-colônia de volta) e, com
  `claim_treaty`, o par em que quem exige reconheceu a fronteira por tratado.
- **Tamanho mínimo:** os estados pedidos precisam somar `stake_min` (20 por mil) do povo de quem exige.
- **Custo:** nenhum dos dois motivos é casus belli. Com `casus_belli` ligada, a exigência custa reputação.
- **Com `agenda_tension`:** sem ela, quase nenhum par com esses motivos chega a 400 de hostilidade (nos
  anos 1930 do perfil rd1, Alemanha e Tchecoslováquia ficam em 16).

### Exigir por causa e agravo (FN10, chave `ai_cause`, desligada)

Decisão do dono em 2026-12-03 ("recomendadas"): a mesma sombra, com os motivos "causa" e
"agravo" e os limiares da IA13. Código em `shadow::reparation`; valores em
`data/diplomacy/shadow.ron`, `cause` (VALORES DE PROJETO).
- **Os motivos:** sem motivo territorial (reivindicação, terra de 1925, minoria), o país exige
  reparação em dinheiro (`Payment`):
  - **causa:** as quebras que o outro cometeu contra ele nos últimos `years` (5), cada uma pela
    parte que lhe cabe entre os prejudicados. Passado o prazo, a quebra não é mais motivo, e a
    exigência não se repete sem fim;
  - **agravo:** o ressentimento do NB1 contra o outro, de `grievance_min` (300) em diante. Um agravo
    cheio (1000) pede `grievance_money` (50) por mil do PIB de quem exige (os EUA de 1917).
- **Os limiares:** os da IA13. A participação (o dinheiro por mil do PIB de quem exige) entra no
  lugar da participação no povo: passa de `stake_min` (20) e vale `value_weight` contra o custo
  da guerra; e há a hostilidade, a razão de forças e a ameaça de terceiros. O alvo pesa o dinheiro
  sobre o próprio PIB, como o W3 já pesa uma exigência em dinheiro.
- **Precisa de `ai_crisis`.** A sombra que só registra (`shadow_ai`) fica sem os motivos novos.
- **Teste** (`tests/ai_cause.rs`):
  - `the_reparation_asked`: a parte da quebra, o prazo, só o prejudicado, e o piso e o preço do
    agravo;
  - `france_demands_the_reparation`: com os limiares abertos (o teste é do motivo), a França exige
    do Sião, que é o jogador, a reparação de uma quebra de um décimo do PIB francês. Sem a chave,
    nada.
- **Conferência** (`crises_by_cause`, ignorada, 1925–1950, com `clause_tests` e
  `blockade_grievance`): as mesmas seis crises, com e sem a chave (a Alemanha e o Sarre; a China
  com a Mongólia, o Tibete e três vezes o Japão por Kwantung). Não há nenhuma quebra nem agravo em
  25 anos.
- **Dependência anotada:** as causas nascem de quebras e o agravo de bloqueios. Sem guerra e sem
  acordos novos no jogo natural, nenhum dos dois aparece. A regra pesa quando houver guerra com
  bloqueio, quando o jogador quebrar um acordo e quando a IA quebrar acordos (FN16).

## Entrar na guerra em curso (FN11, chave `ai_join_war`, desligada)

Decisão do dono em 2026-12-03 ("recomendadas"): a conta da IA4 aplicada a uma guerra em curso,
com o ganho pelo que o país reivindica do lado que perde. É a entrada oportunista: a Itália em
junho de 1940, a URSS em agosto de 1945. Código em `war::join`; os limiares são os da IA13
(`data/diplomacy/shadow.ron`).
- **Quem pesa:** cada mês, cada país sem jogador, fora de qualquer guerra, com forças e com o custo
  delas já medido.
- **A conta, por guerra:**
  - **o lado que ganha:** o de maior poder de combate agora; o país só entra nele;
  - **o ganho:** a participação da IA13 contra um membro do lado que perde (reivindicação, terra
    de 1925, minoria), de `stake_min` em diante, vezes `value_weight`;
  - **a razão:** o lado que ganha com o país (o poder dele pelo alcance) sobre o lado que perde,
    de `power_ratio` (1,5) em diante;
  - **o custo:** o da IA13, as forças de um ano sobre o PIB vezes `war_years` sobre a razão;
  - **sem quebra:** não entra contra quem tem a promessa de não agressão dele.
- **A escolha:** a guerra de maior ganho menos custo; entra pela `third::join`, mobilizado.
- **Precisa de `war`.** Desligada, só os acordos chamam terceiros.
- **Teste** (`tests/ai_join_war.rs`): numa guerra da URSS contra a Polônia aberta em janeiro de
  1925, com a chave, a Alemanha (pelo Corredor) e a Lituânia (por Vilna) entram do lado
  soviético até abril. Sem a chave, ninguém entra. Lidas em fevereiro, as razões são 2,28 e 1,97,
  os custos 34 e 36 por mil, e o ganho 200 nos dois casos.
- **Conferência** (`wars_with_entries`, ignorada, 1925–1950, com `ai_crisis` e as forças de
  1925): a única guerra é a da China contra o Japão, de 1942, e ninguém entra nela, com ou sem a
  chave.
- **Dependências anotadas:**
  - **o que ganha na paz:** a paz é a exigência da guerra. A parte de quem entrou espera a paz
    entre coalizões (FN9);
  - **o lado que perde:** é lido pelo poder de combate agora, não pelo andamento da guerra (as
    frentes, o apoio). Na Itália de 1940, quem perdia era quem recuava.

## Mobilizar na crise (FN12, chave `crisis_mobilise`, desligada)

Decisão do dono em 2026-12-03 ("recomendadas"): a IA mobiliza quando a crise escala e a razão de
forças fica perto do limiar. Código em `shadow::mobilise`, chamado pela `AiCrisis`; valor em
`data/diplomacy/shadow.ron`, `mobilise_at`.
- **A regra:** cada mês, numa crise esperando resposta ou recusada, as duas partes sem jogador
  mobilizam enquanto o poder alcançável de quem exige (o mesmo da declaração na IA13) é ao menos
  `mobilise_at` (900, VALOR DE PROJETO) por mil de `war_ratio`, isto é, 1,8 contra os 2,0 da
  declaração. Um país sem jogador mobilizado, em paz, que nenhuma crise segura, desmobiliza. Fora
  desta regra, só a guerra mobiliza um país sem jogador, e a guerra que acaba já desmobiliza.
  Precisa de `ai_crisis`. Nada novo no save: o `mobilized` é a memória.
- **Teste** (`tests/crisis_mobilise.rs`):
  - `who_mobilises_and_who_stands_down`: quem mobiliza, quem desmobiliza, o jogador nunca, e o
    país em guerra fica mobilizado;
  - `germany_mobilises_while_the_saar_waits`: com o jogador no Sarre, a Alemanha exige o Sarre em
    1925, e a crise dura 8 semanas até a guerra. Com a chave, a Alemanha fica mobilizada 4 delas
    (a regra é mensal); sem ela, nenhuma.
- **Dependência anotada:** entre dois países sem jogador a crise não dura. O alvo responde na
  semana (W3), e a recusa é decidida no mês seguinte. Na conferência de 20 anos
  (`crises_with_mobilisation`, ignorada, com `war,crisis,forces,ai_crisis`), nenhuma crise ficou
  aberta de uma semana para a outra, com ou sem a chave. A regra pesa quando o jogador é uma das
  partes, e pesará quando a resposta da IA tiver prazo.
- **O aviso ao jogador (IU3, decisão do dono em 2026-12-03):** no painel Acompanhamento, acima
  das seções, "{rival} mobilizou na crise" quando o outro lado de uma crise do jogador está
  mobilizado e o jogador não (`crisis_view::CrisisLine::rival_mobilized`; a assinatura da crise
  passa a ler quem está mobilizado). O clique, ou Z + M, abre a decisão das forças nas Agendas já
  pedida, à espera da confirmação (a mesma de antes, com o ponto de restauração). Sem forças nem
  reserva, o aviso diz que não há reserva e não abre nada. Vale para qualquer rival mobilizado,
  com a FN12 ou com a guerra de outra crise. Sem a chave `crisis`, nada muda. Teste
  `rival_mobilized_layout`; prints 423 (o aviso) e 424 (a decisão pedida). Sem comando novo: o
  `Mobilize` já existia.

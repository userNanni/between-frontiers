# Refinamento final da interface

Lista do que fica para a rodada final de refinamento de UI que o dono pediu em 2026-11-19, depois
do jogo completo. Só polimento: o que é defeito de verdade não espera a rodada e vai para o thread
de interface na hora. Cada item diz a tela, o que se vê e uma sugestão; a solução se decide na
rodada, junto do que o dono apontar jogando.

## Princípios

Decisão do dono de 2026-12-22, para a interface inteira.

- **P1, um painel por ação.** Dois painéis que fazem a mesma coisa confundem. O segundo lugar vira
  link para o primeiro, com resumo só quando faz sentido, de preferência na dica. Informação também
  não se repete entre painéis.
- **P2, o mapa é a exceção, e é desejada.** Toda ação que escolhe território ou guia algo no mapa
  pode ser feita também no mapa. O painel tem "escolher no mapa": a pessoa clica no estado, na zona,
  no país ou na frente e volta com a escolha feita. Exemplos: construir pelo menu geral ou clicando
  no estado; aplicar decisões com o botão direito em cima do estado.

## Rodada final (UI1, de 2026-12-22)

O dono decidiu começar a rodada já, em paralelo com a calibração. A lista foi conferida na `main`
`3692bb07` e jogando o pacote com a Itália, no padrão (1280 × 720, até março de 1929) e no `rd1`
(1920 × 1080, até julho de 1927). Cada lote é um PR só de tela.

| Lote | O que entra | Estado |
|---|---|---|
| 1. Uso | O que cobre, corta ou abre no lugar errado; alarme que se contradiz; texto de desenvolvimento | Feito |
| 1b. Palavras e números | Do julgamento externo da interface: frases sem jargão, botão que diz o que faz, saldo à vista em 720 linhas, nome fixo ao rolar, taxa positiva que nunca vira zero | Feito |
| 2. Janela Guerra | Apoio em tabela, movimento em linhas, ocupação e guarnição em tabela, prontidão em barra, suprimento em linha curta; UD1 | Feito |
| 2b. Textos de Forças | Frases do julgamento externo, munição entregue e disponível, total mobilizável, tipos sem fabricante juntos | Feito |
| Modo caneta | Desenhar por cima do mapa: mover, caneta, marca-texto, seta, texto, borracha e laser | Feito |
| Escolher no mapa (P2) | Inventário das ações que pedem estado, país, zona ou frente; um modo de escolha único; botão direito no estado; UD5 | Feito |
| 3a. Agendas com guerra | Grupo "Guerra" no alto (UD4), saída na linha do acordo (UD3), crise e guerra no Acompanhamento, textos do movimento por voto e de "Mobilizar" | Feito |
| 3b. Decisões de guerra | Terra arrasada, reassentamento, objetivo da frente, cláusula recíproca, artigos e datas | Feito |
| 4. Orçamento, Moeda, Forças, Economia | Colunas desiguais, economia de guerra por par em tabela, parágrafos em rótulo e valor, aviso do dia 1º, busca por nome em Estados; UD2 | Aberto |
| 5. Gráficos e dicas | Eixo e anos (#779), confiança como série e medidores | Feito |
| 6. Texto nos dois idiomas | Plurais que faltavam ("1 ogivas", "1 private works"), "pp" no inglês dos gráficos; `laws-effects-inert` conferido na tabela de efeitos: segue verdade. O resto entrou no #757 | Feito |

**Do julgamento externo, para os próximos lotes:**

- Feito no lote 4: Prédios diz o que é o "+85", Métodos compara lado a lado em tabela e Estados tem busca por nome.
- Gráfico de otimismo e pessimismo (pedido do dono, para o jogador avançado): em Moeda e dívida, junto
  da seção Confiança, recolhido por padrão, sem painel novo. A linha do humor com o zero no meio e,
  abaixo, o preço da ação sobre o valor, no mesmo eixo de tempo; crises marcadas; ao passar o mouse, o
  que mais pesou no mês (notícia, imitação, outros países); opção de comparar com outro país. Só começa
  quando a regra do humor e a da bolsa estiverem na `main`; a calibração guarda as séries (#679).
- Lote à parte: os nomes da França e da Itália aparecem mais nas possessões africanas do que em casa
  e confundem a escolha do país.
- Cor, letra e moldura: não mexer até o dono decidir o estilo.

**Modo caneta (como ficou):**

- Entra pelo botão ao lado do modo de mapa ou pela tecla P; sai com Esc. O botão fica ali porque o
  painel da data já ocupa, em 1280, toda a largura que os números do país deixam.
- No modo, V, P, M, A, T, E e K são as ferramentas; fora dele nada muda. As duas camadas de teclas
  têm conflitos separados no editor de atalhos. O A deixa de mover o mapa no modo: ficam as setas, a
  roda e o arrastar com o botão direito ou do meio.
- Os desenhos ficam nos pontos do mapa e acompanham a câmera; a espessura e a letra acompanham o zoom
  entre um mínimo e um máximo. Duram até serem apagados ou a campanha ser fechada; carregar outro ponto
  da mesma campanha os mantém. Não vão para o save nem para a simulação.
- Com uma janela aberta sobre o mapa, ou desenhando uma frente, o modo espera.

**Depois da calibração:** textos e cores que dependem dos limiares do apoio, faixa morta da
confiança, capital, capital externo e falta de braços (EW1).

**Na etapa de simplificação:** ver "Candidatos a simplificação".

**Decisões do dono (2026-12-22):**

- **UD1:** a postura se dá só na aba Frentes, por frente, com "aplicar a todas". A aba Guerra mostra
  a postura e leva até lá. Frentes ganha lugar para a frente que ainda vai abrir e para a guerra sem
  frente.
- **UD2:** a fila de obras e a lei de migração saem do Orçamento; ficam os atalhos. Feito: os
  pesos das obras estão na aba Obras e a lei de migração, na aba Leis, em "Circulação interna".
- **UD3:** a saída de um acordo fica só na linha do acordo.
- **UD4:** grupo "Guerra" no alto das Agendas, só com guerra.
- **UD5 (feito):** a zona da força-tarefa se escolhe pelos botões e no mapa, com a zona destacada.

### O que pede a simulação

Guardado desde o save 110 em `GameWorld::records` (decisão SV1; `docs/saves.pt-BR.md`, "Registros
para a tela"). Falta a tela ler.

| O que o save guarda | O que destrava na tela |
|---|---|
| Guerras encerradas: datas, como acabou, estados ocupados no fim | A aba Guerra mostra as guerras passadas também depois de carregar um save |
| O aviso de denúncia de um acordo: quem avisou, quando e o ano em que acaba | A linha do acordo diz quem pediu a saída e quanto falta para ela valer |
| Os termos de cada dívida entre governos antes de cada revisão | O histórico lista todas as revisões, não só a última |
| Quem chegou no mês só por causa das vagas, por estado | A dica da migração separa o que a falta de gente puxou |
| O capital que saiu, o retorno pedido em casa e o melhor de fora, e o que faltou de mão de obra ou de teto | A tela de capital diz por que o fundo não investiu fora |
| A parte do lucro estrangeiro que ficou no país, no ano e no anterior | O painel do capital estrangeiro mostra o que não saiu |
| De quem veio o contágio e os três níveis da confiança por mês | A curva dos níveis e a causa do mês |
| O tamanho dos exércitos em cada janeiro | A curva das forças |
| O mês em que cada agenda passou a valer | O aviso não depende de a partida estar aberta naquele dia |
| O que um governo pagou a outro, por tipo e ano | Tributo, pagamento de acordo e ocupação em linhas separadas |

## Guerra: janela e decisões das Agendas

Passada de leitura de 2026-11-28 na `main` `18123431`, com as telas do reassentamento do #417. O
caso: a Polônia atacando a Tchecoslováquia de março a dezembro de 1925 (a receita de
`shots_anti_war`), com as regras `anti_war`, `scorched_earth` e `fronts` ligadas. As telas foram
lidas pausadas e rodando, em pt-BR 1600 × 900 e en 1280 × 720. Os prints de referência são o 330
(apoio e queda), o 327 (terra arrasada), o 410 (frentes) e os 340 a 342 (reassentamento).

### Feito no lote 2

Conferido jogando a guerra da Itália contra o Reino dos Sérvios, Croatas e Eslovenos (`rd1`, 1929).
As listas abaixo, até "Agendas, lista de decisões", ficam como registro do que motivou o lote.

- **Apoio:** dois cartões iguais, o do jogador com a borda realçada. Motivos (com pontos e medida),
  grupos e movimento em tabela; os motivos abaixo de meio ponto somem. Um bloco só de alerta.
- **Foi para a dica:** o que significam os traços da barra; o que o voto e a censura fazem com o ritmo;
  a rota inteira e o gargalo do suprimento; os números da prontidão; a regra da população sob o
  inimigo enquanto não há ninguém sob ele.
- **Saiu por repetir:** o total da ocupação em frase (virou a linha "Total" da tabela), o curso da frente
  em frase (virou a medida do motivo), a "postura" escrita no botão da frente.
- **Postura (UD1):** só na aba Frentes, contra cada inimigo (vale também para a frente que ainda vai
  abrir) e por frente. A aba Guerra mostra e leva até lá. Sem a regra `fronts`, que não tem a aba, os
  botões continuam na aba Guerra. Com uma frente tratada à parte, a linha do inimigo diz a ordem geral
  e quantas frentes atacam.
- **Zero no plural:** "1 divisão (0 homens)" aparecia sem nenhuma divisão; 25 frases corrigidas.
- **Busca de país:** achava só com acento e cortava a lista em 40 países.
- **Nome do acordo assinado em jogo:** aparecia a chave crua (`agreement-0`).

**Visto na mesma partida, para os próximos lotes:**

- "Nova frente contra" só oferece inimigo com fronteira de terra. Continua assim: a frente nova se
  desenha no mapa, na linha contra esse inimigo.
- **Feito.** "Selecione no mapa o país de quem exigir" aparecia com a janela das Agendas cobrindo o
  mapa. "Escolher no mapa" tira a janela da frente, e "Exigir este estado…", no botão direito, abre a
  exigência já preenchida.
- "Fora do emprego assalariado" (nome do indicador nos movimentos) descreve a conta com a chave
  `own_plot_is_work` desligada. Se ela for ligada, o camponês com roça sai da conta e a rua entra: o
  nome do indicador nos movimentos tem de mudar junto; o da Confiança continua certo.
- A cor do valor do apoio não mudou: depende dos limiares, que são da calibração.

### Feito no lote 3b

- **Terra arrasada:** o que é igual em todas as regiões vai numa linha, e a coluna some; a regra se
  lê uma vez, ao lado do botão.
- **Reassentamento:** o parágrafo ficou com o que é e o preço, os números da regra foram para uma
  linha de rótulos, e a confirmação abre logo abaixo do estado escolhido. "p.p." nos dois lugares.
- **Objetivo da frente:** o botão abre a lista dos estados inimigos vizinhos. A tecla continua
  passando ao seguinte.
- **Cláusula recíproca** nos dois lados da proposta, com o aviso; "1 ano" no singular.
- **Artigo e número** nos avisos de crise ("A Itália exige", "Os Estados Unidos exigem") e data por
  extenso no fim de uma cláusula.

### Feito no lote 3a

- **Grupo "Guerra" (UD4):** no alto das Agendas, só com uma guerra em curso: as guerras, a terra
  arrasada e o reassentamento. O grupo de baixo passou a se chamar "Crises e chamados".
- **Saída de acordo (UD3):** aparece só na linha do acordo encerrado, com as cláusulas quebradas na
  dica; a lista de quebras não a repete. A seção de saídas ficou para os pactos entre outros países.
- **Acompanhamento:** avisa da exigência a responder, da nossa exigência recusada que espera decisão,
  do chamado de um aliado e de cada guerra. O clique abre a decisão ou a janela Guerra.
- **Movimento por voto:** diz quem exige e os limites de 50 %.
- **"Mobilizar"** avisa quando não há reservista em casa; o botão continua.

### Apoio à guerra (o quadro do print 330)

É o que mais pesa. Cada lado tem de oito a onze parágrafos de texto corrido em duas colunas. Na
tela de 1280 a coluna do jogador passa da altura da janela antes do fim.

- **Termos zerados repetidos.** "Por trás dos termos: mortos desta guerra, 0,0 por mil
  habitantes · necessidades básicas perdidas, 0,0 % · povo sob o inimigo, 0,0 %". Na coluna do
  inimigo, "mobilizados 0,0 % do povo · greve 0,0 % · motim 0,0 %". Sugestão: só os termos
  diferentes de zero; com todos em zero, a linha some.
- **Os termos em fila de texto.** "causa da guerra +40 · mortos −19 · guerra longa −2" e "por
  trás dos termos" ficam em linhas separadas, longe um do outro. Sugestão: uma tabela curta (termo,
  pontos, medida por trás), ou barras divergentes em torno do alvo, com a medida na dica.
- **Os grupos de interesse em frase.** "Trabalhadores 30 % (peso 29 %) · Campesinato 32 % (peso
  22 %) · …" quebra em três linhas sem alinhamento. Sugestão: mini-barras por grupo, com o peso na
  largura ou numa coluna própria.
- **Texto igual nos dois lados.**
  - "Muda devagar: 12 semanas para andar metade do caminho · com voto amplo, o apoio reage mais
    rápido" aparece nas duas colunas.
  - "A censura e a repressão em vigor tiram 5,0 % do crescimento do movimento" também.

  Sugestão: dizer uma vez, abaixo do quadro ou na dica do valor, e deixar na coluna só o que
  difere entre os países.
- **Os limiares ditos três vezes.**
  - na nota amarela "Para você: abaixo de 30 % a IA pediria a paz…";
  - na legenda da barra, abaixo do quadro ("Na barra, o traço claro é a paz…");
  - nos avisos vermelhos da contagem ("Com tantos mobilizados, a queda corre abaixo de 30 %…").

  Sugestão: a legenda vira dica dos traços da barra. A nota amarela fica só quando a contagem
  está perto.
- **Três avisos vermelhos seguidos na queda** (print 330): "Com tantos mobilizados…", "Abaixo da
  paz… cai em 4 semanas" e "Se cair, só o gabinete cai…". Sugestão: um bloco de alerta só, com a
  contagem em destaque ("cai em 4 semanas") e o resto em duas linhas.
- **O movimento contra a guerra numa frase só.** Recrutas, cansaço, mobilizados, greve e motim
  vêm separados por "·". Sugestão: uma linha de rótulo e valor por medida, ou ícones com número,
  como no HUD.
- **As colunas desalinhadas.** O lado do jogador tem moldura e margem interna; o do inimigo não.
  Os títulos ("Polônia (você) 34 %" e "Tchecoslováquia 75 %") ficam em alturas diferentes, e as
  colunas, de alturas diferentes. Sugestão: as duas no mesmo cartão, o do jogador só com a borda
  realçada.
- **Cor do valor.** O apoio do jogador a 34 %, perto da paz (30 %), aparece em verde, a mesma cor
  dos 75 % do inimigo. Sugestão: a cor pela distância aos limiares.

### Janela Guerra, aba Guerra

- **Linhas esticadas (feito).** Os pares de rótulo e valor têm largura máxima de leitura (440).
- **Linhas vazias (feito).** Com nada ocupado, uma linha só diz isso.
- **Nota de desenvolvimento na Frota (feito).** O texto saiu da tela.
- **O cartão da frente (feito).** Com a frente parada, "Frente parada nesta semana"; os números dos
  dois lados ficam numa tabela "Nós / Eles".
- **Número cru de regra (feito).** A geração do exército tem barra de progresso.
- **Segmentos em até seis linhas de texto cada (feito).** Viraram uma tabela, com uma linha por
  segmento: poder, baixas, avanço, homens por km, entrincheiramento, suprimento e o que foi tomado.
  Os termos do poder, o passo do avanço, a linha cheia e a rota ficam na dica de cada número.

### Agendas, lista de decisões

- **Botão da guerra com todos os nomes (feito no lote 1).** O texto já quebrava na largura da
  coluna desde o #422, mas com aliados virava um botão de várias linhas. Agora diz o líder de cada
  lado e quantos mais ("Polônia e mais 2"); os nomes todos ficam na dica.
- **Decisões de guerra sem grupo próprio.** Terra arrasada, reassentamento, embargo e "Exigir de
  outro país" ficam soltos na mesma lista que "Libertar território". Com uma guerra colonial e
  uma guerra comum ao mesmo tempo, são de cinco a sete botões. Sugestão: um subtítulo "Guerra"
  dentro de Decisões, com as decisões por guerra debaixo da linha "Em guerra: …".

### Frentes (prints 410 a 413)

- **Botões demais por frente (feito: menu "⋯").** Cada frente tem cinco botões em linha, e em 1280 quebram em duas.
  Sugestão, que muda botão de lugar e pede decisão do dono: "Desenhar no mapa" e "Editar os
  estados" num só botão com menu, e "Apagar a frente…" num "⋯".
- **Duas posturas, uma por aba (feito: com `fronts`, a aba Guerra só a lê e leva a Frentes).**
  - A aba Guerra tem "Postura: Segurar | Atacar" por inimigo (`SetPosture`).
  - A aba Frentes tem a postura por frente (`SetFrontPosture`).

  Com a regra `fronts` ligada, as duas aparecem juntas e podem discordar: no caso da passada, a
  aba Guerra mostrava "Atacar" e as frentes, "manter".
- **Objetivo de outro inimigo (print 416, feito).** A frente contra a Polônia também encosta na
  Romênia e luta com as duas, então a lista do objetivo continua com a Bucovina: agora depois dos
  estados da Polônia e com o país na linha, "Bucovina (Romênia)".

### Suprimento pela rota (prints 400 e 401, FN1 e FN1b)

- **Texto corrido denso (feito).** O cartão da frente diz a parte que chega ao estado mais mal
  servido, com o resto na dica; nos segmentos, uma coluna com a porcentagem de cada lado.
- **A lista do transporte do exército (feito)** vem logo depois das frentes.

### Pausado e rodando

Rodando com a janela aberta (dez semanas), nada pulou de lugar. Os números mudam sem reflow, e a
rolagem fica onde estava.

### Proposta recebida da IA (FN15, print 426)

- **A não agressão não tem valor na conta.** A tela diz que a mesa ainda não põe preço nela. O valor
  (a mão livre contra o maior inimigo) é mudança na simulação.

### Pactos deixados por outros países (FN16, prints 436 e 437)

- **A saída que toca o país aparecia duas vezes** na tela de acordos. Feito: a saída
  fica só em Encerrados, e Quebras diz numa linha que não há outra.
- **A denúncia com aviso não aparece.** O sim só encurta o prazo do pacto, sem registro de quem
  denunciou; o pacto segue em Em vigor com o prazo novo. Os pactos de 1925 não têm aviso. O save
  110 guarda quem e quando (`records.notices`); falta a tela.

### Capital estrangeiro e freio (print 244)

- **O uso do teto no mês não fica guardado.** O espaço que cada país ainda tem no mês
  (`absorb` em `econ/monthly.rs`) é local à função, e o `held` só vai para diagnóstico. A tela
  compara o investimento direto que entrou no último ano cheio com o teto anual
  (PIB × `MAX_INFLOW_BRAKED`), uma aproximação do mesmo número. Para mostrar o mês, o sim
  precisaria guardar o espaço usado por país; não acrescentei campo nesta rodada.
- **Quem barrou o fundo do jogador** (falta de mão de obra, teto do país, retorno abaixo do de
  casa) também não fica no estado. Seria a dica mais útil para quem quer investir fora.
- **Lista de fábricas estrangeiras por estado e por dono.** A tela mostra só o total, o número
  de donos e o maior deles. Um painel por estado (no mapa) ou por tipo de fábrica fica para o
  refinamento.
- **O dividendo que fica no país (`capital_local_payout`) aparece só como ligado ou
  desligado**, sem o valor que ficou. O `PaymentsView` não separa essa parte das remessas.

### Regras sem tela desde o #570 (inventário da rodada 2, D1 a D4)

- **`claim_held`, `own_input_fix`, `seed_state_budget` e `seed_state_split` ficam sem linha
  na tela.** Mudam a conta por dentro: a reivindicação da IA só pesa enquanto o alvo ainda
  segura o estado; o insumo que o próprio método produz não trava a troca; a semente do
  Estado parte do orçamento e das cotas da semana 1. O jogador não decide nada sobre isso, e
  o efeito já aparece nos números de sempre (crise, métodos, bens). Se o refinamento quiser
  explicar, cabe uma dica na regra da crise (para `claim_held`) e outra no texto da aba de
  métodos (para `own_input_fix`).
- **A preferência da separação (D3, print 248) aparece só nos 8 maiores parceiros.** Um par
  separado que comercia pouco não chega à lista, e a linha some com ele. A aba Comércio do
  Governo (tarifa por parceiro) não mostra a preferência.
- **A dívida que a colônia leva (D3)** sai numa linha só para as três saídas (independência,
  domínio e revolta), porque a conta é a mesma. O valor é o do mês, e a dívida muda até a
  resposta.

### Trilho histórico nas Agendas (H2, print 249)

- **Tela mínima.** As entradas do país do jogador aparecem no fim da lista das Agendas, em texto:
  o estado da entrada e cada marco com o dia em que veio na partida, ao lado da data histórica.
- **Resolvido (`screens/history.rs`).** Cada entrada tem uma linha do tempo: os marcos da história
  acima, os da partida abaixo, hoje e a janela. Cada marco diz quantos meses veio antes ou depois,
  ou quantos meses de atraso já tem, com as duas datas embaixo. "Condições", recolhida, mostra o
  que abre a entrada e o que a fecha incompleta, com o valor de hoje ao lado do limiar e o mês em
  que ela fecha se nada mudar. O marco que ainda não veio diz o que falta. As explicações longas
  foram para "Como funciona", recolhida.
- **Só o país do jogador.** As entradas dos outros países (as da onda 1 são de GER, ITA, JAP, SOV,
  USA, GBR, FRA e CHN) não aparecem; o painel do país, no mapa, seria o lugar delas.
- **Achado de dado, não de tela.** No print, a Itália em junho de 1928 tem a entrada aberta e
  nenhum dos 4 marcos (sindicatos de Estado, censura, polícia política e lista única), que na
  história vieram de 1925 a 1928. O H2 só mede, e o empurrão vem com o H3.

### Pressão da história nas Agendas (H3, print 250)

- **Tela mínima.** No topo do trilho histórico aparecem os movimentos que as entradas abertas
  empurram, com o fator sobre a margem. O termo "História" já aparece nas forças de cada
  movimento (#545).
- **Resolvido.** Cada movimento diz de qual entrada vem o empurrão, e cada entrada aberta mostra a
  proximidade das condições e o fator da janela, separados (`history_pressure::sources`). Uma linha
  avisa que movimento sem margem não ganha nada.
- **Achado do print (medido).** Na Alemanha, a entrada da ascensão revisionista abre em
  jan/1928, mas a condição (desemprego de 15 %) falha desde nov/1928. Com isso, a entrada fecha
  sem completar em mai/1932, antes da crise que, na história, levou ao marco de 1933.

### Casus belli na exigência (H4, print 251)

- **Tela mínima.** O rascunho de exigência mostra se há casus belli contra o alvo e de onde ele
  vem (quebra de acordo, reivindicação ou marco de guerra de uma entrada histórica). Sem casus
  belli, mostra o custo (reputação geral sobre o PIB e rancor) e o rancor que os outros já têm
  contra o jogador.
- **Resolvido:** o rascunho nomeia cada casus belli: os estados reivindicados e o ano em que a
  reivindicação acaba, ou o marco de guerra, a entrada e o mês em que ela fecha. O painel do país
  do jogador lista contra quem ele tem casus belli, e o de outro país mostra o que vale contra ele.
  Os termos `pretext` e `rivalry` têm nome nas relações.
- **Rancor por país.** A simulação guarda um número por país (o rancor de todos os outros contra
  ele, `CasusBelliState::grudge`), não um por par. O painel mostra esse número em cada país; por
  par, só com mudança de regra.
- **Corrigido junto:** o rascunho dizia sempre "Sem motivo reconhecido", mesmo com uma causa.
  Agora lê a fonte do dia, como a exigência feita.

### Pressão popular por guerra nas Agendas (H5, print 252)

- **Tela mínima.** No Trilho histórico, uma seção lista os pares que a pressão popular empurra
  para a guerra: um marco de guerra que ainda não veio, numa entrada aberta. Cada linha traz
  quanto a IA soma ao valor de exigir do alvo (IA13) e ao ganho de entrar numa guerra contra ele
  (FN11). Os pares do jogador vêm primeiro: contra ele ("contra você") e dele ("seu povo cobra;
  a decisão é sua"). A seção aparece mesmo quando o país do jogador não tem entrada própria, e só
  com a IA que pesa a pressão ligada (`ai_crisis` ou `ai_join_war`).
- **Print com dado escrito no teste.** O `data/` ainda não tem marco de guerra com fonte. O print
  roda numa cópia em que o marco da entrada japonesa de 1925 (`peace_preservation`) aponta para
  a China. Refazer o print quando o dado tiver o primeiro marco real.
- **Resolvido:** cada par traz o nome da entrada e do marco que dão a pressão.
- **Resolvido:** a pressão aparece no painel do país que cobra, no do alvo e no rascunho de
  exigência, junto do casus belli da H4. O Acompanhamento avisa quando ela começa contra o
  jogador e a cada 10 pontos que cresce; o aviso fica doze meses e abre o Trilho histórico.

### Agendas das potências nas Agendas (H6, print 253)

- **Tela mínima.** No Trilho histórico, depois das entradas do país, vêm as oito agendas da
  onda 1. Cada uma mostra o nome e o resumo do `data/history/agendas.ron` no idioma da tela, se
  vale agora, o peso, os alvos e se soma ao rearmamento. Primeiro vem a do país do jogador
  ("pesa só na IA; a decisão é sua"), depois as que miram o jogador, depois as outras. A seção
  aparece sem a `history_entries`, desde que alguma decisão da IA pese as agendas
  (`ai_crisis`, `ai_join_war`, `ai_alliance` ou `ai_mobilise`).
- **Resolvido:** a agenda que não vale lista as condições que faltam, com o valor de hoje ao lado
  do limiar (a parte importada do bem, na `Dependence`). As agendas que não são do país do jogador
  nem o miram ficam recolhidas em "Outras potências", e os personagens de fora, em "De outros
  países".
- **Resolvido:** a agenda aparece no painel do país dono e no do alvo, e o Acompanhamento avisa
  por doze meses quando uma contra o jogador passa a valer. O save guarda o mês em que a agenda
  passou a valer desde a versão 110 (`records.agendas`); a tela ainda não lê: ao carregar uma
  partida, as que já valem não geram aviso.
- **Falta:** o peso na mesma escala das outras parcelas da decisão da IA: hoje é "+ 20 %" sobre o
  valor, sem dizer o que o valor sem a agenda seria.

### Personagens nas Agendas (H7, print 254)

- **Tela mínima.** No Trilho histórico, depois das agendas, vêm os personagens do
  `data/history/characters.ron`, primeiro os do país do jogador. Cada um mostra o papel
  (agitador de um movimento ou chefe de governo) e o estado na partida: no cargo desde, apareceu
  em, ainda não apareceu na janela, não apareceu, ou morreu em tal dia com a idade, ao lado da
  data da história. Também mostra o começo do cargo na história. O item do Wikidata fica na dica
  do nome. A seção avisa que os personagens ainda não mudam nada.
- O Acompanhamento avisa quem surgiu ou morreu nos últimos doze meses, em qualquer país, e o clique
  abre o Trilho histórico. Quem já governava em 1925 só vira aviso se morrer, e quem morre antes de
  aparecer não vira. O aviso sai na virada do mês, quando a tela relê o trilho: quem aparece
  no dia 8 é notícia no dia 1º seguinte.
- **Falta:**
  - retrato e uma linha de biografia;
  - o chefe de governo à vista na barra do topo (hoje só na dica da legitimidade; no painel do país
    ele já aparece, com a data do cargo e o efeito na dica);
  - para a rodada final, a decidir com o dono: a linha do chefe no painel do país deve levar às
    Agendas? Hoje ela só mostra a dica; a ficha está no Trilho histórico (tecla J);
  - quando as regras que o personagem move entrarem (o termo do agitador em `leader_push`, o
    líder de grupo na postura, as variantes de `Enactor`), mostrar o efeito dele ao lado do
    estado.

### Efeitos dos personagens (H7b, print 255)

- **Tela mínima.** Cada personagem do Trilho histórico ganha a linha "Efeito". Ela diz o que ele
  muda e se o efeito vale agora (vivo e no posto), ainda não vale, ou acabou com a morte:
  - o agitador lidera o movimento e soma 30 % da margem de uma causa que vale;
  - o líder de grupo move o apoio do grupo às leis dele em 15 % de uma unidade de postura;
  - o chefe de governo no cargo soma 5 % à legitimidade.
  O agitador que lidera traz também a pressão do movimento hoje e quanto ela seria sem ele, ou o
  aviso de que ele não soma nada quando a causa não vale. Na barra do topo, a dica do cartão da
  legitimidade dá as parcelas que somam: o chefe de governo, pelo nome, e os monumentos concluídos.
  Quem apareceu no mês só entra na conta no dia 1º seguinte, e a ficha do agitador diz isso.
  No histórico de leis, a lei que um movimento liderado venceu diz "liderado por" e o nome.
- **Falta:**
  - o dado ainda não tem líder de grupo: o print mostra só agitador e chefe de governo.

### Regra de partida pressão histórica (H8, print 256)

- **Tela mínima.** O Trilho histórico abre com a regra de partida. Ligada, diz que H2 a H7 estão
  juntas e que só assim o século tende a seguir a história, desviando com a partida. Sem ela,
  lista as partes da H2 a H7 ligadas soltas e avisa que não há promessa de resultado histórico.
- **Nova campanha.** O formulário oferece as duas opções, com o que a escolhida promete. Começa no
  que os arquivos do jogo dizem. Em "Avançado" (recolhido) ficam as chaves ligadas pelo nome.
- **Onde fica a escolha.** No `campaign.ron` (`SaveMeta::historical_pressure`), só na criação; o
  save do motor não muda. Todo caminho que abre a campanha passa por `saves::game_data`, que carrega
  os dados já com a regra. A campanha antiga, sem o campo, segue os arquivos do jogo.
- **Desligada na campanha e ligada no arquivo.** Sai a regra e o que ela junta. Uma chave da H2 à H7
  ligada pelo próprio nome (`data/rules.ron`, `BF_PROFILE` ou `BF_RULES`) continua ligada, e o
  formulário diz quais são.
- **Campanha salva.** O painel à direita mostra a regra com que ela começou, ou "regra dos arquivos
  do jogo" nas antigas.
- **Falta:**
  - os testes do desvio (`tests/deviation.rs`) como explicação no jogo: "o que mudaria se…"
    com o termo que explica a direção.

### A primeira paz espera e a paz segura o par (2a e 3, prints 257 e 258)

- **Tela mínima.**
  - Com `peace_ask_wait`, o lado da IA na janela Guerra diz que ainda não propôs a paz e a
    data a partir da qual a primeira proposta pode vir, se o lado dela é o que propõe (o declarado).
  - Antes, a linha "Propôs a paz há N semanas" aparecia sem proposta nenhuma, porque com a
    chave o contador começa em zero com a guerra.
  - Com `crisis_after_peace`, cada acordo assinado na mesa (em vigor) diz que a IA do outro
    lado não abre crise contra o jogador enquanto ele vale e por 5 anos depois do fim. Os
    encerrados dizem até quando a paz ainda segura o par, e a linha sai no mês seguinte.
- **Falta:**
  - o botão de paz do jogador não espera, porque a regra só segura o pedido automático do lado
    declarado. Se o refinamento quiser simetria, é regra, não tela.
- **Chaves sem escolha na nova partida.** A regra de partida (H8) já se escolhe ao criar a campanha
  (veja a seção da H8); as demais chaves só aparecem, em "Avançado".
### Exército de paz pela turma e reposição (1a e 3b, print 259)

- **Tela mínima.**
  - Com `peace_army_by_class`, o resumo da aba Forças diz quantos homens em terra na metrópole
    a lei em vigor pede, o tamanho de hoje, a turma por ano e os meses de serviço.
  - Sob "Homens em serviço", uma linha separa o total: terra na metrópole (a mesma conta da
    turma), encomendados, colônias, reservistas chamados, marinha e aviação.
  - Diz também o tamanho que o próximo janeiro dá e o de cinco janeiros, este até o que o
    orçamento de hoje paga.
  - No diálogo do serviço nas Agendas, o efeito de mudar os meses vem dos alvos pela turma, em
    vez da escala pelos meses: quanto a meta muda, o custo e o tamanho em cinco janeiros.
    Quando o orçamento de hoje paga menos que esse tamanho, a frase diz quantos homens ele paga e
    dá o tamanho em cinco janeiros como o que seria sem o teto.
  - Com `peace_refill_by_class`, uma linha diz quanto da entrada sobra depois de repor a turma
    que sai. A nota de dissolver diz que o exército volta aos poucos, não num janeiro.
  - Na tela de leis, cada lei do serviço militar diz a meta do exército de terra em paz, e a
    escolhida diz também o tamanho de hoje, o do próximo janeiro e o de cinco janeiros. A conta
    (`by_class_ahead`) repete a regra a cada janeiro, com os homens em idade militar e os meses
    de hoje. Não há número de janeiros até a meta: com a 3b, cada janeiro soma menos que o
    anterior. Quando o orçamento paga menos, uma linha diz quantos homens ele paga.
  - Na aba Forças, um gráfico traz o tamanho de hoje e o de cada um dos cinco janeiros, com a meta
    da lei tracejada. Não aparece quando o próximo janeiro não muda nada ou quando o orçamento o
    segura. O tamanho já corta no que o orçamento paga.
    Falta a curva das colônias: o gráfico só mostra a metrópole.
- **Falta:**
  - os tamanhos dos anos que passaram: o estado não guarda essa série.

### Faixa morta e puxão do contágio (confiança, print 260)

- **Tela mínima.**
  - Com `confidence_deadband`, a seção da confiança na aba do dinheiro ganha uma linha com a
    faixa morta e quanto da perda do mês contou em cada medidor (investidores, bancos, famílias),
    depois de tirar a faixa.
  - Com `contagion_pull`, a dica do contágio diz que o pânico dos outros puxa para o nível deles,
    em vez de somar todo mês.
  - Onde a faixa segurou parte da perda, a linha diz a contada e a bruta ("30 de 80").
  - Sob o contágio do mês, os três que mais puxam no mês seguinte com os níveis de hoje: país a quem
    devemos, país que nos deve ou a média do mundo, com os pontos de cada um.
- **Falta:**
  - de quem veio o puxão do mês que passou: o estado só guarda a soma. A faixa não cabe como marca
    nos medidores: ela é da perda do mês, e eles mostram o nível da confiança.

### Saída pela diferença de retorno e risco pela parte de fora (capital, print 261)

- **Tela mínima.**
  - Com `capital_by_gap`, a seção Capital estrangeiro da aba do dinheiro ganha a linha da saída
    pela diferença de retorno (até 5 % do dinheiro livre por mês, vezes g / (g + h)). A dica do
    freio perde a frase do teto de saída, que não vale mais, e fica só com o teto de entrada.
  - Com `host_share_risk`, uma linha diz quanto retorno ao ano um fundo de fora pede a mais para
    construir no país, pela parte de fora das fábricas daqui.
  - Se o país já tomou fábricas de fora sem pagar, a linha seguinte diz o retorno a mais que isso
    ainda custa e o ano da última vez; a dica diz a parte tomada e em quantos anos o peso cai à
    metade. Aparece com ou sem `host_share_risk`, porque a regra vale nos dois casos.
- **Falta:**
  - quanto saiu no mês pela diferença, e o g e o h do fundo do jogador (hoje não ficam no estado);
  - no mapa ou no estado, onde o fundo do jogador acha o melhor lugar.

### Teto do orçamento e convocação pelo equipamento (OB1 A e B, print 262)

- **Tela mínima.**
  - Com `peace_army_budget`, o resumo da aba Forças diz quantos homens em terra o orçamento paga
    (a parte do PIB, o custo de um homem por ano), quanto custa o exército de hoje, também como parte
    do PIB, o tamanho de hoje e, acima do teto, que cada
    janeiro corta no máximo a parte da turma que a lei chama. Com 1a, a linha da turma mostra o próximo janeiro já sob
    o teto.
  - Com `call_up_by_kit`, uma linha diz para quantos reservistas o depósito tem arma, contra a
    reserva. Quando não dá para todos, outra diz quais bens faltam e para quantos homens dá cada
    um, do mais curto para o mais folgado, e quantos homens a mais (ou a menos) a semana que vem
    equipa: a compra para o depósito, com a entrega do mercado na última semana, menos o desgaste e o
    que as formações com falta tiram dele.
- **Falta:**
  - o teto é lido com os preços e a folha desta semana; o de janeiro pode sair diferente;
  - o ganho por semana do depósito não desconta os reservistas que uma mobilização equipa nem a
    munição da frente (a da frente tem linha própria).

### Falta de braços no estado (EW1, print 263)

- **Tela mínima.**
  - Com `wage_by_scarcity` ou `migration_to_vacancy`, o painel do estado ganha a seção Falta de
    braços: a parte das vagas braçais (trabalhador rural e operário) vazias e a lista de vagas
    vazias por profissão.
  - Com `wage_by_scarcity`: o fator do salário, a parte do salário no valor produzido antes e
    depois dele (do tipo de prédio que paga menos ao que paga mais) e o aviso de que prédio novo
    não tira gente dos outros se pedir profissão com 5 % ou mais de vagas vazias. Traz também o
    salário do estado contra a média do país (`scarcity::relative`), que é o que o investimento e a
    troca de método leem.
  - Com `migration_to_vacancy`: a atração do estado sobre quem migra dentro do país. A de quem vem
    de fora é do território inteiro (metrópole ou colônias) e fica na tela da população, sob as
    taxas, com as vagas braçais vazias e o total delas.
- **Falta:**
  - quantos chegaram ao estado no mês por causa das vagas;
  - uma camada do mapa com as vagas vazias, para achar onde falta gente.

### Depósito contra o teto (D2, print 264)

- **Tela mínima.** Com `depot_cap`, a aba Forças ganha, depois da reserva, uma linha por bem
  militar: o valor no depósito e o do teto, e a munição em semanas de combate. Ao lado, quanto o
  bem ganha ou perde por semana (compra menos desgaste e menos o que falta às formações) e, se sobe,
  em quantas semanas chega ao teto nesse passo; a menos de 1 % dele a linha diz "no teto", porque
  a compra para no teto e o desgaste vem depois. Duas notas dizem o que acontece no teto e com o
  que passa dele.
- Uma linha diz quanto dinheiro os tetos deixam sem gastar por semana e de quanto sobra para o
  depósito (`war::depot_unspent`). É a conta da próxima compra com o orçamento, os preços e o
  depósito de hoje, e as necessidades e encomendas da última semana. A regra não muda.

### Soldados pelo ofício que deixaram (`call_up_from_all`, print 266)

- **Tela mínima.** Com a chave, a aba Forças mostra os homens de farda da metrópole por ofício que
  deixaram, do maior para o menor, com a parte do ofício que está de farda. Os sem ofício anotado (soldados do começo do jogo ou de save
  anterior ao 82) e os das colônias têm linha própria; a soma é o grupo dos soldados do país.
- O registro guarda pessoas com a família; a tela converte em homens (`econ::WORKER_SHARE`).
- O painel do estado, nas colônias também, diz o mesmo dos homens de lá: os quatro ofícios que mais
  deram soldados, o resto numa linha, e a parte de cada ofício do estado que está de farda.
- A aba Forças traz o mesmo quadro para o conjunto das colônias, quando 1 % ou mais dos homens de lá
  tem ofício anotado. A mobilização não chama ninguém nas colônias: só a tropa colonial encomendada
  anota ofício lá.
- **Falta:**
  - uma camada do mapa com a parte dos trabalhadores de farda.

### Soldo, teto da convocação e munição da frente (OB1b, CV1 e MU1, print 267)

- **Tela mínima.** Cada quadro da aba Forças só aparece com a chave ligada e com o que dizer:
  - `conscript_payroll`: o que ganham o conscrito e o reservista convocado, em parte do salário do
    soldado, e quantos são. Um exército só de voluntários não mostra nada;
  - `essential_men`: os homens de farda contra o teto e quantos ficam no trabalho, durante a
    mobilização e enquanto houver convocados. No teto, a tela diz por que a chamada parou;
  - `depot_ammunition`: na guerra, quanto o mercado entrega, por quantas semanas o depósito cobre o
    que falta e o aviso de racionamento. A dica da rota, na janela Guerra, passa a contar o depósito.
    O aviso da janela Guerra tem um botão que abre a aba Forças, e o painel de acompanhamento
    avisa do racionamento logo abaixo das guerras, com o clique para a mesma aba.
- Os números vêm de `conscript_reading`, `call_up_reading` e `ammunition_reading`, com as mesmas
  contas da regra. Na mobilização e na guerra a aba é lida toda semana; em paz, uma vez por mês.
- **Duas contas de semanas.** A linha de munição do depósito contra o teto (D2) conta só as
  formações em pé; a da frente conta também os convocados. Com as duas chaves ligadas os números
  diferem.
- **Falta:**
  - quanto o auxílio às famílias custa por semana ao Tesouro.

### Exército em paz e teto do orçamento: linhas no lugar de parágrafos (print 262)

- **Feito no lote 4.** O exército em paz e o teto do orçamento são linhas de rótulo e valor, com um
  aviso em vermelho quando o próximo janeiro corta.

### Artigo depois da preposição e números do painel do país (print 265)

- **Feito.** O nome de país e de zona de mar leva o artigo depois da preposição ("da Itália", "no
  Mediterrâneo Ocidental", "de Portugal"). A regra está só em `crates/bf-i18n/src/grammar.rs`; as
  mensagens chamam `DE`, `EM`, `A`, `POR` e `ART`, e um teste recusa a preposição solta.
- **Feito.** No painel do país, um número que não cabe na meia coluna ("US$ 1.299 bilhões")
  diminui em vez de invadir a margem.
- **Sobreposição no topo em 960 × 540: não aparece na tela.** Os testes liam o texto do painel do
  país rolado para cima, que não é desenhado, no lugar dos números do topo.
- **Feito.** Em inglês, `ART($country)` põe o "the" ("against the Soviet Union"). Nos dois idiomas,
  `N($weeks, "semana", "semanas")` escreve o número com o nome no singular ou no plural.
- **Feito.** O país como sujeito leva o artigo e o verbo concorda, com `V($country, "recusa",
  "recusam")`: "Os Estados Unidos recusam".

### Orçamento na pasta (print 440)

- **Feito no lote 4.** "Escolas, saúde e pesquisa" cabe na coluna dos nomes; antes a barra da linha
  saía do alinhamento das outras.

### Pagamentos entre governos no Orçamento

- "A outros governos" e "De outros governos" contam juros e principal das dívidas entre governos,
  que correm toda semana. A simulação soma o que se paga em `Budget::interest`; a tela separa, e o
  total da despesa não muda.
- **Falta:**
  - tributo (mensal), pagamento à vista de um acordo (único) e dinheiro de ocupação, dos dois lados,
    de quem paga e de quem recebe. O Orçamento mostra a última semana × 52, e um pagamento desses
    sairia multiplicado. Entram quando a simulação der a soma dos últimos 12 meses (candidato à
    lista da SV1); hoje ela guarda a semana, o ano corrente e o ano fechado, que está nas contas
    externas de Moeda e dívida.

## Candidatos a simplificação

Pedido do dono de 2026-12-03 para a rodada de decisões de diversão: onde o realismo pesa contra o
jogador. Uma linha por item: o que é, por que pesa e a ideia. Nenhuma regra muda por isso agora.

- **O gargalo da rota contra o estado "atendido".** Na Itália contra a Etiópia (print 400), Danakil
  é o gargalo e a frente recebe 42 % do que pede. Na lista do transporte do exército, porém, o
  mesmo estado "atendeu 100 % da demanda". O limite não está no transporte do estado: está na
  parte que o exército pode tomar dele (30 %, `requisition`). O jogador não tem como adivinhar
  isso nem o que fazer. Ideia: dizer o motivo do gargalo em palavras ("o exército só pode tomar
  30 % do frete do estado") e oferecer a alavanca, se ela vier a existir, ou dar à frente um
  suprimento por faixas (bom, apertado, cortado) no lugar de toneladas-quilômetro. **Feito em
  parte (IU1, print 402):** a frase e a alavanca entraram na janela Guerra; as faixas seguem
  candidatas.
- **O alcance dos lançadores em km (FN3).** Com `launcher_range`, cada geração de bombardeiro e
  de míssil tem um alcance em km, e as bases do aliado contam. O jogador só quer saber se o
  arsenal chega ao outro lado. Ideia: no painel de dissuasão, uma linha "chega a Moscou: 40 de
  100 bombardeiros", com o motivo ("falta base a menos de 2.600 km"), sem mapa de raios.
  **Feito (print 433):** a linha por tipo de lançador entrou, com os países das bases; o motivo
  em km segue candidato.
- **O guarda-chuva que lista aliados sem bomba (feito no #525, print 433).** No balanço da crise
  da Polônia, "Sob o guarda-chuva de França, Romênia, Estados Unidos" listava os aliados que
  entrariam pela defesa, armados ou não, e sem artigo. Logo acima, "Quem entraria e por qual
  cláusula" dizia que nenhum acordo chama terceiros. As duas leem a mesma regra
  (`war::third::who_would_join`), em direções opostas: "Quem entraria" é a guerra que o jogador
  declara (a defesa não chama ninguém); o guarda-chuva do N9 é o ataque do outro (a defesa chama).
  Agora a linha diz a direção ("se a União Soviética atacar"), lista só quem tem ogiva, com
  artigo ("dos Estados Unidos"), e os aliados sem bomba vêm numa linha à parte.

- **Frações de navio na baixa de janeiro (print 425, feito).** A entrada das Agendas diz navios e
  aviões inteiros ("Encouraçados 1", ou "menos de 1"), e a fração da conta fica na dica. As idades
  de 1925 foram espalhadas por igual, e as coortes guardam frações de elemento.
- **A IA ergue os monumentos na data da história (MN8).** Com a regra do dinheiro escolhida, num
  estudo de uma partida, 10 dos 14 monumentos que a IA ergueu começaram no primeiro mês da janela.
  O mapa repete a história em vez de surpreender. Ideia: a janela começar alguns anos depois ou
  antes conforme o país vai bem, ou a obra pedir uma razão própria (um governo novo, um aniversário).
- **Um monumento por país de cada vez (MN8).** Nos Estados Unidos, o Monte Rushmore leva quatorze anos e
  segura a Represa Hoover e a Ponte Golden Gate, cujas janelas passam; o Empire State, só autorizado, já
  não espera (MN9). Ideia: contar
  um por estado, como já vale para o jogador, com um teto de gasto no lugar do teto de obras.
- **Fruta tropical como bem próprio (BN2, recusada por ora em 2026-12-24).** Hoje toda fruta é um bem só. Separar a
  banana daria economia de exportação à América Central e às Antilhas, mas pede um bem e uma fazenda novos, lugar na
  cesta e nas fábricas de comida, migração do save, textos, ícones e telas. Rever na rodada de simplificação: vale
  só se deixar esses países mais divertidos de jogar.

## Achados que não são da tela

Apareceram na passada e vão para o thread da guerra ou de interface, sem esperar a rodada:

- **Atacar sem efeito com `fronts` ligada (era a tela; feito, print 403).** Com a regra ligada, a
  guerra da Polônia contra a Tchecoslováquia acaba em 22/09/1925: a Polônia desiste, sem paz
  assinada e sem território. Não é defeito do sim. A aba Guerra seguia mostrando os zeros de uma
  guerra que não existia mais. Agora ela mostra a guerra encerrada: quando foi declarada, quanto
  durou, a data do fim, como terminou (paz e cláusulas, ou quem desistiu) e os estados ocupados no
  fim. O registro fica só na memória do cliente: some ao carregar um save.
- **Histórico de guerras no save.** Guardado desde a versão 110 (`records.wars`: datas, como
  terminou, estados ocupados no fim); falta a aba Guerra ler o registro depois de carregar um save.
- **Desemprego alto em 1925 e caindo com o juro a zero (achado de dado, C1, #534; para o
  equilíbrio).** As séries da confiança (`bf-bench --game --years 10 --confidence-out`, todas as
  chaves desligadas, hash `71d55cda…`) leem o desemprego de `gold::unemployment`, a parte ociosa
  da força de trabalho. Na linha de 1925 (leitura de janeiro de 1926) ele sai 0,440 na Grã-Bretanha
  e 0,439 na França. Os Estados Unidos têm 0,222 e a Alemanha 0,180. De lá ele cai até 1933
  (Grã-Bretanha 0,366, França 0,362, Estados Unidos 0,152, Alemanha 0,110). No mesmo período o
  juro do título e a taxa do banco central vão quase a zero (Estados Unidos: título de 3,59 para
  0,698 e taxa de 2,906 para 0; Grã-Bretanha: título de 5,793 para 1,359 e taxa de 4,87 para 0).
  É o que a confiança (C3) vai ler. Conferir se a medida conta como ociosos os que vivem da
  própria terra, e por que o juro vai a zero sem crise. Arquivo de origem:
  `confidence.json` da rodada da C1 (scratchpad do thread da guerra, pasta `c1m`).

- **Confiança sem queda em 1929–1930 (achado de dado, C3, prints 241 e 242; para o
  equilíbrio).** Estados Unidos com `private_debt,confidence`, em 1º/7/1930:
  - investidores, bancos e famílias estão iguais, em +251 (confiança);
  - a última crise registrada é a de 1921;
  - o contágio do mês é 0 e a fragilidade 2,5 %;
  - o desemprego é 16,8 %, o uso da capacidade 92 % e a taxa do banco central 0,00 %.

  A confiança sobe na calma e não leu nenhuma perda desde 1925. Conferir na calibração da C3 se
  o lucro e o desemprego chegam a cair contra a tendência.
- **Dívida privada pequena (achado de dado, C2, print 240).** Estados Unidos em 1º/1/1927, com
  `private_debt`: estoque de US$ 219 milhões, 0,0 % do PIB na tela (≈ 0,02 %, conta minha),
  contra uma dívida pública de 29 % do PIB. Conferir com a C3 se o empréstimo dos bancos ao fundo
  é tão pequeno assim.
- **Um terço da França de 1925 é de funcionários (achado de dado, print 266; para a
  calibração).** Metrópole em 1º/1/1925, parte de cada ofício entre os civis: funcionários
  (`clerk`) 33,9 %, operários 25,3 %, camponeses 21,6 %, operários qualificados 7,8 %,
  trabalhadores rurais 1,7 %. Terra soma 23,3 %.
  - A convocação não tem viés: com `call_up_from_all`, em agosto, os convocados são 33,9 %
    funcionários, 25,7 % operários e 21,3 % camponeses, a mesma composição.
  - Conferido em `trades-1925.pt-BR.md`: o erro é geral, vem dos bancos, do comércio e da
    produtividade única por país, e o conserto é a decisão OF1.

- **Importação por grupo de bens na Itália (aba Comércio, print 444, julho de 1926, rd1).** A soma
  líquida da última semana × 52 dá US$ 4,7 bilhões de energia, contra US$ 1,7 milhão de bens de
  consumo e US$ 58,7 mil de bens de capital. Pode ser só o líquido, que esconde o que o país compra
  e vende do mesmo grupo, ou falta de comércio desses bens. Fica para a calibração.

## Mapa em máquina sem placa de vídeo

- **Sem as divisas lisas o mapa de perto perde mais que o traço.** O interruptor está em Ajustes
  ("Divisas lisas no mapa visto de perto", ligado por padrão). Desligado, os rios, a lavoura à beira
  deles, as cidades e os marcos não aparecem, porque só se desenham junto do vetor, e a aproximação
  para em 6 pixels por texel. O vale do Nilo fica mais seco do que é: o chão já desconta a lavoura que
  o vetor desenharia. O ganho medido em 2026-12-23, sem placa, 1920 × 1080, câmera em movimento: 95 ms
  por quadro com a imagem, 318 com o vetor. Com placa, mesmo integrada, os dois empatam.

## Cidades e marcos do mapa de perto

- **O Coliseu ainda é quase tão largo quanto Roma.** Ele já encolhe para caber no terreno, mas a
  cidade desenhada é pequena. Pelo mesmo motivo ele fica colado no Tibre, e o Coliseu real fica a cerca
  de 1 km do rio.
- **A lavoura à beira do rio talvez custe de 1 a 3 ms por quadro no Nilo,** com a câmera parada e bem
  perto. A diferença apareceu nas medidas do #800, mas a máquina estava ocupada. Medir de novo com a
  máquina livre antes de mexer.
- **Nenhuma cidade mostra guindastes em 1925.** O cais e os guindastes aparecem quando o estado tem um
  porto em funcionamento, e na abertura os portos estão no nível zero. É um achado de dado visto na tela,
  não um erro do desenho; a causa está sendo estudada na simulação.
- **Amsterdã sem navio.** Ela fica longe do mar no mapa, e o canal que a liga a ele não está desenhado.
- **A Torre Eiffel em 1920 × 1080 talvez custe 1,6 ms a mais por quadro desde o #816,** mesmo com o
  ponteiro fora do mapa. Nas três medidas o ruído, de −6 a +2 ms, passou do limite de 1,5 ms. Medir de
  novo com a máquina livre.

## Anotados antes

Itens ainda abertos da lista mantida desde 2026-11-19:

- **Feito no lote 4. Aba Moeda e dívida com as colunas desequilibradas (C2 e C3).** A confiança saiu
  da coluna do banco central e ocupa a largura inteira, em duas colunas, abaixo das contas.
- **Feito no lote 5. Séries da confiança em gráfico (C1).** Cada linha da leitura mensal tem a curva
  dos meses guardados (até 24); a dica diz o mínimo, o máximo e, com dois anos fechados, o gráfico
  por ano. **Falta:** a curva dos três níveis (investidores, bancos, famílias), que o save guarda
  desde a versão 110 (`records.levels`).
- **Seguro de depósitos como escolha (C3a).** Com `banking_law`, a lei entra na tela de leis,
  grupo Bancos, na categoria Economia, e o jogador a muda como as outras. A tela do dinheiro
  mostra o estado (sim/não), com o link "Ver a lei do seguro" embaixo. Sem o seguro, a linha seguinte dá o apoio ao
  movimento pela garantia, e a dica diz em que nível da confiança das famílias ele cresce. A descrição do movimento
  falava em falta de trabalho; agora fala do medo pelos bancos, que é a causa na regra. **Falta** o custo da
  garantia, quando a regra tiver um (hoje não tem).
- **Feito no lote 5. Os medidores da confiança.** A barra sai do zero e tem marcas onde a palavra
  muda. O pânico é o limite da regra (`run_at`, −600, onde os bancos quebram e a corrida abre), e não
  mais −500; o medo é qualquer nível abaixo de zero. As marcas de +200 e +600 seguem sendo escolha da
  tela: a regra não tem limite acima de zero.

- **Feito no lote 5. Gráficos das dicas:** valores redondos à esquerda e anos embaixo, na barra do
  topo, no painel do país e no preço dos bens (`screens/year_chart.rs`).
- **Feito no #757.** As leis são fichas de papel; o Acompanhamento tem números e títulos
  datilografados; uma seta no fim da folha indica que a página continua.
- **Feito. Zonas comerciais no mapa (print 513).** O brilho dourado tem legenda no pé do painel de modos do mapa, no
  modo Político (print 514), enquanto o relevo de perto estiver ligado e houver comércio na simulação. A dica do mouse
  cita os bens que a zona vende para fora e compra de fora.
- **Feito: P1 no programa nuclear e na Guerra.** O teste da arma e o fim do programa ficam só na aba
  Forças; a entrada das Agendas diz onde e o botão dela abre a aba já no programa. Na Guerra, o nome
  do estado ocupado abre o painel dele, e a geração do exército leva à aba Forças.
- **Lista das pastas do governo na aba Orçamento.** Não há aba "Visão geral": a lista só diz quem decide em cada
  pasta e abre a página dela. Rever na rodada final se o lugar é esse.
- **Feito. Pressão no alto do rascunho de exigência.** A pressão popular pela guerra vem logo abaixo do nome do
  alvo, antes das cláusulas: não depende do que se pede, e a lista de estados a deixava abaixo da dobra.
- **Feito. Link com cara de link.** O que leva a outra tela, aba ou lugar no mapa usa `bf_ui_kit::link` (cor de
  destaque e sublinhado); o que age onde está segue botão. Vale para "Abrir Obras", "Abrir Leis", "Abrir as forças",
  "Ver no mapa" e os outros que eram botão fantasma. O botão de voltar das Agendas continua como estava.
- **Feito. A folha da pesquisa abaixo dos números do país.** Ela começa onde as outras janelas começam. Em tela
  baixa (menos de 520 de altura para a folha, como em 960 × 540) segue no lugar antigo, para a árvore caber.
- **Feito em parte. Meia folha em branco no Orçamento.** A lista das pastas e "Em outras abas" passaram para a coluna da
  esquerda, abaixo da receita e da despesa. Com as pastas ligadas, só a linha da Pasta das Obras leva a Obras;
  "Abrir Obras" fica para quando a lista das pastas não aparece.
  **Falta:** a coluna das alavancas ainda é a mais longa; no fim da rolagem, em tela baixa, a da esquerda acaba antes.
- **Nível de mobilização (`mobilization_levels`).** A escolha fica na aba Forças, e a entrada das Agendas só aponta para
  ela. A tabela compara o poder em terra de cada nível com o do exército em serviço (`war::levels::power_at`, a mesma
  conta com que a IA escolhe o nível), e a tela diz quando a folga da regra segura todos em armas (até um décimo acima
  do nível). **Falta:** o custo por ano é uma estimativa da tela (homens do nível como infantaria equipada, sem a
  munição de combate), e o número certo pede um valor vindo da simulação.
- **Desemprego de país com colônias.** O número só aparece no fim da aba Moeda, como "Fora do emprego assalariado", e
  soma os camponeses das colônias (no Reino Unido, 41,0 % em outubro de 1931). **Falta:** um número só da metrópole,
  em lugar que se ache, como a barra do topo.
- **Obras de país com colônias.** O Acompanhamento e a aba Obras juntam a metrópole e as colônias ("Moradia urbana em
  59 estados"). **Falta:** o filtro que a aba Economia já tem.
- **Feito. A lente pinta por cima dos objetos da mesa.** A cor das zonas, as rotas do comércio e a luz das zonas a
  escolher ficam no papel do mapa: os objetos da mesa são desenhados depois das lentes (`MapView::paint_table`, chamado
  em `screens/game.rs`), e a caneta e o painel da rota ficam por cima deles.
- **Feito. Painel da rota no pé da tela.** Na lente do mar, o painel da rota fica ao lado da barra da caneta e dos
  painéis do HUD; sem largura ao lado deles, sobe para cima do que está no caminho, à direita, fora do meio do mapa
  (`hud::at_foot`, a mesma conta da barra da caneta). Com o mapa inteiro à vista ele continua sobre a mesa, como os
  outros painéis do HUD (prints 511, 515 e 516). Em 960×540 e 1024×768, com o painel de
  modos aberto e a caneta ligada, não há lugar livre, e ele fica sobre os outros.

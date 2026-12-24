# Crise e guerra

Como os países se armam em paz, como uma crise começa e escala, quem cede, quem entra e quanto a
guerra custa. O detalhe está em [`war.pt-BR.md`](../../war.pt-BR.md).

A ideia em uma frase: **a guerra é ganha ou perdida na economia.** Uma força é gente (tirada da
pirâmide e do trabalho), equipamento (que a economia fabrica) e treino; mantê-la custa bens toda
semana, e os bens têm de chegar à frente. A batalha não tem sorteio: o resultado sai com a conta
termo a termo.

## Em paz

### O exército tem o tamanho real de 1925 e acompanha a lei

- **Decisão:** os soldados são o efetivo real de 1925, tirados da força de trabalho. Em paz, o
  exército segue a parcela de 1925 sobre os homens em idade de serviço, escalada pela lei de
  conscrição.
- **O que o autor pensou:** recomendação do thread da guerra que a coordenação seguiu e relatou ao
  autor, que não objetou.
- **Como o jogo funciona por causa disso:** um soldado não trabalha; quem é desmobilizado volta à
  profissão. Se o jogador muda a lei de serviço militar, o exército muda no janeiro seguinte, e a
  população que cresce leva o exército junto.
- **Como é na vida real:** o tamanho do exército em paz muda devagar, por lei e por orçamento.
- **Estado:** em revisão (#115).
- **Onde está o detalhe:** "Forças em paz" em `war.pt-BR.md` no #115; regras trocáveis em
  `data/military/peace.ron`.

### O orçamento militar tem teto, e a sobra moderniza o equipamento

- **Decisão:** o teto do orçamento militar segue a lei. O efetivo paga primeiro o consumo e a
  reposição; a sobra moderniza o equipamento, uma parcela do efetivo por vez, para a geração
  seguinte ligada à árvore tecnológica.
- **O que o autor pensou:** decisão da coordenação, relatada ao autor sem objeção. Motivo: na vida
  real o gasto militar acompanha a renda, e o equipamento troca de geração.
- **Como o jogo funciona por causa disso:** sem modernização, o exército ficava com o equipamento
  de 1925 e o gasto militar caía a quase nada do PIB ao longo do século. Com ela, o caça de 1925 e
  o de 2025 são o mesmo tipo em gerações diferentes, e a geração nova chega aos poucos, comprada à
  indústria.
- **Como é na vida real:** cada geração de equipamento custa mais, e o gasto militar em paz fica de
  2 a 5 % do PIB nas potências (a faixa citada em `war.pt-BR.md`).
- **Estado:** em revisão (#115). A sobra passa uma parcela do efetivo por semana à geração
  seguinte (o efetivo inteiro em 10 anos, valor de desenho), quando o país faz a tecnologia ou
  pode comprá-la fora; o que ainda sobra vai para a reserva de guerra, em depósito, de onde os
  reservistas chamados e a geração nova tiram o equipamento antes de qualquer compra. O teto inteiro é gasto, como antes: na rodada de 101 anos o PIB e a dívida ficam dentro
  do ruído da `main`. A aba "Forças" mostra uma linha por geração.
- **Onde está o detalhe:** [`war.pt-BR.md`, "Tipos e gerações"](../../war.pt-BR.md#tipos-e-gerações)
  e "Forças em paz" (compras do Estado).

### Mobilizar é gradual e decisão de Agendas

- **Decisão:** a reserva se apresenta aos poucos, semana a semana, e sai do trabalho enquanto
  durar. Mobilizar e desmobilizar são decisões em dois passos, com ponto de restauração.
- **O que o autor pensou:** os princípios de [gradual como na vida real](../principios.md#gradual-como-na-vida-real-mas-não-tanto-assim)
  e de [decisão rara fora do fluxo comum](../principios.md#decisão-rara-fica-fora-do-fluxo-comum).
- **Como o jogo funciona por causa disso:** o reservista chega com treino parcial e sem
  equipamento, que é comprado aos poucos. A Suíça, sem exército permanente, tem meio milhão de
  homens em um mês.
- **Estado:** em revisão (#115); a aba "Forças" do governo (tecla T) vem no mesmo PR.
- **Onde está o detalhe:** [`war.pt-BR.md`, "Gente: quem pode ser mobilizado"](../../war.pt-BR.md#gente-quem-pode-ser-mobilizado).

## A crise

### Não há declaração seca: a guerra nasce de uma exigência recusada

- **Decisão:** a crise anda em degraus: exigência, prazo, resposta (aceitar, recusar ou deixar
  vencer), e quem exigiu decide entre declarar ou recuar. Exigir e declarar são decisões raras em
  Agendas, com dois passos e ponto de restauração. A exigência é feita de cláusulas do catálogo dos
  tratados; aceita, ela executa como tratado.
- **O que o autor pensou:** o autor aceitou exigência mesmo sem motivo, registrada para a
  reputação, e o prazo padrão de 4 semanas (W1 e W2).
- **Como o jogo funciona por causa disso:** a crise vira uma entrada do diário com o prazo em
  barra, a exigência e a parcela do país que ela leva, a resposta esperada da IA com seus termos, e
  quem entraria e por qual cláusula.
- **Como é na vida real:** a escalada anda por gestos públicos (nota, ultimato, mobilização,
  declaração). O prazo do ultimato foi de 48 horas (Áustria à Sérvia, 1914) a meses (Sudetos,
  1938); no jogo vira semanas, porque a mobilização, que é o que pesa, já leva semanas.
- **Estado:** desenhado e decidido (fatia B da fase 5, ramo `feat/war-crisis`, ainda sem PR).
- **Onde está o detalhe:** "Crise e declaração" em `war.pt-BR.md`, que entra com a fatia B;
  [`war.pt-BR.md`, "Como começa e como acaba"](../../war.pt-BR.md#como-começa-e-como-acaba).

### A IA cede à força, mas nunca cede a existência

- **Decisão:** como alvo, a IA pesa a força contra o que se pede. Uma exigência periférica cede a
  partir de três vezes a força em terra de quem exige. A razão exigida sobe com a parcela do país
  que a exigência leva. Uma exigência existencial (anexação total, fim do Estado, a capital, a
  maior parte da gente ou do território) nunca é cedida, qualquer que seja a razão.
- **O que o autor pensou:** "Com três vezes a força, cede: é basicamente o que diz Sun Tzu. Mas,
  diante da possível perda da nação, não se cede; uma anexação total não é cedida. A Crimeia em 2014
  faz sentido nessa lógica, e a primeira guerra árabe-israelense também tem de fazer."
- **Como o jogo funciona por causa disso:** um vizinho muito mais forte que exige uma província
  periférica leva sem guerra; o mesmo vizinho que exige o país inteiro ouve não e tem de lutar. A
  tela mostra a razão de força, a parcela pedida e a curva.
- **Como é na vida real:** a Crimeia em 2014, parcela pequena e periférica diante de força muito
  maior, foi cedida sem guerra; Israel em 1948, diante de uma ameaça existencial, recusou contra
  força maior. Os dois são testes de jogo.
- **Estado:** decidido (W3); desenhado no ramo `feat/war-crisis`. A IA da fatia B só responde: não
  exige nem declara; isso é da fase 6.
- **Onde está o detalhe:** "Crise e declaração" em `war.pt-BR.md`, com a fatia B.

### Quem entra, e por qual cláusula

- **Decisão:** na declaração, entra quem as cláusulas obrigam: quem tem defesa com o atacado, ou
  ofensiva com quem declarou. Quem tem neutralidade com um lado não entra contra ele; a consulta dá
  aviso sem obrigar. Quem é chamado escolhe honrar ou trair, e trair custa caro.
- **O que o autor pensou:** "O aliado entra somente quando as cláusulas preverem isso." "Quebrar o
  tratado é possível, mas tem um preço muito alto."
- **Como o jogo funciona por causa disso:** o jogador chamado recebe uma entrada com prazo e duas
  saídas, honrar ou não honrar, com o preço à vista. Na fatia B a IA honra sempre; a escolha da IA é
  da fase 6. A página [Alianças](aliancas.md) traz os nomes e os casos.
- **Estado:** decidido (W4); desenhado. O valor de cada termo do preço ainda não está fixado.
- **Onde está o detalhe:** [Alianças](aliancas.md#o-aliado-só-entra-quando-a-cláusula-prevê).

### A IA honra a chamada pela conta, e a taxa histórica só confere (IA4)

- **Decisão:** um país sem jogador chamado à guerra por um acordo honra quando o preço de trair (o
  valor da cláusula) cobre o custo de entrar (a guerra pelas suas forças, pelo poder inimigo sobre
  o do próprio lado, pela sua prontidão). A taxa de cerca de 75 % de alianças honradas mede a regra
  e não a fixa.
- **O que o autor pensou:** escolheu a recomendada ("o que eu não citar faça o recomendado").
- **Como o jogo funciona por causa disso:** o aliado pequeno diante de uma potência muito maior
  fica de fora e paga a quebra (reputação de segurança, causa, boa vontade); o aliado forte ou
  diante de um agressor fraco entra. O jogador decide a própria chamada, como antes.
- **Como é na vida real:** Leeds, Long e Mitchell (2000): cerca de 75 % das alianças honradas
  quando a cláusula chama; a Itália de 1939 ficou de fora pelo despreparo.
- **Estado:** decidido (2026-11-28); regra `ai_honour`, desligada.
- **Onde está o detalhe:** [`ai.pt-BR.md`, "Honrar a chamada pela conta"](../../ai.pt-BR.md#honrar-a-chamada-pela-conta-ia4-atrás-de-ai_honour-desligada).

### O gasto militar da IA segue a ameaça na paz e o apoio na guerra (IA5)

- **Decisão:** um país sem jogador fixa os bens militares como parcela do PIB: a manutenção das
  forças, mais uma parte que cresce com a ameaça na paz (devagar, com teto) e com o apoio à guerra
  na guerra. A meta vira as alavancas do orçamento que o jogador usa, e o dinheiro sai pelas regras
  de dívida e de banco central de sempre.
- **O que o autor pensou:** escolheu a recomendada ("o que eu não citar faça o recomendado").
- **Como o jogo funciona por causa disso:** na paz o gasto militar cai para perto da manutenção
  das forças, onde ninguém ameaça; sobe meio ponto por ano quando a ameaça cresce e cai rápido
  quando ela passa. Na guerra sobe até 2 pontos por mês e o déficit pode ir a 10 % do PIB. O painel
  do país mostra a meta, o piso e o que a segura.
- **Como é na vida real:** o gasto em paz acompanha a ameaça percebida: subiu nos anos 1930 e na
  Guerra Fria e caiu depois de 1991; as economias de guerra de 1943 gastavam perto de metade do
  PIB.
- **Estado:** decidido (2026-11-28); regra `ai_budget`, desligada.
- **Onde está o detalhe:** [`ai.pt-BR.md`, "Orçamento militar pela ameaça"](../../ai.pt-BR.md#orçamento-militar-pela-ameaça-ia5-atrás-de-ai_budget-desligada).

### O empurrão histórico age só na decisão de atacar

- **Decisão:** quando o trilho histórico chega a um marco de guerra, ele abre um casus belli e põe
  pressão popular na IA. Nunca mexe no resultado militar.
- **O que o autor pensou:** decisão do autor de 2026-11-16 sobre o trilho histórico.
- **Como o jogo funciona por causa disso:** o jogador que controla o país recebe só o casus belli,
  sem multa por não usar. Frentes, logística e paz seguem as mesmas regras para todos.
- **Estado:** desenhado (fase 7).
- **Onde está o detalhe:** [`history-rails.pt-BR.md`, "Casus belli e pressão popular"](../../history-rails.pt-BR.md#casus-belli-e-pressão-popular-o-empurrão-na-guerra).

## A guerra

### A guerra em terra primeiro

- **Decisão:** a guerra no tick começa só em terra; mar e ar vêm na fatia seguinte (G1).
- **O que o autor pensou:** "A terrestre é a mais importante, mar e ar podem vir depois."
- **Como o jogo funciona por causa disso:** na primeira fatia, a frente, o combate, a ocupação e a
  paz são de terra; o termo "ar" do combate fica neutro até a fatia C2.
- **Estado:** decidido (2026-11-18); desenhado.
- **Onde está o detalhe:** [`war.pt-BR.md`, "A guerra no tick"](../../war.pt-BR.md#a-guerra-no-tick-fatia-c-desenho).

### Objetivo e postura por frente, aberto a mais comando depois

- **Decisão:** o jogador dá a cada frente um objetivo e uma postura (atacar, manter, recuar); as
  formações se repartem pela regra aberta (G2).
- **O que o autor pensou:** "Em segundo momento podemos ir pensando em táticas melhores."
- **Como o jogo funciona por causa disso:** o comando é curto e a conta da repartição fica à vista;
  o desenho deixa lugar para formações por frente, eixo e reserva numa fatia depois.
- **Estado:** decidido (2026-11-18); desenhado.
- **Onde está o detalhe:** [`war.pt-BR.md`, "A guerra no tick"](../../war.pt-BR.md#a-guerra-no-tick-fatia-c-desenho).

### O jogador desenha as frentes e manda as divisões uma a uma (FR1 a FR11)

- **Decisão:**
  - FR1, alternativa: o jogador desenha as frentes no mapa.
  - FR2, alternativa: manda as formações uma a uma.
  - FR7: a formação é uma divisão, de 10 a 20 mil homens.
  - FR8, alternativa: o trecho da linha que o jogador não cobre com frente fica vazio, e o
    inimigo entra se atacar.
  - FR9: a frente segue a linha sozinha.
  - FR10: o trânsito leva semanas pela distância por trem.
  - FR11: a divisão nova vai para a reserva.
  - FR3 a FR6, recomendadas: objetivo por frente, reserva que reforça onde se perde terreno,
    semanas de trânsito, e a IA na regra de hoje.
- **O que o autor pensou:** escolheu o comando fino nas frentes e nas formações, sabendo que é uma
  refatoração grande; nas outras, "o que eu não citar faça o recomendado".
- **Como o jogo funciona por causa disso:**
  - Ao começar a guerra, o jogo cria uma frente por inimigo, cobrindo tudo, com todas as divisões
    nelas; o jogador redesenha a partir daí.
  - O vazio só nasce de um ato do jogador, com confirmação e aviso em vermelho com os km
    descobertos.
  - Uma divisão sem frente não luta; o reforço automático é só da reserva.
  - A tela deixa selecionar várias divisões de uma vez e mandá-las juntas.
  - A IA não desenha.
- **Como é na vida real:** a divisão era a unidade que o comando movia (10 a 20 mil homens em
  1925); a brecha na linha deixa o inimigo passar. As semanas por trem, a parte da reserva e o
  peso do objetivo são valores de desenho.
- **Estado:** decidido (2026-11-28). No jogo, regra `fronts` desligada: a regra no PR #394, a
  tela no PR #405. Na janela Guerra, a aba "Frentes" abre nas frentes postas no começo da guerra,
  com postura, objetivo, homens por km e divisões. "Desenhar no mapa" recolhe a janela numa faixa,
  o mapa acende só a linha e o clique põe ou tira o estado; "Concluir" volta à aba, onde a frente
  se salva; "Editar os estados" faz o mesmo numa lista, pelo teclado. As divisões se escolhem por clique, intervalo, arrasto, tipo
  ou frente, e "Mandar para" diz as semanas de trem antes do clique. Todo ato que deixa linha sem
  frente pede o segundo passo, com os km em vermelho. Vale no clique, mesmo pausado.
- **Onde está o detalhe:** [`war.pt-BR.md`, "Frentes desenhadas"](../../war.pt-BR.md#frentes-desenhadas-e-divisões-uma-a-uma-atrás-de-fronts-desligada).

### O ocupado paga ao ocupante, com devastação e guarnição

- **Decisão:** o território ocupado produz e paga ao ocupante, numa parcela estudada na vida real;
  o combate devasta o estado por onde passa; o ocupante paga guarnição para manter o controle, e a
  guarnição curta tem consequência (G3).
- **O que o autor pensou:** estudar a França ocupada (custos de ocupação, requisições, trabalho
  forçado, queda de produção); destruição de capital, infraestrutura e gente; custo de polícia
  militar em homens e dinheiro.
- **Como o jogo funciona por causa disso:** ocupar rende, mas menos do que parece e cada vez mais
  caro: a parcela sobe com o tempo até perto de um terço do PIB (o caso francês de 1943), cai com a
  guarnição curta e com a resistência, e o território devastado produz menos até a fila de obras
  reconstruir.
- **Como é na vida real:** Milward (1970) e Occhino, Oosterlinck e White (2008) para a França;
  Harrison (1998) para a devastação; Quinlivan (1995) para a guarnição por mil habitantes.
- **Estado:** decidido (2026-11-18); regra proposta, a confirmar antes de codar.
- **Onde está o detalhe:** [`war.pt-BR.md`, "Ocupação"](../../war.pt-BR.md#ocupação-o-que-se-extrai-a-devastação-e-a-guarnição-g3-o-dono-decidiu-o1o3-na-recomendada-2026-11-18).

### Quem desiste é o apoio à guerra, não a exaustão

- **Decisão:** a paz e a rendição são decididas pelo apoio à guerra de cada país, feito dos grupos
  de interesse; a exaustão material fica como insumo e como limite físico (G4). A IA pede paz
  quando perde o apoio (G5).
- **O que o autor pensou:** "um país pode estar exausto e ainda batalhar, ou pode nem ter cansado e
  desistir; a medida é apoio de guerra, como a Alemanha na Primeira Guerra e os Estados Unidos no
  Vietnã."
- **Como o jogo funciona por causa disso:** o apoio parte alto para quem foi atacado e mais baixo
  para quem atacou sem causa; cai com o logaritmo das baixas, a duração, a fome e a alta de preços,
  o território ocupado e as derrotas; sobe com as vitórias. Censura atrasa a queda mas faz crescer
  o movimento de mudança de regime. A tela da guerra mostra o apoio termo a termo e grupo a grupo.
- **Como é na vida real:** Mueller (1973) e Gartner e Segura (1998) para as baixas; Offer (1989)
  para a fome alemã de 1916–18; Gelpi, Feaver e Reifler (2009) para a expectativa de vitória;
  Reiter e Stam (2002) para o regime.
- **Estado:** decidido (2026-11-18); regra proposta, a confirmar antes de codar.
- **Onde está o detalhe:** [`war.pt-BR.md`, "Apoio à guerra"](../../war.pt-BR.md#apoio-à-guerra-g4-o-dono-decidiu-a1a3-na-recomendada-2026-11-18).

### Terra arrasada: o jogador manda queimar o que vai perder (TE1 a TE5)

- **Decisão:** o jogador pode dar e retirar a ordem de terra arrasada contra um inimigo, nas
  Agendas, em dois passos e com ponto de restauração.
  - TE1: queima na semana em que a região passa ao outro lado, mais quanto mais tempo ela esteve
    em luta.
  - TE2: queimam primeiro a indústria militar e a pesada, a energia e as minas.
  - TE3: evacuar fábricas em vez de destruir fica para uma fatia depois.
  - TE4: a ordem vale também para a terra que o país ocupa e perde.
  - TE5: nesta fatia não há preço político; o custo é a terra devastada que volta.
- **O que o autor pensou:** escolheu as recomendadas ("o que eu não citar faça o recomendado").
- **Como o jogo funciona por causa disso:** a região que cai com a ordem dada perde até metade
  dos níveis de edifício, na ordem de TE2, pela parcela das semanas em luta; quem a toma recebe
  terra devastada, e o dono, se a reconquistar, também. A IA ainda não dá a ordem.
- **Como é na vida real:** a União Soviética destruiu e evacuou ao recuar em 1941, sem plano
  prévio (Harrison, 1992); a Alemanha arrasou ao recuar em 1943. Nenhuma fonte dá a parcela que um
  recuo destrói: o teto e as semanas são valores de desenho.
- **Estado:** decidido (2026-11-28); regra `scorched_earth`, desligada (#360).
- **Onde está o detalhe:** [`war.pt-BR.md`, "Terra arrasada"](../../war.pt-BR.md#terra-arrasada-atrás-de-scorched_earth-desligada).

### O cansaço da guerra vira movimento: greve e motim (AW1 a AW6)

- **Decisão:** um movimento contra a guerra cresce em cada país em guerra.
  - AW1: entram os que fabricam as armas e os que lutam.
  - AW2: cresce toda semana de guerra e cai devagar na paz.
  - AW3: pesa na legitimidade, para parte da indústria de guerra (greve) e tira parte do fogo do
    exército (motim), sem tirar ninguém da população nem da frente.
  - AW4: não faz lei nem força a paz por si; mobilizado o bastante, faz a contagem para a queda do
    governo correr já abaixo do limiar de paz.
  - AW5: o que sobrou de uma guerra diminui o apoio inicial da seguinte.
  - AW6: censura e repressão freiam o crescimento.
- **O que o autor pensou:** escolheu as recomendadas ("o que eu não citar faça o recomendado").
- **Como o jogo funciona por causa disso:** a guerra longa cansa por dentro, antes da derrota: as
  fábricas de munição param em parte, os soldados recusam o ataque, e o governo cai mais cedo. O
  jogador responde com a paz, ou com censura e repressão, que freiam o movimento e custam o que
  essas leis custam em paz.
- **Como é na vida real:** a greve de janeiro de 1918 em Berlim, nas fábricas de munição e metal
  (cerca de 400 mil operários); os motins franceses de 1917, em 49 das 113 divisões de infantaria
  (Pedroncini, 1967). Os ritmos e as parcelas são valores de desenho.
- **Estado:** decidido (2026-11-28); regra `anti_war`, desligada (#362).
- **Onde está o detalhe:** [`war.pt-BR.md`, "Movimento contra a guerra"](../../war.pt-BR.md#movimento-contra-a-guerra-atrás-de-anti_war-desligada).

### A revolta colonial é guerra, e a colônia vencida é reconquistada

- **Decisão:** a revolta é a proclamação do país novo seguida de guerra com a metrópole; se a
  colônia perde, a metrópole reconquista o território (G6, e I3 opção A das fronteiras).
- **O que o autor pensou:** a revolta não ganha regra simplificada antes da guerra; ela nasce na
  fatia C.
- **Como o jogo funciona por causa disso:**
  - Na revolta, a metrópole fica com os estados que a guarnição segura: primeiro os portos, a
    2 homens por mil habitantes. O resto proclama.
  - A metrópole luta na colônia só com a guarnição e com os homens que desembarca, 1.000 por
    porto por semana, até a metade do seu exército. Uma colônia alcançável por terra não tem teto.
  - O país novo luta com irregulares: 20‰ dos homens em idade de serviço, vezes o seu apoio à
    guerra, recrutados aos poucos e freados pelas armas.
  - Se a metrópole desiste, entrega o que ainda segura e reconhece o país novo. Se a colônia
    perde, a união a devolve à condição de colônia, e o movimento recomeça em metade da marca.
- **Decidido pelo dono (2026-11-19, todas na recomendação):**
  - GC1: as formações coloniais passam ao país novo pela mobilização;
  - GC2: o país novo começa com 800 de apoio;
  - GC3: metade das armas no nascimento;
  - GC5: o movimento após a reconquista é dado, 500‰ da marca.
- **A duração pesa pelo empenho (G8, decidida, fator 3):** a guerra longa desgasta conforme a
  parcela do exército de terra empenhada. Uma expedição distante de profissionais pesa pouco; a
  guerra total pesa inteira. Detalhe em [`war.pt-BR.md`, G8](../../war.pt-BR.md).
- **A ocupação conta pelo avanço (G9, decidida, opção (b)):**
  - A população de um estado conta como sob o inimigo na proporção do avanço inimigo sobre a
    profundidade do estado, antes de ele trocar de dono.
  - O limiar continua 500‰ com a capital tomada.
  - Na medida, a queda do governo vem mais cedo: a Alemanha contra a Polônia cai na semana 9, e
    não na 12. A Argélia não muda.
  - A tela de ocupação mostra o valor proporcional.
- **Estado:** decidido (2026-11-18 e 2026-11-19); no #241, atrás de `war`.
- **Onde está o detalhe:** [`war.pt-BR.md`, "Guerra colonial"](../../war.pt-BR.md#guerra-colonial-i3-opção-a-g6) e
  [`borders.pt-BR.md`, seção 11](../../borders.pt-BR.md).

### Objetivo por frente, e a doutrina como estado do exército

- **Decisão:** o jogador dá objetivo à frente (toda a fronteira contínua com um inimigo); os
  segmentos só lutam. A geração da doutrina (2ª ou 3ª, na leitura de William Lind) é estado do
  exército, com causa, e muda como a frente se reparte e avança.
- **O que o autor pensou:** o autor pediu a leitura de Lind sobre as gerações da guerra: a 2ª
  marcada pela conquista de território e pelo avanço e recuo, a 3ª pela ação independente das
  frações, com foco nos centros de gravidade.
- **Como o jogo funciona por causa disso:** um exército de 2ª geração ganha por atrito, segmento a
  segmento; um de 3ª concentra no ponto fraco rumo ao centro de gravidade. Sem rádio ou sem
  combustível, a 3ª degrada para a 2ª.
- **Estado:** no tick com a guerra ligada (#230). A geração lê cinco coisas: a cultura de comando,
  o treino, o equipamento novo, a motorização e a experiência recente.
- **Onde está o detalhe:** [`war.pt-BR.md`, "Doutrina"](../../war.pt-BR.md#doutrina-as-gerações-da-guerra)
  e ["Decisões do dono"](../../war.pt-BR.md#decisões-do-dono).

### A cultura de comando vem da tradição de cada país e muda devagar (G7)

- **Decisão:** cada país começa em 1925 com a parcela dos oficiais formados para agir pela intenção,
  segundo a tradição registrada nas fontes. Essa parcela muda uma turma de oficiais por ano. Uma
  derrota abre a reforma e acelera a mudança; a troca de regime desgasta o comando.
- **O que o autor pensou:** o regime não serve de atalho para a cultura de comando: a Alemanha de
  1939 contradiz esse atalho. O dono escolheu a opção (a) em 2026-11-19.
- **Como o jogo funciona por causa disso:** um país sem tradição registrada parte da metade da
  alfabetização da metrópole. Pesquisar a guerra blindada passa a doutrina às escolas, e o treino
  a espalha.
- **Como é na vida real:** a *Auftragstaktik* prussiana e alemã, e a França de 1940, presa à batalha
  metódica.
- **Estado:** decidido (2026-11-19); no #230.
- **Onde está o detalhe:** [`war.pt-BR.md`, "Cultura de comando"](../../war.pt-BR.md).

### Tipos com gerações, em poucos tipos

- **Decisão:** um tipo de unidade é um papel que atravessa o século; a tecnologia cria geração do
  mesmo tipo, não tipo novo. 33 tipos em quatro domínios (terra, mar, ar, estratégico).
- **O que o autor pensou:** recomendação aceita (decisão 5 da guerra).
- **Como o jogo funciona por causa disso:** em qualquer década o jogador lida com no máximo uns 20
  tipos, porque as gerações substituem umas às outras e os tipos tardios chegam quando os antigos
  saem de uso.
- **Estado:** catálogo no jogo, fora do tick (#64); `data/military/units.ron`.
- **Onde está o detalhe:** [`war.pt-BR.md`, "Tipos e gerações"](../../war.pt-BR.md#tipos-e-gerações).

### A conta da guerra sempre à vista

- **Decisão:** mortos e inválidos por idade na pirâmide, civis também, e uma conta da guerra com
  gente, bens, dinheiro e dívida, produção perdida e preços. A exaustão cresce com as semanas mesmo
  sem derrota.
- **O que o autor pensou:** o autor pediu a decisão com o capítulo II de *A Arte da Guerra*: o
  exército custa todo dia, e nenhum país ganhou com guerra prolongada.
- **Como o jogo funciona por causa disso:** a guerra longa dói também em quem está ganhando. A paz
  é negociada pelas exigências da crise, quando o valor de continuar fica abaixo do oferecido; não
  há pontuação de guerra.
- **Como é na vida real:** Sun Tzu, cap. II (trad. Giles, 1910, domínio público); a pirâmide
  francesa depois de 1914–18 é o teste contrafactual previsto.
- **Estado:** desenhado; funções da conta fora do tick (#64).
- **Onde está o detalhe:** [`war.pt-BR.md`, "A conta da guerra"](../../war.pt-BR.md#a-conta-da-guerra).

### Arma nuclear: estoque e dissuasão primeiro, uso por último

- **Decisão:** estoque e dissuasão entram na fase 5, medidos como segundo golpe; o uso, numa fatia
  própria no fim. A dissuasão age na escada de crise (que degrau cada lado pode subir), não no
  combate.
- **O que o autor pensou:** o autor concordou e pediu que a dissuasão se apoiasse nos trabalhos
  sobre a diplomacia dos mísseis (Wohlstetter, Brodie, Schelling, Kahn).
- **Estado:** o balanço de dissuasão está no jogo (#246, só leitura) e o programa no PR do
  programa nuclear. O degrau na crise e o uso vêm depois.
- **Onde está o detalhe:** [`war.pt-BR.md`, "Arma nuclear"](../../war.pt-BR.md#arma-nuclear-dissuasão-medida).

### A bomba se faz com programa, e a posse só conta inteira depois do teste (N1 a N9)

- **Decisão (dono, 2026-11-19, todas na recomendação):**
  - **N1:** o programa nuclear é decisão explícita, com parcela do PIB e anos.
  - **N2:** as armas são imitadas mais devagar, e a partilha entre aliados vem por cláusula.
  - **N3:** sem teste, o arsenal conta a metade para os outros.
  - **N4:** contra quem coage de um lado só, o alvo cede mais fácil no periférico, e nunca no
    existencial.
  - **N5:** a retaliação é proporcional, no mesmo degrau.
  - **N6:** quem usa não perde apoio interno direto.
  - **N7:** o tabu é um estoque que cresce com os anos sem uso e cai a cada uso.
  - **N8:** a precipitação tira produtividade da terra e da saúde por anos, numa fatia depois do
    uso.
  - **N9:** o guarda-chuva vem do aliado com cláusula de defesa.
  - **N10 (decidida em seguida, opção (a), simétrica):** na exigência periférica, a vantagem
    nuclear de um lado só (o que o segundo golpe entrega sobre o dano inaceitável do outro) soma à
    razão de força de quem exige, e a do alvo é descontada. Na medida:
    - em Cuba (1962), a URSS cede;
    - em Berlim (1961), os EUA não cedem e a URSS não pode declarar;
    - na Coreia (1950), a China não cede.
    O teatro (quem leva forças até o lugar) fica para uma fatia futura.
- **O físsil (U1 a U4, decididas em seguida, todas na recomendação):**
  - **U1:** o programa abre mina em depósito conhecido, em casa e na colônia. No exterior, abre
    pelo capital do Estado quando o capital entre países ligar.
  - **U2:** um bem só de físsil de arma, contado em núcleos, com dois métodos: alto enriquecimento
    e reator de produção. O combustível de reator fica só para energia.
  - **U3:** cada geração gasta menos material e tem mais potência. A fissão usa um núcleo, 21 kt; a
    termonuclear usa 0,73 núcleo, 1,4 Mt. O dano cresce com a potência elevada a 2/3.
  - **U4:** o rádio é o bem que puxa a mina antes da bomba, e o minério não vendido fica em
    estoque.
  - **Estado:** o passo 1 (núcleo, métodos, gerações e potência) está no PR da fatia. Minas,
    rádio e estoque vêm depois.
- **Como o jogo funciona por causa disso:** o dinheiro do programa compra o laboratório e adianta a
  cadeia (fissão, enriquecimento, bomba). Depois da bomba, ele mantém a encomenda de ogivas, que
  depende do material físsil do mercado. O painel de dissuasão lê o arsenal alheio pela metade até
  o teste.
- **Como é na vida real:** o Projeto Manhattan custou cerca de 0,4% do PIB americano por ano entre
  1942 e 1945. A imitação soviética foi acelerada pela espionagem. O tabu de usar a arma cresceu
  nas décadas sem uso (Tannenwald).
- **Estado:** decidido (2026-11-19). N1 e N2 estão no PR do programa nuclear, N3 e N9 no #246. N4 a
  N8 vêm nas fatias do degrau na crise e do uso.
- **Onde está o detalhe:** [`war.pt-BR.md`, "Arma nuclear na escada de crise"](../../war.pt-BR.md).

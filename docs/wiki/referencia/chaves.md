<!-- Página gerada de `data/` por `crates/bf-sim/tests/wiki_reference.rs`. Não edite à mão: regere com `BF_BLESS=1 cargo test -p bf-sim --test wiki_reference`. -->

# Chaves de regra

Cada regra nova entra desligada, com o jogo igual ao de antes; ligar é outra decisão, medida contra a faixa (`docs/wiki/principios.md`). O estado é o de `data/rules.ron`.

| Chave | Estado | O que faz |
|---|---|---|
| `account_by_people` | desligada | Independência: o custo internacional de manter uma colônia cresce com a parte dela na população colonial do mundo; uma ilha pequena deixa de custar à metrópole o mesmo que uma colônia grande. |
| `account_full_value` | desligada | Independência: com o valor colonial e a guerra ligados, a metrópole pesa contra o custo o valor completo da colônia (tributo, mercado cativo, capital e colonos), e não só o tributo. |
| `ai_agreements` | desligada | Com as alianças da IA ligadas, o mais forte garante as fronteiras do mais fraco quando só ele honraria uma defesa mútua, dois países hostis com o inimigo principal em outro lugar assinam não agressão, e a IA propõe esses acordos ao jogador pela mesa. |
| `ai_alliance` | desligada | Com a guerra ligada, a cada janeiro dois países sem jogador que têm o mesmo maior inimigo assinam uma defesa mútua por dez anos, quando os dois honrariam a chamada pela conta do preço de trair contra o custo de entrar. |
| `ai_budget` | desligada | O país sem jogador decide o gasto militar como parcela do PIB: a manutenção das forças mais uma parte que cresce com a ameaça na paz e com o apoio à guerra na guerra, pelas mesmas alavancas do orçamento que o jogador usa. |
| `ai_cause` | desligada | A IA também exige reparação em dinheiro por um acordo quebrado contra ela ou pelo ressentimento do bloqueio, com os mesmos limiares das exigências por território. |
| `ai_crisis` | desligada | Os países da IA passam a exigir de verdade os territórios que reivindicam: abrem a crise, e, recusados, declaram guerra quando o poder que alcançam basta, ou recuam. Precisa da mesa de negociação e da paz da IA: a paz de quem perde é assinada na mesa, e quem declarou aceita a própria vitória. |
| `ai_currency` | desligada | No padrão-ouro, o país sem jogador desvaloriza uma vez quando o desemprego sobe em um ano e a cobertura segue abaixo da legal; depois, sai pela regra. |
| `ai_denounce` | desligada | Com as alianças da IA ligadas, a cada janeiro o país sem jogador sai de um pacto de defesa que não honraria contra o maior inimigo do parceiro, pesado pela hostilidade desse inimigo: com aviso denuncia, e o pacto acaba quando o aviso vence; sem aviso quebra, e perde reputação pelo custo de um ano das suas forças. |
| `ai_deterrence` | desligada | A IA lê o guarda-chuva nuclear do aliado e o risco de escalada: sob a bomba testada de um aliado que a defende, não começa programa nem testa; e não declara nem entra numa guerra cuja chance de virar guerra nuclear num ano passa de um décimo. |
| `ai_economic_pressure` | desligada | O país sem jogador sobe em degraus a tarifa contra quem hostiliza e de quem compra pouco, e a baixa do mesmo jeito quando a hostilidade cai; embarga só em guerra ou com crise aberta; nunca pressiona quem é o único fornecedor de algum bem. |
| `ai_fleet` | desligada | Com a guerra ligada, a marinha da IA escolta o próprio comércio quando ele é cortado e, mais fraca na superfície que o inimigo, manda os submarinos atacar o comércio dele. |
| `ai_fronts` | desligada | O exército da IA põe mais homens na frente dos estados que reivindica e guarda uma reserva na frente do inimigo mais forte. |
| `ai_honour` | desligada | O país sem jogador chamado à guerra por um acordo honra pela conta: entra quando o preço de trair cobre o custo de entrar; senão, fica de fora e paga a quebra. |
| `ai_join_war` | desligada | Um país da IA entra numa guerra em curso, sem acordo que o chame, do lado que ganha, quando o lado que perde tem o que ele reivindica e a conta compensa. |
| `ai_mobilise` | desligada | Com o orçamento militar da IA ligado, o país sem jogador, a cada janeiro, endurece ou afrouxa a lei de conscrição (se os grupos que contam não barram), muda os meses de serviço e volta a pesquisa nova para a técnica militar, pelo quanto o seu gasto militar está acima do piso das forças; o gasto sobe devagar, e a resposta vem anos depois da ameaça. |
| `ai_nuclear` | desligada | Com a guerra ligada, o país sem jogador com ao menos 1 % do PIB do mundo abre um programa nuclear, testa e monta o arsenal conforme a ameaça que mede sobe; a bomba testada de um rival conta como ameaça bastante para o teste. |
| `ai_peace` | desligada | O país sem jogador aceita a paz que é a própria exigência da guerra (ou parte dela) e pede a paz quando o seu lado tem menos de um terço da força de combate do inimigo. |
| `annual_rate_compound` | desligada | A inflação anual vale como taxa do ano: os preços sobem por semana o que, composto, dá a taxa anual, e o teto de inflação passa a segurar de fato. |
| `anti_war` | desligada | A guerra longa faz crescer um movimento contra ela: greve na indústria de guerra, motim no exército e um governo que cai mais cedo; censura e repressão o freiam. |
| `arms_abroad` | desligada | Com o rearmamento secreto, o país pode manter a quebra no território de um parceiro que lhe dá cláusula de cooperação militar, como a Alemanha em Lipetsk: longe dos olhos das partes do tratado, o indício cresce num terço do que cresceria em casa. |
| `arms_by_type` | desligada | Os tratados limitam também tanques, aviões militares, submarinos e canhões, e Versalhes proíbe à Alemanha os três primeiros. A encomenda acima do teto é cortada, a não ser que o jogador confirme a quebra; cada mês acima do teto custa reputação e dá causa aos outros signatários, e o jogador pode denunciar os tetos nas Agendas. |
| `arms_secret` | desligada | O jogador pode passar de um teto de armas em segredo: a quebra deixa indício, as outras partes do tratado passam a desconfiar, e uma comissão de inspeção ou o serviço de informação dos outros acaba descobrindo; descoberta, custa os meses em que ficou escondida. |
| `army_transport` | desligada | Na guerra, o exército compra o transporte dos estados por onde passa o suprimento, e falta às fábricas desses estados. |
| `banking_law` | desligada | Um grupo de leis bancárias: o país pode garantir os depósitos dos bancos. Em 1925 nenhum país garante; com a garantia, o medo das famílias não vira corrida aos bancos. O jogador muda a lei na tela de leis, e a IA a muda quando o movimento pela garantia cresce. |
| `blockade_grievance` | desligada | Com a guerra ligada, o país em paz que perde o comércio com um país bloqueado guarda um agravo contra quem bloqueia, pela parte do comércio que perdeu; o agravo piora a relação entre os dois e cai devagar quando o bloqueio acaba. |
| `capital_brake` | desligada | O dinheiro que vai construir fábricas no exterior tem freio: cada fundo manda para fora no máximo um quinto do que sobrou em casa no mês, e cada país recebe no máximo 2 % do PIB por ano. Precisa da chave `foreign_flow`. |
| `capital_by_gap` | desligada | O dinheiro que sai de um fundo para fábricas no exterior segue a diferença de retorno: em vez de um quinto do que sobrou em casa no mês, sai até 5 % do dinheiro livre do fundo, mais quanto maior a vantagem do melhor lugar de fora sobre o retorno de casa, e nunca mais do que o caixa que as obras de casa não gastaram. Precisa da chave `foreign_flow`. |
| `capital_follows_rate` | desligada | O capital privado vai para onde o juro rende mais, e o país pode fechar a conta de capital (controle de capital). Precisa da liquidação em reservas. |
| `capital_local_payout` | desligada | O lucro de uma fábrica estrangeira se divide como o de uma nacional: a parte que vai para os donos (75 %) fica com os capitalistas do país onde ela está, e o dono estrangeiro leva o resto (25 %), que manda para casa ou reinveste. Precisa da chave `foreign_flow`. |
| `casus_belli` | desligada | Com a guerra ligada, uma exigência tem motivo de guerra quando quem exige tem uma causa, uma reivindicação aberta ou um marco de guerra de uma entrada histórica aberta contra o alvo; a exigência sem motivo custa reputação geral e deixa os outros países mais hostis a quem exigiu, por um tempo. |
| `characters` | desligada | Os personagens históricos (Wikidata) surgem por sorteio de 1/24 ao mês na janela, quando a condição vale, e morrem pela mortalidade do país; o agitador vivo soma até 30 % à margem do seu movimento, o líder de grupo puxa o apoio do grupo às leis da sua agenda e o chefe de governo no cargo soma à legitimidade. |
| `civil_war` | desligada | Com a guerra ligada, quando o movimento por mudança de regime passa da marca num país de legitimidade baixa, os rebeldes se proclamam nos estados onde o governo tem menos soldados por pessoa e a guerra civil é lutada como uma guerra colonial dentro do país: vence o regime do movimento ou o governo. |
| `claim_held` | desligada | A IA só exige um estado reivindicado enquanto o alvo ainda o tem: uma reivindicação já ganha deixa de abrir crise a cada cinco anos. |
| `clause_tests` | desligada | Os acordos em vigor são testados todo mês: o tributo é pago e cobrado, e o acordo com prazo acaba quando o prazo vence. |
| `coalition_peace` | desligada | Com a guerra e a negociação ligadas, a paz é entre as coalizões: quem perde propõe pelo seu lado inteiro, cada membro do outro lado responde pela sua parte, e a IA conta como ganho o custo das forças que o fim da guerra poupa. |
| `colonial_cost` | desligada | Na guerra colonial, a metrópole sem jogador desiste quando a guerra custa mais por ano do que a colônia rende a ela. |
| `colonial_value` | desligada | O valor da colônia para a metrópole soma ao tributo o mercado cativo, a renda dos donos e a dos colonos. |
| `colony_migration_distance` | desligada | Independência (decisão NLD4): a migração interna entre a metrópole e uma colônia do mesmo mercado pesa a distância entre os dois centros de população, como a migração entre países; desligada, a colônia fica na porta ao lado. |
| `commission_territory` | desligada | A comissão de controle só inspeciona o território do próprio país: a quebra secreta guardada no território de um parceiro não é achada mais depressa por ela. |
| `community_support` | desligada | Nas colônias, o apoio ao movimento de independência é medido em cada comunidade: quem é cidadão não tem causa, a organização do movimento chega mais às comunidades próximas do seu núcleo, e uma organização leal construída pela metrópole segura o apoio. |
| `computer_efficiency` | desligada | O computador rende mais por pessoa: laboratórios e universidades ganham métodos com computador, e, com a capacidade fiscal, cada servidor arrecada mais. |
| `confidence` | desligada | A confiança de investidores, bancos e famílias de cada país sobe devagar na calmaria e cai de uma vez com a perda; com fragilidade alta uma perda pequena dá pânico, sem seguro de depósito nem emprestador de última instância vem a corrida bancária, e o pânico passa pelas dívidas aos outros países. Mexe na taxa mínima da obra, no crédito dos bancos e na poupança de precaução. |
| `confidence_deadband` | desligada | Uma perda pequena, como lucro até 5 % abaixo da tendência ou desemprego pouco acima do normal, é ruído do ciclo e não tira confiança; acima disso só o que passa da faixa conta, e a queda começa pequena. |
| `construction_loop_fix` | desligada | Quando falta um bem de construção, o dinheiro já prometido às obras é contado a preço-base, e a fábrica que faz o bem em falta pode ser ampliada mesmo assim: a falta de um bem não para mais todas as obras novas. |
| `contagion_pull` | desligada | O pânico dos outros países puxa a confiança dos investidores para o nível deles, em vez de somar o nível deles todo mês: um mundo inteiro em pânico volta na calmaria, em vez de ficar preso no fundo. |
| `crisis` | desligada | Crises com prazo: um país exige, o outro aceita ou recusa pela força de cada lado, e a recusa pode virar guerra. |
| `crisis_after_peace` | desligada | Com a crise da IA ligada, dois países presos por um tratado assinado na mesa (a paz da última guerra entre eles) não abrem crise um contra o outro enquanto ele vale, nem nos cinco anos depois que acaba. |
| `crisis_mobilise` | desligada | Na crise, a IA mobiliza quando a força de quem exige fica perto do limiar de guerra, e desmobiliza quando a crise passa sem guerra. |
| `customs_duties` | desligada | O imposto de importação vai para o Tesouro e encarece o que vem de fora. |
| `equip_abroad` | desligada | O país equipa a unidade cuja tecnologia ele não faz comprando de quem a faz e comercia com ele; embargo de todos os fabricantes, ou guerra com eles, fecha a compra. |
| `fiscal_capacity` | desligada | Um Estado com menos servidores do que precisa arrecada menos imposto. |
| `fallout_by_burst` | desligada | Um ataque nuclear às cidades explode no ar e quase não deixa precipitação local; o ataque às forças explode no solo e deixa a terra e os vizinhos menos produtivos por anos. |
| `fallout_deaths` | desligada | A precipitação mata mais tarde: a cada ano ela condena parte da gente da região a um câncer, e essas mortes chegam aos poucos, ao longo de anos. |
| `fixed_methods` | desligada | O governo fixa o método de produção de um tipo de prédio no país, fora do laissez-faire. |
| `fleet_fuel` | desligada | Os navios da primeira geração queimam carvão em parte do combustível; na guerra, a esquadra gasta mais quanto mais longe dos próprios portos, e combate pior quando o mercado não entrega o combustível. |
| `fleet_missions` | desligada | Na guerra, o jogador reparte a marinha em forças-tarefa, cada uma com uma parcela de cada tipo de navio e uma missão: controlar uma zona, bloquear um inimigo, escoltar os comboios, bombardear a costa, atacar o comércio com submarinos ou ficar no porto. Mudar de zona leva semanas; os navios sem força-tarefa e a IA seguem a regra natural. |
| `force_aging` | desligada | Navios servem 20 anos e aviões 8; depois saem de serviço, e a IA os repõe na geração mais nova que consegue equipar. |
| `forces` | ligada | Os soldados são os homens das formações de 1925 de cada país. |
| `forces_1925_minor` | desligada | A Etiópia, sem exército no dado de 1925, começa com a sua guarda permanente; os outros países sem exército no Armaments Year-Book da Liga seguem sem. |
| `forces_1925_quality` | desligada | Cada exército de 1925 começa com o equipamento que o seu orçamento de defesa por soldado comprava (Armaments Year-Book da Liga) e o treino que a alfabetização dos homens dá; os desarmados pelos tratados de paz começam sem material pesado. |
| `forces_1925_standard` | desligada | Com a qualidade de 1925, o exército mal armado continua mal armado: o orçamento só repõe o equipamento até a fração de 1925, até o país passar a uma geração nova de armas ou chegar à doutrina. |
| `foreign_contract` | desligada | As fábricas de uma colônia continuam da antiga metrópole na independência, e o país que fecha o capital estrangeiro estatiza as de fora. |
| `foreign_flow` | desligada | O dinheiro que sobra em casa constrói fábricas no exterior, e o lucro delas volta ao dono. |
| `foreign_technique` | desligada | A técnica se espalha mais depressa onde há fábricas de donos estrangeiros. |
| `fronts` | desligada | O jogador desenha as frentes no mapa e manda as divisões uma a uma; o trecho da linha que ele deixa sem frente fica vazio. A IA segue a regra de antes. |
| `gold_standard` | desligada | O padrão-ouro: quem está no ouro segura a paridade com os juros e as reservas, e sai quando a cobertura não dá. |
| `gradual_switches` | desligada | A troca de método das fábricas se espalha pelo ano: a cada mês um doze avos das regiões revê seus métodos e paga a troca com o que o fundo tem livre naquele mês, em vez de todas em 1º de janeiro com o fundo livre inteiro de uma vez. |
| `guerrilla_garrison` | desligada | Na guerra colonial, a guerrilha recruta mais depressa onde a guarnição da metrópole não chega à cobertura: a parte da população da colônia que vive sem tropa bastante alimenta o movimento armado. |
| `loyal_local_forces` | desligada | Numa guerra colonial, as comunidades leais à metrópole levantam forças locais que contam na guarnição a meio soldado. |
| `helicopter` | desligada | A tecnologia do helicóptero (1936/1942), de que as unidades de helicóptero e o assalto aéreo precisam. |
| `historical_pressure` | desligada | A regra de partida da fase 7: liga juntas as entradas históricas, a pressão histórica, o motivo de guerra, a pressão popular na IA, as agendas e os personagens; só ligada o jogo tenta seguir o século XX, e desligada a história segue só as causas simuladas, sem promessa de resultado histórico. |
| `history_agendas` | desligada | As agendas históricas da Alemanha, Itália, Japão, URSS, Estados Unidos, Grã-Bretanha, França e China valem enquanto a condição delas vale e somam, com o nome de agenda, ao valor que a IA dá a exigir e a entrar em guerra contra os alvos, ao impulso de rearmar e à escolha do inimigo principal nas alianças; a agenda nunca escolhe a ação sozinha. |
| `history_entries` | desligada | As entradas históricas da onda 1 abrem na janela quando a condição vale e anotam o mês de cada marco; só medem, para o placar. |
| `history_pressure` | desligada | Uma entrada histórica aberta multiplica a margem dos movimentos que empurra, até o dobro, conforme o mundo está perto das condições dela e dentro da janela; margem zero continua zero. Precisa das entradas históricas. |
| `history_war_push` | desligada | Com o casus belli e a pressão histórica ligados, o marco de guerra de uma entrada histórica aberta soma a pressão histórica dela ao valor que a IA dá à exigência contra o alvo e ao ganho de entrar numa guerra contra ele, com o nome de pressão popular; nunca mexe no resultado da guerra. |
| `host_share_risk` | desligada | O risco de investir num país cresce com a parte das fábricas dele que já é de donos estrangeiros: o fundo pede de um lugar ali 0,15 × essa parte a mais de retorno por ano, no mesmo termo do risco de expropriação. Precisa da chave `foreign_flow`. |
| `household_biomass` | desligada | As famílias do campo colhem a própria lenha, esterco e palha e compram só o resto do combustível. |
| `independence` | desligada | Os movimentos de independência das colônias pedem resposta à metrópole, e a recusa pode virar revolta. |
| `influence_ties` | desligada | O que um país vende a outro e o que tem investido nele pesam na influência que tem sobre ele. |
| `jobs_follow_use` | desligada | A fábrica que vende menos do que pode fazer demite parte da equipe a cada mês. |
| `launcher_range` | desligada | Cada lançador nuclear alcança tantos km a partir do país, das bases no exterior ou, o submarino, do mar; o equilíbrio conta só os que chegam à capital do outro lado. |
| `ledger_record` | desligada | Cada linha do livro de dívidas entre governos guarda o que foi pago e perdoado, e a que acaba fica no registro. |
| `lost_territory` | desligada | O território perdido desde 1925 e o povo do país no vizinho alimentam o movimento revisionista. |
| `market_stock` | desligada | O bem estocável que não acha comprador fica guardado no mercado e volta à venda depois. |
| `media` | desligada | Mede o alcance da imprensa, do rádio, da televisão e da internet em cada país. |
| `media_effects` | desligada | O que a mídia faz: a livre acelera os movimentos, a do Estado os freia e esconde a pressão que sai no colapso, e a internet enfraquece a censura. |
| `merchant_grievance` | desligada | Com o agravo do bloqueio ligado, o submarino que ataca o comércio afunda também os navios mercantes dos neutros, e cada mil toneladas afundadas aumentam o agravo do neutro contra quem atacou. |
| `negotiation` | desligada | A mesa de negociação: o outro país responde às propostas, faz contrapropostas e pode denunciar acordos. |
| `occupation_resistance` | desligada | Na terra ocupada, parte do povo passa a apoiar a resistência, alguns pegam em armas e emboscam a guarnição do ocupante. |
| `occupied_works` | desligada | As obras em terra ocupada ficam paradas até a terra voltar ao dono. |
| `occupier_works` | desligada | O ocupante constrói ferrovias e estradas na terra que controla, pagas pelo tesouro dele, e elas ficam com a terra na paz. |
| `officer_school` | desligada | O governo paga a escola de estado-maior com parte do orçamento militar, em serviços; a turma de oficiais sai mais depressa ou para, e um exército sem tradição funda uma. |
| `own_input_fix` | desligada | Um método não fica proibido por falta de um insumo que ele mesmo produz: quando faltam ferramentas, a fábrica de ferramentas, que usa ferramentas, ainda pode ser construída e adotada. |
| `payments_settle` | desligada | O comércio e os pagamentos entre países mexem nas reservas de cada banco central. |
| `peace_army_by_class` | desligada | O exército de paz cresce pela turma: uma lei de conscrição nova soma os recrutas que ela chama (a parte da turma vezes os meses de serviço), uma turma por ano, em vez de multiplicar de uma vez o exército de 1925. |
| `peace_ask_wait` | desligada | Quem entra numa guerra espera as semanas entre dois pedidos de paz antes do primeiro, e a frente decide antes da mesa. |
| `peace_dividend` | desligada | Quando o gasto militar cai, o dinheiro que sobra não vai à compra de bens do Estado: parte vira obras públicas e parte vira imposto menor, pela lei de propriedade do país, enquanto a queda é recente. |
| `peace_refill_by_class` | desligada | Com o exército de paz pela turma ligado, a entrada de recrutas de cada janeiro (a turma que sai e o que o exército cresce) fica limitada à parte da turma que a lei chama: um exército desfalcado pela guerra volta ao longo de anos, não num janeiro. |
| `private_debt` | desligada | O que os bancos emprestam ao fundo de investimento vira dívida, com juro e prazo, que o fundo paga de volta aos poupadores; a deflação aumenta o peso dela. Cada país começa 1925 com uma dívida que cresce com a renda por pessoa. |
| `radium` | desligada | As minas de urânio trabalham pelo rádio, que os hospitais compram, e o urânio sai como subproduto. |
| `rail_by_line` | desligada | As ferrovias de 1925 têm o tamanho do que as linhas carregavam, e o resto do transporte vai por carroça, tropa e barco. |
| `relations` | desligada | Mede o poder, a ameaça e a hostilidade entre os países, só para leitura: nenhuma decisão da IA ainda depende disso. |
| `reputation` | desligada | Cada país guarda a reputação dos acordos que quebrou, que pesa na mesa de negociação. |
| `reserve_cohorts` | desligada | A reserva militar por turma: quem termina o serviço entra na reserva, perde treino com o tempo e a mobilização chama os mais novos primeiro. |
| `resettlement` | desligada | Na guerra colonial, o jogador pode mudar o povo do campo de um estado para aldeias guardadas: a guerrilha recruta menos ali, mas custa dinheiro, mata gente nos campos e faz o país novo ganhar apoio. |
| `revisionist_drive` | desligada | O apoio ao movimento revisionista empurra a IA a se armar: soma-se ao impulso que sobe a lei de conscrição, o serviço e a pesquisa militar. |
| `rival_aid` | desligada | Na guerra colonial, o país sem jogador mais hostil à metrópole manda armas do próprio estoque aos irregulares do país novo e pressiona a metrópole, cujo apoio à guerra cai; ele nunca entra na guerra. |
| `schooling` | desligada | A escola por turma e por nível, e a campanha de alfabetização de adultos. |
| `scorched_earth` | desligada | O jogador pode mandar queimar, ao recuar, as fábricas, as minas e a energia da terra que vai perder; quem a toma recebe terra devastada. |
| `secession_debt` | desligada | Independência (decisão NLD3): na separação, a dívida pública da metrópole se reparte pela renda de todos os estados que saem, colônias incluídas, como a Indonésia na Mesa Redonda de 1949; desligada, a colônia nasce sem dívida. |
| `secession_trade` | desligada | Independência (decisão NLD2): o país novo e a antiga metrópole compram um do outro como de casa na separação, e a preferência cai em linha reta até zero em 25 anos (preferências da Commonwealth, zona do franco). Precisa de `trade_gross` e `trade_by_pair`. |
| `seed_state_budget` | desligada | A semente dimensiona as fábricas para o orçamento de bens do Estado da primeira semana, com o déficit que a regra da dívida permite: papel, remédios e serviços não começam 1925 em falta. |
| `seed_state_split` | desligada | A semente compra o que o Estado compra na semana 1: primeiro o que as forças de 1925 consomem, depois o resto do orçamento militar, e os bens civis com o que sobra, pelos pesos da cesta. |
| `self_rule_by_bond` | desligada | Independência (decisão I2): o governo próprio que a metrópole concede vale para as colônias do mesmo tipo de vínculo (colônia da coroa, protetorado, mandato, território integrado), e não para todas pela lei. |
| `self_rule_literacy` | desligada | Independência (decisão I1): o governo próprio freia o movimento de independência sem apagá-lo; o limite da condição de governo próprio da causa sobe com a alfabetização da colônia. |
| `shadow_ai` | desligada | A IA pesa, todo mês, que exigências faria, quem cederia e quem declararia guerra, e só anota: nada muda no mundo. |
| `small_market_wage_floor` | desligada | Um país pequeno demais para ter salário próprio usa o menor salário dos outros. |
| `split_nontradeables` | desligada | Independência (decisão NLD1): os bens que não viajam (serviços, finanças, construção, telecomunicações e a eletricidade depois da rede nacional) fecham a conta separados na metrópole e nas colônias de cada mercado; o que sobra serve as compras do Estado e as obras. Desligada, fecham no mercado inteiro. |
| `split_state_buyers` | desligada | Independência (decisão NLD1b): com `split_nontradeables`, a demanda das compras do Estado, das obras e da manutenção pesa no preço da metrópole e no das colônias pela renda de cada parte; desligada, pela oferta de cada parte. Nos dois casos, essas compras usam a sobra das duas partes juntas. |
| `state_industry` | desligada | O governo constrói fábricas: os níveis que o Tesouro pagou são do Estado, e o lucro ou o prejuízo deles vai ao Tesouro. |
| `supply_path` | desligada | O que chega à frente é o que o caminho desde a capital leva, pelo transporte de cada estado. |
| `threat_orders` | desligada | A IA encomenda navios e aviões com uma parte da sobra do orçamento militar que cresce com a ameaça que ela sente. |
| `trade_by_pair` | ligada | Cada comprador escolhe de quem compra pelo custo de chegada. |
| `trade_gross` | ligada | Cada país compra de fora uma parte do que também produz, não só o que falta. |
| `treaties_in_force` | ligada | Os tratados de 1925 valem como acordos: chamam aliados para as crises e a quebra fica registrada. |
| `umbrella_direction` | desligada | Na guerra que o país declara, ou na crise em que exige, a bomba do aliado que só o defende não conta no equilíbrio; contam os aliados que entram no ataque. O guarda-chuva vale para quem é atacado. |
| `union_services` | desligada | Em uma união aduaneira, serviços e finanças também se negociam entre os países. |
| `war` | desligada | A guerra em terra: frentes, combate, avanço e controle do território. |
| `war_economy` | desligada | A economia de guerra: fábricas civis de bens próximos passam meses em conversão e viram fábricas militares, e voltam na paz. |
| `war_memory` | desligada | A memória da guerra: o país lembra os mortos e a terra ocupada por um inimigo; a lembrança some com a geração que viveu a guerra e pesa na hostilidade e no revisionismo. |
| `warhead_cap` | desligada | O jogador fixa um teto de ogivas, e o programa nuclear para de encomendar quando o estoque chega a ele. |

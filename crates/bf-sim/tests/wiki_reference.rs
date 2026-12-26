//! The reference pages of the wiki (`docs/wiki/referencia/`), written from the data the game
//! loads: the goods, the buildings and their methods, the technologies and what they release,
//! and the rule switches. The test fails when a page differs from what the data give; with
//! `BF_BLESS=1 cargo test -p bf-sim --test wiki_reference` it rewrites the pages. Names come from
//! the pt-BR `.ftl` files; a key without a name shows as the key in backticks.
//!
//! What exists only with a switch on (a method, a good, a technology) is marked "só com a chave
//! X": the data are loaded once with the shipped switches and once with each switch that changes
//! the catalogue (`CATALOGUE_SWITCHES`), and a test checks that list against all of them on.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use bf_sim::data::GameData;
use bf_sim::game::Switches;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The switches read when the data load that add goods, methods or technologies.
const CATALOGUE_SWITCHES: &[&str] = &["radium", "helicopter", "computer_efficiency"];

/// What each switch does for the player, in Portuguese. A switch without a line fails the test.
const SWITCHES: &[(&str, &str)] = &[
    (
        "account_by_people",
        "Independência: o custo internacional de manter uma colônia cresce com a parte dela na população colonial do mundo; uma ilha pequena deixa de custar à metrópole o mesmo que uma colônia grande.",
    ),
    (
        "account_full_value",
        "Independência: com o valor colonial e a guerra ligados, a metrópole pesa contra o custo o valor completo da colônia (tributo, mercado cativo, capital e colonos), e não só o tributo.",
    ),
    (
        "households_spend_spare",
        "As famílias gastam tudo o que não poupam, por mais que passe das necessidades delas. Desligada, o que passa de 120 vezes o custo do conforto e do luxo vai para o fundo de investimento do país.",
    ),
    (
        "cost_by_building",
        "Cada prédio novo custa o capital que o ramo dele prende: a loja e a confecção ficam baratas, a ferrovia, a usina e a moradia ficam caras. Desligada, todo prédio custa três anos do valor que adiciona.",
    ),
    (
        "mechanized_works_by_technology",
        "A obra mecanizada espera uma técnica do pós-guerra, a mineração a céu aberto. Desligada, qualquer construtora pode adotá-la desde 1925.",
    ),
    (
        "power_rivalry",
        "Duas grandes potências de regimes opostos e tamanho próximo viram rivais ao longo de 10 anos depois que acaba uma guerra entre grandes potências ou que uma delas cai, e a hostilidade entre as duas sobe. A rivalidade se desfaz no mesmo ritmo quando um dos lados muda de regime, fica para trás ou assina um acordo com o outro.",
    ),
    (
        "rival_race",
        "Com o orçamento militar da IA ligado, em paz ela também se arma pelo tamanho do maior rival hostil, e não só pela ameaça somada. Só faz efeito com o passo do orçamento de paz ligado.",
    ),
    (
        "agenda_tension",
        "Com as agendas históricas ligadas, a agenda de quem se rearma contra um país aumenta a hostilidade entre os dois: a tensão sobe em cerca de 4 anos enquanto a condição da agenda vale e cai pela metade a cada 2 anos depois. Desligada, a agenda pesa só nas escolhas da própria IA.",
    ),
    (
        "ai_agreements",
        "Com as alianças da IA ligadas, o mais forte garante as fronteiras do mais fraco quando só ele honraria uma defesa mútua, dois países hostis com o inimigo principal em outro lugar assinam não agressão, e a IA propõe esses acordos ao jogador pela mesa.",
    ),
    (
        "ai_alliance",
        "Com a guerra ligada, a cada janeiro dois países sem jogador que têm o mesmo maior inimigo assinam uma defesa mútua por dez anos, quando os dois honrariam a chamada pela conta do preço de trair contra o custo de entrar.",
    ),
    (
        "ai_budget",
        "O país sem jogador decide o gasto militar como parcela do PIB: a manutenção das forças mais uma parte que cresce com a ameaça na paz e com o apoio à guerra na guerra, pelas mesmas alavancas do orçamento que o jogador usa.",
    ),
    (
        "ai_cause",
        "A IA também exige reparação em dinheiro por um acordo quebrado contra ela ou pelo ressentimento do bloqueio, com os mesmos limiares das exigências por território.",
    ),
    (
        "ai_crisis",
        "Os países da IA passam a exigir de verdade os territórios que reivindicam: abrem a crise, e, recusados, declaram guerra quando o poder que alcançam basta, ou recuam. Precisa da mesa de negociação e da paz da IA: a paz de quem perde é assinada na mesa, e quem declarou aceita a própria vitória.",
    ),
    (
        "ai_currency",
        "No padrão-ouro, o país sem jogador desvaloriza uma vez quando o desemprego sobe em um ano e a cobertura segue abaixo da legal; depois, sai pela regra.",
    ),
    (
        "ai_denounce",
        "Com as alianças da IA ligadas, a cada janeiro o país sem jogador sai de um pacto de defesa que não honraria contra o maior inimigo do parceiro, pesado pela hostilidade desse inimigo: com aviso denuncia, e o pacto acaba quando o aviso vence; sem aviso quebra, e perde reputação pelo custo de um ano das suas forças.",
    ),
    (
        "ai_deterrence",
        "A IA lê o guarda-chuva nuclear do aliado e o risco de escalada: sob a bomba testada de um aliado que a defende, não começa programa nem testa; e não declara nem entra numa guerra cuja chance de virar guerra nuclear num ano passa de um décimo.",
    ),
    (
        "ai_economic_pressure",
        "O país sem jogador sobe em degraus a tarifa contra quem hostiliza e de quem compra pouco, e a baixa do mesmo jeito quando a hostilidade cai; embarga só em guerra ou com crise aberta; nunca pressiona quem é o único fornecedor de algum bem.",
    ),
    (
        "ai_fleet",
        "Com a guerra ligada, a marinha da IA escolta o próprio comércio quando ele é cortado e, mais fraca na superfície que o inimigo, manda os submarinos atacar o comércio dele.",
    ),
    (
        "ai_fronts",
        "O exército da IA põe mais homens na frente dos estados que reivindica e guarda uma reserva na frente do inimigo mais forte.",
    ),
    (
        "ai_honour",
        "O país sem jogador chamado à guerra por um acordo honra pela conta: entra quando o preço de trair cobre o custo de entrar; senão, fica de fora e paga a quebra.",
    ),
    (
        "ai_join_war",
        "Um país da IA entra numa guerra em curso, sem acordo que o chame, do lado que ganha, quando o lado que perde tem o que ele reivindica e a conta compensa.",
    ),
    (
        "ai_land_demands",
        "Com as crises da IA ligadas, um país da IA também exige os estados que tinha em 1925 e perdeu para o outro, e os do outro lado da fronteira onde a maioria é da sua cultura, com os mesmos limites de hostilidade, força e custo; ex-colônia não é exigida de volta. Desligada, só as reivindicações abertas viram exigência.",
    ),
    (
        "ai_mobilise",
        "Com o orçamento militar da IA ligado, o país sem jogador, a cada janeiro, endurece ou afrouxa a lei de conscrição (se os grupos que contam não barram), muda os meses de serviço e volta a pesquisa nova para a técnica militar, pelo quanto o seu gasto militar está acima do piso das forças; o gasto sobe devagar, e a resposta vem anos depois da ameaça.",
    ),
    (
        "ai_nuclear",
        "Com a guerra ligada, o país sem jogador com ao menos 1 % do PIB do mundo abre um programa nuclear, testa e monta o arsenal conforme a ameaça que mede sobe; a bomba testada de um rival conta como ameaça bastante para o teste.",
    ),
    (
        "nuclear_doubt",
        "Com a escada nuclear da IA e o guarda-chuva ligados, uma grande potência sem jogador faz a própria bomba mesmo quando um aliado que já testou promete defendê-la; os países menores seguem protegidos e não começam programa. Desligada, o guarda-chuva segura todos.",
    ),
    (
        "nuclear_from_powers",
        "Com a escada nuclear da IA ligada, a bomba testada por uma grande potência conta como a de um rival para as outras grandes potências que não têm acordo de defesa com ela, mesmo com hostilidade menor. Desligada, só conta a bomba de um país bem hostil.",
    ),
    (
        "nuclear_from_war",
        "Com a escada nuclear da IA ligada, uma grande potência em guerra com outra abre um programa nuclear, mesmo sem se sentir ameaçada; na paz, o programa continua ou para pela regra de sempre. Desligada, a guerra não abre programa.",
    ),
    (
        "nuclear_needs_fission",
        "Com a escada nuclear da IA ligada, o país sem jogador só abre um programa nuclear depois de entender a fissão pela própria pesquisa. Desligada, ele pode abrir antes de a ciência existir, e o programa paga a pesquisa.",
    ),
    (
        "nuclear_test_when_ready",
        "Com a escada nuclear da IA ligada, o país sem jogador testa a bomba assim que tem uma ogiva pronta. Desligada, ele só testa sob ameaça alta, e o arsenal pode ficar em segredo por anos.",
    ),
    (
        "ai_peace",
        "O país sem jogador aceita a paz que é a própria exigência da guerra (ou parte dela) e pede a paz quando o seu lado tem menos de um terço da força de combate do inimigo.",
    ),
    (
        "annual_rate_compound",
        "A inflação anual vale como taxa do ano: os preços sobem por semana o que, composto, dá a taxa anual, e o teto de inflação passa a segurar de fato.",
    ),
    (
        "annuity_steps",
        "A anuidade que um tratado anterior a 1925 já tinha marcado para os anos seguintes muda na sua data. No cenário é só a reparação alemã do Plano Dawes: 1 bilhão de marcos-ouro no primeiro ano, subindo até 2,5 bilhões a partir de setembro de 1928. Se um acordo mudar a anuidade, vale o acordo. Desligada, a Alemanha paga para sempre a anuidade do primeiro ano.",
    ),
    (
        "anti_war",
        "A guerra longa faz crescer um movimento contra ela: greve na indústria de guerra, motim no exército e um governo que cai mais cedo; censura e repressão o freiam.",
    ),
    (
        "arms_abroad",
        "Com o rearmamento secreto, o país pode manter a quebra no território de um parceiro que lhe dá cláusula de cooperação militar, como a Alemanha em Lipetsk: longe dos olhos das partes do tratado, o indício cresce num terço do que cresceria em casa.",
    ),
    (
        "arms_by_type",
        "Os tratados limitam também tanques, aviões militares, submarinos e canhões, e Versalhes proíbe à Alemanha os três primeiros. A encomenda acima do teto é cortada, a não ser que o jogador confirme a quebra; cada mês acima do teto custa reputação e dá causa aos outros signatários, e o jogador pode denunciar os tetos nas Agendas.",
    ),
    (
        "arms_secret",
        "O jogador pode passar de um teto de armas em segredo: a quebra deixa indício, as outras partes do tratado passam a desconfiar, e uma comissão de inspeção ou o serviço de informação dos outros acaba descobrindo; descoberta, custa os meses em que ficou escondida.",
    ),
    (
        "army_transport",
        "Na guerra, o exército compra o transporte dos estados por onde passa o suprimento, e falta às fábricas desses estados.",
    ),
    (
        "bank_output_by_census",
        "Cada banco ou escritório faz seis vezes mais serviço financeiro com a mesma equipe, e os bancos de 1925 empregam a parcela da gente que os censos da época contavam neles, perto de 3 % nos Estados Unidos. Desligada, eles empregam gente demais.",
    ),
    (
        "banking_law",
        "Um grupo de leis bancárias: o país pode garantir os depósitos dos bancos. Em 1925 nenhum país garante; com a garantia, o medo das famílias não vira corrida aos bancos. O jogador muda a lei na tela de leis, e a IA a muda quando o movimento pela garantia cresce.",
    ),
    (
        "blockade_grievance",
        "Com a guerra ligada, o país em paz que perde o comércio com um país bloqueado guarda um agravo contra quem bloqueia, pela parte do comércio que perdeu; o agravo piora a relação entre os dois e cai devagar quando o bloqueio acaba.",
    ),
    (
        "builder_from_goods",
        "País sem nenhuma construtora ergue a primeira só com materiais e mão de obra, que o fundo paga mês a mês durante meio ano; desligada, a obra espera uma construção que ninguém faz, e nada mais se constrói no país.",
    ),
    (
        "capital_brake",
        "O dinheiro que vai construir fábricas no exterior tem freio: cada fundo manda para fora no máximo um quinto do que sobrou em casa no mês, e cada país recebe no máximo 2 % do PIB por ano. Precisa da chave `foreign_flow`.",
    ),
    (
        "capital_by_gap",
        "O dinheiro que sai de um fundo para fábricas no exterior segue a diferença de retorno: em vez de um quinto do que sobrou em casa no mês, sai até 5 % do dinheiro livre do fundo, mais quanto maior a vantagem do melhor lugar de fora sobre o retorno de casa, e nunca mais do que o caixa que as obras de casa não gastaram. Precisa da chave `foreign_flow`.",
    ),
    (
        "capital_follows_rate",
        "O capital privado vai para onde o juro rende mais, e o país pode fechar a conta de capital (controle de capital). Precisa da liquidação em reservas.",
    ),
    (
        "capital_local_payout",
        "O lucro de uma fábrica estrangeira se divide como o de uma nacional: a parte que vai para os donos (75 %) fica com os capitalistas do país onde ela está, e o dono estrangeiro leva o resto (25 %), que manda para casa ou reinveste. Precisa da chave `foreign_flow`.",
    ),
    (
        "caps_bind_conversions",
        "Com os tetos por tipo de arma, a conversão anual da infantaria e a modernização também param no teto do tratado, em qualquer país, a não ser que o governo tenha confirmado que passa dele, às claras ou em segredo; e a infantaria em caminhões deixa de contar como blindado. Precisa de `arms_by_type`. Desligada, só a encomenda é cortada, e a Alemanha quebra Versalhes sem ninguém ter decidido.",
    ),
    (
        "career_cadre",
        "Com o soldo do conscrito ligado (conscript_payroll), ao menos 15 % do exército de terra em paz é de carreira, oficiais e sargentos, e ganha o salário cheio, na folha do Tesouro e no teto do orçamento. Desligada, onde a lei chama mais homens do que o exército comporta, todos nele são conscritos.",
    ),
    (
        "carry_vital_rest",
        "A fração de nascimento e de morte de cada mês fica para o mês seguinte. Desligada, ela se perde, e em território de poucos milhares de pessoas morre gente de menos.",
    ),
    (
        "casus_belli",
        "Com a guerra ligada, uma exigência tem motivo de guerra quando quem exige tem uma causa, uma reivindicação aberta ou um marco de guerra de uma entrada histórica aberta contra o alvo; a exigência sem motivo custa reputação geral e deixa os outros países mais hostis a quem exigiu, por um tempo.",
    ),
    (
        "central_bank_by_cause",
        "O banco central fica autônomo por três motivos, conferidos todo janeiro: o país está no padrão-ouro; a inflação passou de 20 % ao ano e caiu; ou a maioria dos vizinhos tem banco autônomo há doze anos. Quem sai do ouro sem outro motivo, ou entra em guerra, volta a responder ao Tesouro. Desligada, todo banco fica autônomo em 1990, ou depois de um ano acima de 200 %.",
    ),
    (
        "characters",
        "Os personagens históricos (Wikidata) surgem por sorteio de 1/24 ao mês na janela, quando a condição vale, e morrem pela mortalidade do país; o agitador vivo soma até 30 % à margem do seu movimento, o líder de grupo puxa o apoio do grupo às leis da sua agenda e o chefe de governo no cargo soma à legitimidade.",
    ),
    (
        "civil_war",
        "Com a guerra ligada, quando o movimento por mudança de regime passa da marca num país de legitimidade baixa, os rebeldes se proclamam nos estados onde o governo tem menos soldados por pessoa e a guerra civil é lutada como uma guerra colonial dentro do país: vence o regime do movimento ou o governo.",
    ),
    (
        "claim_fades",
        "Quando uma reivindicação deixa de pesar, a parte dela na hostilidade entre os dois países cai aos poucos: metade em cerca de 2 anos se a terra foi entregue, metade em cerca de 17 se ela acabou por tratado ou pela data de fim com a terra ainda nas mãos do alvo. Desligada, a parte some no mês.",
    ),
    (
        "claim_held",
        "A IA só exige um estado reivindicado enquanto o alvo ainda o tem: uma reivindicação já ganha deixa de abrir crise a cada cinco anos.",
    ),
    (
        "claim_land",
        "Uma reivindicação que nomeia estados só pesa (na hostilidade, no casus belli, nas frentes e exigências da IA e na entrada de terceiros numa guerra) enquanto o alvo ainda tem um deles, e volta a pesar se ele retomar a terra.",
    ),
    (
        "claim_treaty",
        "Enquanto quem reivindica reconhece a fronteira do alvo por um acordo em vigor, a reivindicação não pesa (na hostilidade, no casus belli, nas frentes e exigências da IA e na entrada de terceiros numa guerra); ela volta se o acordo acabar ou for rompido.",
    ),
    (
        "clause_tests",
        "Os acordos em vigor são testados todo mês: o tributo é pago e cobrado, e o acordo com prazo acaba quando o prazo vence.",
    ),
    (
        "coalition_peace",
        "Com a guerra e a negociação ligadas, a paz é entre as coalizões: quem perde propõe pelo seu lado inteiro, cada membro do outro lado responde pela sua parte, e a IA conta como ganho o custo das forças que o fim da guerra poupa.",
    ),
    (
        "colonial_cost",
        "Na guerra colonial, a metrópole sem jogador desiste quando a guerra custa mais por ano do que a colônia rende a ela.",
    ),
    (
        "colonial_value",
        "O valor da colônia para a metrópole soma ao tributo o mercado cativo, a renda dos donos e a dos colonos.",
    ),
    (
        "colony_migration_distance",
        "Independência (decisão NLD4): a migração interna entre a metrópole e uma colônia do mesmo mercado pesa a distância entre os dois centros de população, como a migração entre países; desligada, a colônia fica na porta ao lado.",
    ),
    (
        "colony_one_road",
        "Independência (decisão MC1): entre a metrópole e as colônias só passa quem vai pela migração entre territórios, com passagem, teto e diáspora; a migração interna fica dentro de cada lado. Desligada, a mesma viagem tem os dois caminhos.",
    ),
    (
        "commission_territory",
        "A comissão de controle só inspeciona o território do próprio país: a quebra secreta guardada no território de um parceiro não é achada mais depressa por ela.",
    ),
    (
        "community_support",
        "Nas colônias, o apoio ao movimento de independência é medido em cada comunidade: quem é cidadão não tem causa, a organização do movimento chega mais às comunidades próximas do seu núcleo, e uma organização leal construída pela metrópole segura o apoio.",
    ),
    (
        "computer_efficiency",
        "O computador rende mais por pessoa: laboratórios e universidades ganham métodos com computador, e, com a capacidade fiscal, cada servidor arrecada mais.",
    ),
    (
        "confidence",
        "A confiança de investidores, bancos e famílias de cada país sobe devagar na calmaria e cai de uma vez com a perda; com fragilidade alta uma perda pequena dá pânico, sem seguro de depósito nem emprestador de última instância vem a corrida bancária, e o pânico passa pelas dívidas aos outros países. Mexe na taxa mínima da obra, no crédito dos bancos e na poupança de precaução.",
    ),
    (
        "confidence_deadband",
        "Uma perda pequena, como lucro até 5 % abaixo da tendência ou desemprego pouco acima do normal, é ruído do ciclo e não tira confiança; acima disso só o que passa da faixa conta, e a queda começa pequena.",
    ),
    (
        "construction_loop_fix",
        "Quando falta um bem de construção, o dinheiro já prometido às obras é contado a preço-base, e a fábrica que faz o bem em falta pode ser ampliada mesmo assim: a falta de um bem não para mais todas as obras novas.",
    ),
    (
        "contagion_pull",
        "O pânico dos outros países puxa a confiança dos investidores para o nível deles, em vez de somar o nível deles todo mês: um mundo inteiro em pânico volta na calmaria, em vez de ficar preso no fundo.",
    ),
    (
        "conversion_keeps_men",
        "Numa conversão de tropas, o tipo novo recebe exatamente os homens que saíram do antigo, e o treino é a média deles. Desligada, o arredondamento de cada formação cria ou perde alguns homens em cada conversão.",
    ),
    (
        "crisis",
        "Crises com prazo: um país exige, o outro aceita ou recusa pela força de cada lado, e a recusa pode virar guerra.",
    ),
    (
        "crisis_after_peace",
        "Com a crise da IA ligada, dois países presos por um tratado assinado na mesa (a paz da última guerra entre eles) não abrem crise um contra o outro enquanto ele vale, nem nos cinco anos depois que acaba.",
    ),
    (
        "crisis_mobilise",
        "Na crise, a IA mobiliza quando a força de quem exige fica perto do limiar de guerra, e desmobiliza quando a crise passa sem guerra.",
    ),
    (
        "call_up_by_kit",
        "Com a guerra ligada, a reserva só se apresenta até onde o depósito equipa a infantaria, e o equipamento vai com os homens; o resto espera o depósito encher.",
    ),
    (
        "call_up_from_all",
        "A mobilização tira soldados de todos os ofícios do estado, na proporção do tamanho de cada um, e na volta cada um retoma o ofício que deixou; a reserva só ganha por ano a parte da turma que a lei chama, e a convocação para quando não há mais homens em idade de servir; desligada, os soldados saem só dos camponeses ou só dos operários e voltam todos para o campo.",
    ),
    (
        "conscript_payroll",
        "Com as forças ligadas, o Tesouro paga ao conscrito só o soldo, uma parte do salário do soldado que cresce com a renda por habitante do país (de 2 % a 13 %), e o sustenta no quartel; o reservista convocado recebe o soldo e um auxílio para a família (30 %, valor de desenho); a lei nova chega à folha uma turma por vez, e o teto do orçamento lê o mesmo soldo. Desligada, todo soldado recebe o salário cheio.",
    ),
    (
        "customs_duties",
        "O imposto de importação vai para o Tesouro e encarece o que vem de fora.",
    ),
    (
        "debt_worth_by_flow",
        "Na mesa, a revisão de uma dívida entre governos vale pelo que ainda vai ser pago: até o principal acabar, com as anuidades já marcadas e com o calote que o limite do serviço sobre a receita faz prever. Desligada, vale a anuidade de hoje vezes os anos que faltam, e o principal não conta.",
    ),
    (
        "demand_rest_as_debt",
        "O dinheiro exigido numa crise e aceito sai à vista até o caixa mais um ano do déficit que a regra do orçamento admite; o que falta vira dívida com quem exigiu, em 20 anos, parcela igual, a 5 % ao ano. Desligada, o valor inteiro sai do Tesouro de uma vez, com ou sem caixa.",
    ),
    (
        "mobilization_levels",
        "A mobilização tem quatro níveis: só o exército em serviço, 10 %, 40 % ou toda a reserva. Cada nível tem o seu teto de gasto de guerra (15 %, 25 % ou 50 % do PIB), e os países sem jogador sobem só até o nível que a guerra pede. Desligada, toda guerra chama a reserva inteira e pode gastar metade do PIB.",
    ),
    (
        "demob_follows_war",
        "Com a guerra ligada, os reservistas convocados voltam para casa em parcelas mensais (3 meses, valor de desenho) e não todos na semana em que a mobilização acaba; os soldados da economia seguem o exército na semana da chamada e da volta, e a população de soldados segue o exército no mês, não 10 % ao mês.",
    ),
    (
        "depot_ammunition",
        "Na guerra em terra, o depósito entrega à frente a munição que o mercado não entregou na semana; com menos de uma semana de combate em estoque, ele raciona e a frente perde força aos poucos; a rota até a frente continua valendo. Desligada, a frente só tem a munição que o mercado entregou, por mais cheio que o depósito esteja.",
    ),
    (
        "depot_cap",
        "Com as forças ligadas, o Estado para de comprar cada bem militar além das necessidades quando o depósito já tem um segundo equipamento das formações em pé, ou quatro semanas da munição que elas e os homens que uma mobilização chamaria gastam em combate (valores de desenho); o dinheiro fica no Tesouro, e o que já passava do teto não some, só se desgasta e é usado.",
    ),
    (
        "equip_abroad",
        "O país equipa a unidade cuja tecnologia ele não faz comprando de quem a faz e comercia com ele; embargo de todos os fabricantes, ou guerra com eles, fecha a compra.",
    ),
    (
        "essential_men",
        "Com a convocação de todos os ofícios ligada, a mobilização para quando 60 % dos homens de 18 a 45 anos da metrópole estão em uniforme, exército de paz incluído; os outros ficam no trabalho, ninguém volta para casa por causa do teto, e quem não foi chamado continua na reserva. Desligada, a convocação só para no último homem em idade de servir.",
    ),
    (
        "exact_front_fire",
        "O fogo de cada trecho da frente e as baixas da semana são contados pelos homens exatos. Desligada, a parte do exército em cada trecho é arredondada ao milésimo: num exército de três milhões, um trecho com menos de mil e quinhentos homens fica sem fogo, e baixas pequenas não saem das unidades.",
    ),
    (
        "family_hours_unpaid",
        "Ao pesar a troca por máquina, a fazenda só conta como economia a mão de obra que ela paga: a família camponesa come trabalhando ou não. Desligada, cada pessoa que a máquina substitui conta como um salário poupado.",
    ),
    (
        "fertility_before_fall",
        "Antes de a natalidade cair, a mulher tem 5,5 filhos nos estados que a China tinha em 1925 e 5,8 nos da Índia, como nos estudos da época, e não 6,5; a queda parte desse nível e segue as mesmas causas. Desligada, todos partem de 6,5.",
    ),
    (
        "fertility_custom",
        "A escola que as mães ganham desde o início pesa 0,20 nos nascimentos, e não 0,57; os outros 0,37 seguem o costume da família pequena, que parte da escola do início e sobe, em uma geração, até o quanto os povos das mesmas famílias de línguas já andaram na transição. Desligada, só a escola pesa.",
    ),
    (
        "fertility_start_1925",
        "Em 34 países onde a natalidade já caía, o costume da família pequena parte dos filhos por mulher de 1925, tirados de estatística, e não da escola das mães; depois do primeiro mês nada mais lê esse número. Precisa da chave `fertility_custom`. Desligada, o costume parte da escola em todos.",
    ),
    (
        "fiscal_capacity",
        "Um Estado com menos servidores do que precisa arrecada menos imposto.",
    ),
    (
        "fallout_by_burst",
        "Um ataque nuclear às cidades explode no ar e quase não deixa precipitação local; o ataque às forças explode no solo e deixa a terra e os vizinhos menos produtivos por anos.",
    ),
    (
        "fallout_deaths",
        "A precipitação mata mais tarde: a cada ano ela condena parte da gente da região a um câncer, e essas mortes chegam aos poucos, ao longo de anos.",
    ),
    (
        "farm_gap_closes",
        "O atraso da fazenda de 1925 diminui a cada ano, conforme as fazendas do estado passam a usar máquina ou adubo. Precisa da chave `farm_productivity_seed`. Desligada, o atraso fica o século todo.",
    ),
    (
        "farm_productivity_seed",
        "Em 1925 a fazenda de cada país produz por trabalhador o que ocupa a gente que o censo contava na agricultura; o resto da economia completa o PIB. Desligada, a fazenda rende tanto quanto a fábrica e emprega gente de menos.",
    ),
    (
        "basics_by_own_goods",
        "Comida, combustível, roupa e moradia contam como atendidos pelo que a família achou desses bens. Desligada, a falta de qualquer outra coisa, como banco ou serviço, conta como fome e encurta a vida.",
    ),
    (
        "fear_keeps_money",
        "Com medo, a família guarda a poupança extra em vez de mandá-la ao fundo de investimento, e o investidor segura o dinheiro do fundo: o pânico derruba a venda e a obra em vez de virar mais obra. O dinheiro volta ao consumo e à obra aos poucos, conforme a confiança volta.",
    ),
    (
        "fixed_methods",
        "O governo fixa o método de produção de um tipo de prédio no país, fora do laissez-faire.",
    ),
    (
        "fleet_fuel",
        "Os navios da primeira geração queimam carvão em parte do combustível; na guerra, a esquadra gasta mais quanto mais longe dos próprios portos, e combate pior quando o mercado não entrega o combustível.",
    ),
    (
        "fleet_missions",
        "Na guerra, o jogador reparte a marinha em forças-tarefa, cada uma com uma parcela de cada tipo de navio e uma missão: controlar uma zona, bloquear um inimigo, escoltar os comboios, bombardear a costa, atacar o comércio com submarinos ou ficar no porto. Mudar de zona leva semanas; os navios sem força-tarefa e a IA seguem a regra natural.",
    ),
    (
        "folder_delegation",
        "Cada alavanca do seu país é sua, da pasta do governo ou de quem a lei manda. Por ora vale para as pastas da Moeda e do Comércio: o banco central autônomo decide os juros, e a taxa que o governo tinha escolhido fica guardada; a pasta do Comércio muda os pontos por parceiro como a IA faria, e embargo e desvalorização chegam como proposta para você assinar. Desligada, a taxa do governo vale com qualquer banco.",
    ),
    (
        "force_aging",
        "Navios servem 20 anos e aviões 8; depois saem de serviço, e a IA os repõe na geração mais nova que consegue equipar.",
    ),
    (
        "forces",
        "Os soldados são os homens das formações de 1925 de cada país.",
    ),
    (
        "forces_1925_minor",
        "Dezoito países sem exército no dado de 1925, como Cuba, Peru, Egito e Afeganistão, começam com a sua força permanente; os que não têm fonte seguem sem.",
    ),
    (
        "forces_1925_quality",
        "Cada exército de 1925 começa com o equipamento que o seu orçamento de defesa por soldado comprava (Armaments Year-Book da Liga) e o treino que a alfabetização dos homens dá; os desarmados pelos tratados de paz começam sem material pesado.",
    ),
    (
        "forces_1925_standard",
        "Com a qualidade de 1925, o exército mal armado continua mal armado: o orçamento só repõe o equipamento até a fração de 1925, até o país passar a uma geração nova de armas ou chegar à doutrina.",
    ),
    (
        "forces_orders_trade",
        "O que as forças encomendam, já cortado pela verba, também se procura fora, com as encomendas das famílias e das fábricas: o país importa a arma e o combustível que não faz, e quem fabrica atende primeiro o próprio exército. Só age com `trade_by_pair`, então embargo, guerra e bloqueio fecham a compra; núcleo e montagem de ogiva ficam em casa. Com `payments_settle` desligada, a compra não move dinheiro entre países.",
    ),
    (
        "foreign_contract",
        "As fábricas de uma colônia continuam da antiga metrópole na independência, e o país que fecha o capital estrangeiro estatiza as de fora.",
    ),
    (
        "foreign_flow",
        "O dinheiro que sobra em casa constrói fábricas no exterior, e o lucro delas volta ao dono.",
    ),
    (
        "foreign_technique",
        "A técnica se espalha mais depressa onde há fábricas de donos estrangeiros.",
    ),
    (
        "fronts",
        "O jogador desenha as frentes no mapa e manda as divisões uma a uma; o trecho da linha que ele deixa sem frente fica vazio. A IA segue a regra de antes.",
    ),
    (
        "gold_standard",
        "O padrão-ouro: quem está no ouro segura a paridade com os juros e as reservas, e sai quando a cobertura não dá.",
    ),
    (
        "gradual_switches",
        "A troca de método das fábricas se espalha pelo ano: a cada mês um doze avos das regiões revê seus métodos e paga a troca com o que o fundo tem livre naquele mês, em vez de todas em 1º de janeiro com o fundo livre inteiro de uma vez.",
    ),
    (
        "colony_fights_on",
        "Na guerra colonial, a colônia revoltada não se rende só porque o exército inteiro da metrópole é mais forte: ela perde quando fica sem gente armada, sem apoio ou sem governo. Precisa da chave `ai_peace`. Desligada, ela se rende na oitava semana.",
    ),
    (
        "colonial_war_any_day",
        "Toda revolta de colônia recusada pela metrópole abre uma guerra. Desligada, a revolta que cai numa segunda-feira não abre nenhuma, e a colônia fica livre sem lutar.",
    ),
    (
        "colony_port_held",
        "A metrópole fica com o primeiro porto da colônia revoltada mesmo sem soldado lá, e tem por onde desembarcar. Desligada, sem guarnição a colônia inteira se separa, com o porto junto. A colônia de um estado só sai sempre inteira.",
    ),
    (
        "guerrilla_garrison",
        "Na guerra colonial, a guerrilha recruta mais depressa onde a guarnição da metrópole não chega à cobertura: a parte da população da colônia que vive sem tropa bastante alimenta o movimento armado.",
    ),
    (
        "loyal_local_forces",
        "Numa guerra colonial, as comunidades leais à metrópole levantam forças locais que contam na guarnição a meio soldado.",
    ),
    (
        "helicopter",
        "A tecnologia do helicóptero (1936/1942), de que as unidades de helicóptero e o assalto aéreo precisam.",
    ),
    (
        "historical_pressure",
        "A regra de partida da fase 7: liga juntas as entradas históricas, a pressão histórica, o motivo de guerra, a pressão popular na IA, as agendas e os personagens; só ligada o jogo tenta seguir o século XX, e desligada a história segue só as causas simuladas, sem promessa de resultado histórico.",
    ),
    (
        "history_agendas",
        "As agendas históricas da Alemanha, Itália, Japão, URSS, Estados Unidos, Grã-Bretanha, França e China valem enquanto a condição delas vale e somam, com o nome de agenda, ao valor que a IA dá a exigir e a entrar em guerra contra os alvos, ao impulso de rearmar e à escolha do inimigo principal nas alianças; a agenda nunca escolhe a ação sozinha.",
    ),
    (
        "history_entries",
        "As entradas históricas da onda 1 abrem na janela quando a condição vale e anotam o mês de cada marco; só medem, para o placar.",
    ),
    (
        "history_pressure",
        "Uma entrada histórica aberta multiplica a margem dos movimentos que empurra, até o dobro, conforme o mundo está perto das condições dela e dentro da janela; margem zero continua zero. Precisa das entradas históricas.",
    ),
    (
        "history_war_push",
        "Com o casus belli e a pressão histórica ligados, o marco de guerra de uma entrada histórica aberta soma a pressão histórica dela ao valor que a IA dá à exigência contra o alvo e ao ganho de entrar numa guerra contra ele, com o nome de pressão popular; nunca mexe no resultado da guerra.",
    ),
    (
        "hospital_needs_school",
        "Onde poucas mães foram à escola, o hospital sozinho libera 23 % do remédio que não chega por campanha, e a escola libera o resto. A fonte é fraca: dois povoados da Nigéria, lidos de segunda mão. Desligada, basta um dos dois para liberar tudo.",
    ),
    (
        "host_share_risk",
        "O risco de investir num país cresce com a parte das fábricas dele que já é de donos estrangeiros: o fundo pede de um lugar ali 0,15 × essa parte a mais de retorno por ano, no mesmo termo do risco de expropriação. Precisa da chave `foreign_flow`.",
    ),
    (
        "household_biomass",
        "As famílias do campo colhem a própria lenha, esterco e palha e compram só o resto do combustível.",
    ),
    (
        "independence",
        "Os movimentos de independência das colônias pedem resposta à metrópole, e a recusa pode virar revolta.",
    ),
    (
        "influence_ties",
        "O que um país vende a outro e o que tem investido nele pesam na influência que tem sobre ele.",
    ),
    (
        "jobs_beyond_town_room",
        "Em 1925 cada país começa com 5 % da gente sem trabalho; o teto de empregos por estado só os espalha. Desligada, o teto também corta empregos do país, e os países ricos começam com um sexto da gente parada.",
    ),
    (
        "jobs_follow_use",
        "A fábrica que vende menos do que pode fazer demite parte da equipe a cada mês.",
    ),
    (
        "laid_off_wait",
        "A fábrica só começa a demitir abaixo de 90 % de uso, e o demitido fica sem trabalho, contado como desempregado, até uma fábrica contratar de novo; a cada mês, 4 % dos que esperam desistem e vão para o trabalho de rua. Precisa da chave `jobs_follow_use`. Desligada, o demitido já está na rua no mesmo mês.",
    ),
    (
        "land_not_for_sale",
        "Em paz, a IA não assina tratado que entregue terra sua (estado, país libertado ou união) nem que renuncie a uma reivindicação sua, seja qual for o pagamento. Entre países em guerra nada muda. Desligada, a conta do tratado dá valor zero aos dois, e qualquer pagamento os compra.",
    ),
    (
        "land_price",
        "Com `land_not_for_sale`: em paz, a IA vende e compra colônia por 20 anos do que ela produz, e contrapropõe pedindo o que falta. Mandato da Liga, terra arrendada e o norte da Argélia não se vendem. Desligada, nenhuma terra está à venda.",
    ),
    (
        "last_plant_upkeep",
        "Todo janeiro o fundo do país paga, em bens e em obra, o desgaste do ano do último nível de cada tipo de fábrica enquanto ele dá lucro, e o que não paga se gasta; desligada, um nível único some inteiro 67 anos depois de feito.",
    ),
    (
        "law_by_years",
        "A lei de conscrição do país sem jogador só endurece depois de alguns anos seguidos de ameaça alta; com a ameaça baixa por alguns anos, o país desfaz um passo por vez, até a lei com que começou. Precisa da chave `ai_mobilise`. Desligada, um só janeiro de ameaça já muda a lei, e ela nunca volta atrás.",
    ),
    (
        "military_focus_in_time",
        "O país sem jogador que se arma só dirige a pesquisa a uma técnica militar quando ela já não custa mais por estar adiantada no tempo; sem nenhuma nessa situação, volta a estudar a ciência mais barata, civil ou militar. Precisa da chave `ai_mobilise`. Desligada, ele insiste na técnica militar mais barata da tabela, mesmo décadas antes da hora, e deixa as outras de lado.",
    ),
    (
        "launcher_range",
        "Cada lançador nuclear alcança tantos km a partir do país, das bases no exterior ou, o submarino, do mar; o equilíbrio conta só os que chegam à capital do outro lado.",
    ),
    (
        "ledger_record",
        "Cada linha do livro de dívidas entre governos guarda o que foi pago e perdoado, e a que acaba fica no registro.",
    ),
    (
        "life_start_1925",
        "Em 29 países com estatística da época, a expectativa de vida parte do número de 1925, e não do que o conforto, a escola e a comida dariam. Quem vivia mais do que a regra diz perde a vantagem em uma geração; quem vivia menos alcança a regra em cerca de 5 anos. Desligada, todos partem da vida que a regra dá.",
    ),
    (
        "lost_living",
        "Na política, conta como desempregado quem perdeu o sustento: na cidade, o demitido que ainda não achou outra vaga; no campo, a parte da renda que caiu abaixo do costume dos últimos anos. Só os movimentos leem essa conta. Desligada, vale a conta de antes.",
    ),
    (
        "lost_territory",
        "O território perdido desde 1925 e o povo do país no vizinho alimentam o movimento revisionista.",
    ),
    (
        "market_mood",
        "Quem compra ação tem humor: esperança ou medo, conforme a alta do ano, o lucro das fábricas, os outros países e a maioria. Depois de um susto a maioria pesa mais, e medo gera medo, até o susto passar. O humor só empurra o preço da ação. Precisa da chave `share_market`. Desligada, só a alta do último ano e o crédito movem o preço.",
    ),
    (
        "market_orders_trade",
        "O que o Estado compra, os bens das obras e a manutenção do capital entram na procura do comércio com as encomendas das fábricas e das famílias: a falta de ferramentas e máquinas das obras passa a ser procurada lá fora.",
    ),
    (
        "market_stock",
        "O bem estocável que não acha comprador fica guardado no mercado e volta à venda depois.",
    ),
    (
        "monuments",
        "O país que é dono do estado de um monumento da lista pode erguê-lo uma vez, como obra pública com custo e prazo próprios; a IA o faz dentro da janela histórica, em paz e com o dinheiro na mão. Desligada, nenhum monumento começa.",
    ),
    (
        "media",
        "Mede o alcance da imprensa, do rádio, da televisão e da internet em cada país.",
    ),
    (
        "media_effects",
        "O que a mídia faz: a livre acelera os movimentos, a do Estado os freia e esconde a pressão que sai no colapso, e a internet enfraquece a censura.",
    ),
    (
        "merchant_grievance",
        "Com o agravo do bloqueio ligado, o submarino que ataca o comércio afunda também os navios mercantes dos neutros, e cada mil toneladas afundadas aumentam o agravo do neutro contra quem atacou.",
    ),
    (
        "method_by_input_loss",
        "O método com insumo comprado abaixo da metade deixa de ser recusado quando a falta dos insumos custaria até um vigésimo da produção, cada insumo pela sua parte no valor do que a fábrica faz (valor de desenho): a falta de ferramentas não barra mais a construção.",
    ),
    (
        "migration_to_vacancy",
        "Os migrantes vão também para onde sobram vagas braçais: a parte das vagas de lavrador e de operário que ficou vazia multiplica (1 + 10 × vaga, valor de desenho) a vontade de sair do campo, a escolha da cidade de destino e a atração do país sobre quem vem de fora.",
    ),
    (
        "mothers_schooling_step",
        "A escola das mães segue a alfabetização qualquer que seja a distância entre as duas. Desligada, uma distância menor que 0,12 é arredondada para passo nenhum, e a escola das mães não sai do lugar no começo da subida nem chega ao fim dela.",
    ),
    (
        "founding_army",
        "O país que nasce durante a partida ganha exército aos poucos. A colônia que sai por acordo leva a parte dela, pela população, da tropa colonial da metrópole, com o equipamento. Depois, a cada janeiro entra uma turma, até a parcela mediana dos países com a mesma lei militar e dentro do que o orçamento paga; os recrutas chegam sem treino e sem equipamento. Desligada, só quem nasce de revolta tem tropa.",
    ),
    (
        "negotiation",
        "A mesa de negociação: o outro país responde às propostas, faz contrapropostas e pode denunciar acordos.",
    ),
    (
        "new_level_family_hours",
        "A fazenda nova escolhe o método pela conta da `family_hours_unpaid`: não conta salário para os camponeses parados que vão trabalhar nela. Só age com aquela chave.",
    ),
    (
        "no_army_no_orders",
        "Em paz, o país sem nenhuma tropa e sem encomenda de tropa não compra armas para o depósito, e a meta militar da IA dele desce a zero no ritmo de sempre. Em guerra a regra não vale: quem perdeu o exército continua podendo se rearmar. O que já está no depósito fica e se desgasta. Desligada, esse país gasta o teto militar inteiro em armas que ninguém usa.",
    ),
    (
        "peace_budget_gap",
        "Em paz, o gasto militar da IA fecha um terço da distância até a meta por ano, no mínimo meio ponto do PIB. Meio ponto sai das outras compras do Estado, como antes; o que passa disso é pago por imposto, revisto em janeiro, e por dívida no que faltar, com um teto de déficit que sobe com a ameaça e nunca passa do de guerra. Sem margem de imposto nem crédito, volta ao meio ponto. Precisa de `peace_budget_pace`. Desligada, meio ponto é o máximo para todos.",
    ),
    (
        "no_army_no_purchases",
        "Em paz, o país sem nenhuma tropa e sem encomenda de tropa não compra armas para o depósito, mas a meta militar da IA dele fica como estava: o dinheiro que não vira arma fica no Tesouro. Em guerra a regra não vale. Com `no_army_no_orders` também ligada, vale a outra, que leva a meta a zero. Desligada, esse país gasta o teto militar inteiro em armas que ninguém usa.",
    ),
    (
        "peace_budget_pace",
        "Em paz, o gasto militar da IA anda no ritmo que a regra dele diz: sobe até meio ponto do PIB por ano e desce um décimo da distância por mês. Precisa de `ai_budget`. Desligada, o passo do mês arredonda para zero: o gasto quase nunca sobe em paz e para de cair antes de chegar à meta.",
    ),
    (
        "occupation_resistance",
        "Na terra ocupada, parte do povo passa a apoiar a resistência, alguns pegam em armas e emboscam a guarnição do ocupante.",
    ),
    (
        "occupied_works",
        "As obras em terra ocupada ficam paradas até a terra voltar ao dono.",
    ),
    (
        "occupier_works",
        "O ocupante constrói ferrovias e estradas na terra que controla, pagas pelo tesouro dele, e elas ficam com a terra na paz.",
    ),
    (
        "officer_school",
        "O governo paga a escola de estado-maior com parte do orçamento militar, em serviços; a turma de oficiais sai mais depressa ou para, e um exército sem tradição funda uma.",
    ),
    (
        "opening_at_rest",
        "O mundo começa em 1925 com as obras e o fundo de investimento já no ritmo que as regras mantêm, em vez de abrir com um surto de obras que logo acaba.",
    ),
    (
        "overlord_defends",
        "O suserano defende o súdito: quando alguém exige terra do súdito ou o ataca, o suserano é chamado para o lado dele, como numa aliança defensiva, enquanto o vínculo durar.",
    ),
    (
        "own_input_fix",
        "Um método não fica proibido por falta de um insumo que ele mesmo produz: quando faltam ferramentas, a fábrica de ferramentas, que usa ferramentas, ainda pode ser construída e adotada.",
    ),
    (
        "own_food_is_income",
        "A comida que a família planta para si conta como renda, a preço de 1925: na tela do estado e na conta de quem perdeu o sustento no campo (chave `lost_living`). Nenhuma compra, imposto ou PIB muda. Desligada, só o dinheiro conta.",
    ),
    (
        "farm_wage_picks_method",
        "A fazenda escolhe o método, na troca e no nível novo, pelo que o campo pagou no país no último ano, e não pelo salário médio, que conta também a cidade. Não muda o que ninguém recebe. Desligada, toda fábrica e fazenda usa a média do país.",
    ),
    (
        "farm_by_land",
        "Em 1925, quem trabalha na terra tem fazenda, e a lavoura do estado é repartida entre eles: onde há muita gente, cada nível tem pouca terra e colhe pouco. Muda o mapa de 1925 e só vale para partida nova. Desligada, a maior parte dos camponeses dos países pobres começa fora das fazendas, e todo nível tem a mesma terra.",
    ),
    (
        "temperate_orchards",
        "Os climas oceânico e continental também têm pomar e horta em 1925, e a Alemanha, a Polônia ou o norte dos Estados Unidos plantam a própria fruta. Muda o mapa de 1925 e só vale para partida nova. Desligada, só os climas da banana e dos cítricos plantam, e esses países compram fora quase tudo o que comem.",
    ),
    (
        "farm_levels_put_back",
        "A fazenda que se gastou volta mais depressa: a cada mês, até um doze avos dos níveis que faltam na terra já aberta, se houver dinheiro para obras e camponeses sem fazenda. Só age com `farm_by_land`. Desligada, abre no máximo um nível de cada tipo por mês em cada estado.",
    ),
    (
        "hand_farms_last",
        "A fazenda tocada à mão não se gasta com o tempo: a família a mantém com o próprio trabalho. A que usa máquinas continua se gastando, e a que dá prejuízo continua fechando. Desligada, toda fazenda perde 1,5 % dos níveis por ano, como a fábrica.",
    ),
    (
        "first_levels_by_remainder",
        "Em 1925, quando arredondar país por país deixa menos de metade das fábricas que o mundo pede de um bem comerciável, a soma do mundo é arredondada e repartida pelos países com a maior fração. É o caso do adubo. Muda o mapa de 1925 e só vale para partida nova. Desligada, cada país arredonda sozinho, e um bem de que todos pedem só uma fração de fábrica começa quase sem nenhuma.",
    ),
    (
        "tractor_pace_by_gain",
        "As fazendas de trigo, milho, arroz e beterraba de um país passam ao trator aos poucos: a parte delas com trator sobe com os anos, e mais depressa onde o salário do campo é alto diante do preço da máquina, como nos estados americanos entre 1920 e 1959; onde o salário é baixo, quase não sobe. Os Estados Unidos começam com 7,4 % delas no trator; os outros países, com nenhuma, por falta de fonte. A que o governo manda trocar não espera. Vale para partida nova. Desligada, toda fazenda que ganharia um décimo a mais troca assim que há dinheiro.",
    ),
    (
        "trades_by_census",
        "Em 1925, a indústria e os serviços empregam cada um a parte dos trabalhadores que o censo do país dá a eles: os mesmos bens saem de mais ou de menos gente. Muda o mapa de 1925 e só vale para partida nova. Desligada, os dois têm a mesma produtividade, e o que o país compra decide quantos trabalham em cada um.",
    ),
    (
        "port_needs_coast",
        "Porto só se constrói em estado com costa de mar, seja da empresa do país, da estrangeira ou do Estado. O porto que já existe fica. Desligada, a costa só conta em 1925, e país sem mar, como a Suíça e a Hungria, chega a abrir porto.",
    ),
    (
        "own_plot_is_work",
        "Na política, o camponês que vive da própria roça deixa de contar como desempregado, e o operário que nenhuma fábrica emprega e vive de bicos na rua passa a contar; o camponês sem terra continua na conta. Só os movimentos leem essa conta. Desligada, todo camponês fora das fazendas conta como desempregado, e quem vive de bicos, não.",
    ),
    (
        "payment_within_cash",
        "Na mesa de negociação, um país só paga à vista o que tem em caixa mais um ano do déficit que a regra do orçamento admite (5 % do PIB, caindo a zero quando a dívida chega a 150 % do PIB); a IA que paga oferece até esse limite. Entre países em guerra não há limite. Desligada, o valor inteiro sai do Tesouro na assinatura, com ou sem caixa.",
    ),
    (
        "payments_settle",
        "O comércio e os pagamentos entre países mexem nas reservas de cada banco central.",
    ),
    (
        "peace_army_by_class",
        "O exército de paz cresce pela turma: uma lei de conscrição nova soma os recrutas que ela chama (a parte da turma vezes os meses de serviço), uma turma por ano, em vez de multiplicar de uma vez o exército de 1925.",
    ),
    (
        "peace_army_budget",
        "Com o exército de paz ligado, o tamanho de janeiro do exército de terra fica limitado aos homens cujo soldo e manutenção cabem em 2 % do PIB do ano anterior (valor de desenho), com o conscrito contado pelo soldo em dinheiro dele; quem já serve completa o tempo, e o corte só diminui a turma que entra.",
    ),
    (
        "peace_ask_wait",
        "Quem entra numa guerra espera as semanas entre dois pedidos de paz antes do primeiro, e a frente decide antes da mesa.",
    ),
    (
        "peace_dividend",
        "Quando o gasto militar cai, o dinheiro que sobra não vai à compra de bens do Estado: parte vira obras públicas e parte vira imposto menor, pela lei de propriedade do país, enquanto a queda é recente.",
    ),
    (
        "peace_of_the_war",
        "Só um tratado da própria guerra a encerra: assinado depois que ela começou, ou no mesmo dia se entrega o que a guerra exige. Desligada, qualquer tratado assinado pelos dois líderes nos últimos sete dias encerra a guerra, até um pacto anterior a ela.",
    ),
    (
        "peace_refill_by_class",
        "Com o exército de paz pela turma ligado, a entrada de recrutas de cada janeiro (a turma que sai e o que o exército cresce) fica limitada à parte da turma que a lei chama: um exército desfalcado pela guerra volta ao longo de anos, não num janeiro.",
    ),
    (
        "private_debt",
        "O que os bancos emprestam ao fundo de investimento vira dívida, com juro e prazo, que o fundo paga de volta aos poupadores; a deflação aumenta o peso dela. Cada país começa 1925 com uma dívida que cresce com a renda por pessoa.",
    ),
    (
        "radium",
        "As minas de urânio trabalham pelo rádio, que os hospitais compram, e o urânio sai como subproduto.",
    ),
    (
        "rail_by_line",
        "As ferrovias de 1925 têm o tamanho do que as linhas carregavam, e o resto do transporte vai por carroça, tropa e barco.",
    ),
    (
        "relations",
        "Mede o poder, a ameaça e a hostilidade entre os países, só para leitura: nenhuma decisão da IA ainda depende disso.",
    ),
    (
        "reputation",
        "Cada país guarda a reputação dos acordos que quebrou, que pesa na mesa de negociação.",
    ),
    (
        "reserve_cohorts",
        "A reserva militar por turma: quem termina o serviço entra na reserva, perde treino com o tempo e a mobilização chama os mais novos primeiro.",
    ),
    (
        "scorched_earth",
        "O jogador pode mandar queimar, ao recuar, as fábricas, as minas e a energia da terra que vai perder; quem a toma recebe terra devastada.",
    ),
    (
        "born_volunteers",
        "Independência (decisão LM1): o país que nasce de uma separação começa com exército voluntário, e não com a lei de conscrição da antiga metrópole; a IA endurece a lei se a ameaça durar. Desligada, ele herda a lei da metrópole.",
    ),
    (
        "secession_debt",
        "Independência (decisão NLD3): na separação, a dívida pública da metrópole se reparte pela renda de todos os estados que saem, colônias incluídas, como a Indonésia na Mesa Redonda de 1949; desligada, a colônia nasce sem dívida.",
    ),
    (
        "secession_trade",
        "Independência (decisão NLD2): o país novo e a antiga metrópole compram um do outro como de casa na separação, e a preferência cai em linha reta até zero em 25 anos (preferências da Commonwealth, zona do franco). Precisa de `trade_gross` e `trade_by_pair`.",
    ),
    (
        "seed_state_budget",
        "A semente dimensiona as fábricas para o orçamento de bens do Estado da primeira semana, com o déficit que a regra da dívida permite: papel, remédios e serviços não começam 1925 em falta.",
    ),
    (
        "resettlement",
        "Na guerra colonial, o jogador pode mudar o povo do campo de um estado para aldeias guardadas: a guerrilha recruta menos ali, mas custa dinheiro, mata gente nos campos e faz o país novo ganhar apoio.",
    ),
    (
        "revisionist_drive",
        "O apoio ao movimento revisionista empurra a IA a se armar: soma-se ao impulso que sobe a lei de conscrição, o serviço e a pesquisa militar.",
    ),
    (
        "rival_aid",
        "Na guerra colonial, o país sem jogador mais hostil à metrópole manda armas do próprio estoque aos irregulares do país novo e pressiona a metrópole, cujo apoio à guerra cai; ele nunca entra na guerra.",
    ),
    (
        "savings_follow_people",
        "Quem troca de profissão, de estado ou veste a farda leva a sua parte da poupança do grupo que deixa para o grupo em que entra, e a soma do país não muda; desligada, a poupança de cada grupo cresce ou encolhe com o tamanho dele, o que cria e destrói dinheiro.",
    ),
    (
        "schooling",
        "A escola por turma e por nível, e a campanha de alfabetização de adultos.",
    ),
    (
        "schools_on_account",
        "O país pobre começa uma escola que a verba de ensino do mês não paga inteira, se ela custar até 24 meses dessa verba, uma de cada vez, e paga conforme a obra anda; desligada, a escola só começa quando a verba de um único mês paga a obra toda, e muitos países nunca abrem nenhuma.",
    ),
    (
        "share_market",
        "Cada país tem um preço das ações: a alta dos últimos doze meses e o empréstimo para comprar puxam o preço, e o teto do empréstimo e o juro o viram. A queda conta como perda dos investidores, dos bancos que emprestaram e das famílias que têm ação. Precisa de `confidence`. Desligada, nenhuma ação tem preço.",
    ),
    (
        "seed_state_split",
        "A semente compra o que o Estado compra na semana 1: primeiro o que as forças de 1925 consomem, depois o resto do orçamento militar, e os bens civis com o que sobra, pelos pesos da cesta.",
    ),
    (
        "self_rule_by_bond",
        "Independência (decisão I2): o governo próprio que a metrópole concede vale para as colônias do mesmo tipo de vínculo (colônia da coroa, protetorado, mandato, território integrado), e não para todas pela lei.",
    ),
    (
        "self_rule_literacy",
        "Independência (decisão I1): o governo próprio freia o movimento de independência sem apagá-lo; o limite da condição de governo próprio da causa sobe com a alfabetização da colônia.",
    ),
    (
        "shadow_ai",
        "A IA pesa, todo mês, que exigências faria, quem cederia e quem declararia guerra, e só anota: nada muda no mundo.",
    ),
    (
        "shop_staff_by_census",
        "Metade dos escriturários das lojas de 1925 passa a ser gente de braço (entregador, carregador, ajudante), com a mesma equipe no total. Desligada, quase toda a equipe da loja é de escriturários.",
    ),
    (
        "signed_treaties_enter",
        "O tratado já assinado em 1º de janeiro de 1925, mas ainda sem valer, entra em vigor na sua data. No cenário é só o das Nove Potências, em agosto de 1925: as oito potências prometem não atacar a China e consultar as outras, e nenhuma promete defendê-la. Tratado assinado depois não entra sozinho. Precisa de `treaties_in_force`. Desligada, ele nunca entra.",
    ),
    (
        "small_market_wage_floor",
        "Um país pequeno demais para ter salário próprio usa o menor salário dos outros.",
    ),
    (
        "split_nontradeables",
        "Independência (decisão NLD1): os bens que não viajam (serviços, finanças, construção, telecomunicações e a eletricidade depois da rede nacional) fecham a conta separados na metrópole e nas colônias de cada mercado; o que sobra serve as compras do Estado e as obras. Desligada, fecham no mercado inteiro.",
    ),
    (
        "split_state_buyers",
        "Independência (decisão NLD1b): com `split_nontradeables`, a demanda das compras do Estado, das obras e da manutenção pesa no preço da metrópole e no das colônias pela renda de cada parte; desligada, pela oferta de cada parte. Nos dois casos, essas compras usam a sobra das duas partes juntas.",
    ),
    (
        "state_firm_profit_once",
        "O lucro da empresa do Estado vai ao Tesouro sem sair também do fundo de investimento do país, e o prejuízo dela não engorda o fundo. Desligada, o fundo perde toda semana o que essas empresas lucram e ganha o que elas perdem.",
    ),
    (
        "staple_farms_switch_if_sold",
        "A fazenda de trigo, milho ou arroz só troca de método por conta própria onde o país usa e vende pelo menos 90 % do que essas fazendas podem colher, a mesma barra da fazenda nova. Desligada, ela se moderniza mesmo com a colheita sem comprador.",
    ),
    (
        "state_industry",
        "O governo constrói fábricas: os níveis que o Tesouro pagou são do Estado, e o lucro ou o prejuízo deles vai ao Tesouro.",
    ),
    (
        "supply_path",
        "O que chega à frente é o que o caminho desde a capital leva, pelo transporte de cada estado.",
    ),
    (
        "switch_by_level",
        "A fazenda ou a fábrica troca de método nível por nível, e cada nível só muda quando a máquina dele é entregue. Desligada, o estado inteiro muda no dia em que encomenda as máquinas.",
    ),
    (
        "switch_by_real_loss",
        "A fazenda ou a fábrica que dá prejuízo troca de método quando o outro perde claramente menos. Desligada, ela só troca quando o outro dá lucro.",
    ),
    (
        "taxes_climb_back",
        "O imposto que baixou por sobra de caixa volta. O caixa se compara com a receita que as alíquotas históricas dariam, e quando ele cai ao nível da reserva a correção sobe 0,05 por ano até a carga histórica. Desligada, ele se compara com a receita já cortada, e o imposto fica baixo.",
    ),
    (
        "taxes_come_down",
        "O imposto que subiu acima da carga histórica desce 0,05 por ano até ela quando o juro está barato, a dívida é pequena e o caixa chegou à reserva. Desligada, ele só desce com o caixa bem acima da reserva, e a obra pública quase nunca deixa sobrar tanto.",
    ),
    (
        "threat_orders",
        "A IA encomenda navios e aviões com uma parte da sobra do orçamento militar que cresce com a ameaça que ela sente.",
    ),
    (
        "tractor_cost_by_source",
        "A fazenda com trator gasta por ano a máquina e o combustível que os levantamentos dos EUA nos anos 50 acharam, na medida da terra que trabalha. Desligada, a máquina e o combustível custam quase nada.",
    ),
    (
        "tractor_hands_by_source",
        "A fazenda que troca o animal pelo trator dispensa 24 % dos braços, a mediana dos levantamentos. Desligada, dispensa 54 %.",
    ),
    (
        "tractor_harvest_by_source",
        "O trator sozinho poupa braço, mas não aumenta a colheita: só o adubo e a semente aumentam. Desligada, ele traz 30 % de colheita a mais.",
    ),
    (
        "trade_by_pair",
        "Cada comprador escolhe de quem compra pelo custo de chegada.",
    ),
    (
        "trade_gross",
        "Cada país compra de fora uma parte do que também produz, não só o que falta.",
    ),
    (
        "training_by_class",
        "Com a qualidade de 1925, o treino do exército melhora ao longo dos anos em vez de encher em poucos meses. Cada país tem um padrão de treino, que anda uma vez por ano, na medida da turma que entra. O limite é a alfabetização dos recrutas, e os homens de carreira treinam por inteiro. O ritmo é o orçamento militar por soldado: sem verba, a turma nova sai como a antiga. Precisa de `forces_1925_quality`. Desligada, todo exército chega ao treino cheio em meses.",
    ),
    (
        "treaties_in_force",
        "Os tratados de 1925 valem como acordos: chamam aliados para as crises e a quebra fica registrada.",
    ),
    (
        "treaty_terms",
        "Os acordos de 1925 acabam na data que já estava marcada ou prometida quando o jogo começa: as ocupações da Nicarágua e do Ruhr em 1925, a da Renânia e a união aduaneira do Sarre em 1935. O fim que a história só decidiu depois não entra. Precisa de `treaties_in_force`. Desligada, eles duram até alguém os denunciar.",
    ),
    (
        "umbrella_direction",
        "Na guerra que o país declara, ou na crise em que exige, a bomba do aliado que só o defende não conta no equilíbrio; contam os aliados que entram no ataque. O guarda-chuva vale para quem é atacado.",
    ),
    (
        "unemployment_law_apart",
        "O seguro-desemprego vira um grupo de leis próprio, separado da previdência, que fica só com a aposentadoria. Cada país começa com a lei que tinha em 1925, e um movimento próprio pede o seguro obrigatório. O auxílio ainda não é pago a ninguém: por enquanto só a política muda.",
    ),
    (
        "union_services",
        "Em uma união aduaneira, serviços e finanças também se negociam entre os países.",
    ),
    (
        "upkeep_replaces_wear",
        "Todo mês, antes de obra nova, o fundo do país paga o desgaste das fábricas e fazendas privadas que dão lucro, até onde vai o caixa, e o que não paga se gasta. Desligada, o fundo gasta 3 % do saldo por semana numa manutenção que não conserta nada, e tudo se gasta em janeiro.",
    ),
    (
        "wage_by_scarcity",
        "O salário sobe com a escassez de mãos: a parte das vagas braçais vazias do estado multiplica (1 + 10 × vaga, valor de desenho) a fatia do salário no valor adicionado, até 95 %; o investimento e a troca de método leem esse salário, e a fábrica nova pode tirar braços das outras enquanto a vaga do estado fica abaixo de 5 %.",
    ),
    (
        "war",
        "A guerra em terra: frentes, combate, avanço e controle do território.",
    ),
    (
        "war_economy",
        "A economia de guerra: fábricas civis de bens próximos passam meses em conversão e viram fábricas militares, e voltam na paz.",
    ),
    (
        "war_memory",
        "A memória da guerra: o país lembra os mortos e a terra ocupada por um inimigo; a lembrança some com a geração que viveu a guerra e pesa na hostilidade e no revisionismo.",
    ),
    (
        "warhead_cap",
        "O jogador fixa um teto de ogivas, e o programa nuclear para de encomendar quando o estoque chega a ele.",
    ),
];

/// The pt-BR names of the `.ftl` files: `key = value` lines.
fn names(root: &Path) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let dir = root.join("assets/i18n/pt-BR");
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "ftl"))
        .collect();
    files.sort();
    for f in files {
        for line in std::fs::read_to_string(&f).unwrap().lines() {
            if line.starts_with(' ') || line.starts_with('#') {
                continue;
            }
            if let Some((k, v)) = line.split_once(" = ") {
                out.insert(k.trim().to_string(), v.trim().to_string());
            }
        }
    }
    out
}

struct Ref {
    data: GameData,
    names: BTreeMap<String, String>,
    /// Goods, methods (`building.method`) and technologies that exist only with a switch on.
    gated: BTreeMap<String, &'static str>,
}

impl Ref {
    fn name(&self, prefix: &str, key: &str) -> String {
        self.names
            .get(&format!("{prefix}-{key}"))
            .cloned()
            .unwrap_or_else(|| format!("`{key}`"))
    }

    fn mark(&self, item: &str) -> String {
        self.gated
            .get(item)
            .map(|s| format!(" (só com a chave `{s}`)"))
            .unwrap_or_default()
    }
}

fn catalogue_items(d: &GameData) -> Vec<String> {
    let cat = &d.catalogue;
    let mut out: Vec<String> = cat
        .goods
        .iter()
        .map(|g| format!("good:{}", g.key))
        .collect();
    for b in &cat.buildings {
        for m in &b.methods {
            out.push(format!("method:{}.{}", b.key, m.key));
        }
    }
    if let Some(t) = &d.tree {
        out.extend(t.techs.iter().map(|t| format!("tech:{}", t.key)));
    }
    out
}

/// The data with every catalogue switch on (all items, in catalogue order), and which switch
/// each item beyond the shipped data needs.
fn load() -> Ref {
    let root = root();
    let base = GameData::load(&root).unwrap();
    let all = GameData::load_with(&root, &CATALOGUE_SWITCHES.join(",")).unwrap();
    let have: std::collections::BTreeSet<String> = catalogue_items(&base).into_iter().collect();
    let mut gated = BTreeMap::new();
    for sw in CATALOGUE_SWITCHES {
        let one = GameData::load_with(&root, sw).unwrap();
        for item in catalogue_items(&one) {
            if !have.contains(&item) {
                gated.insert(item.split_once(':').unwrap().1.to_string(), *sw);
            }
        }
    }
    for item in catalogue_items(&all) {
        let key = item.split_once(':').unwrap().1;
        assert!(
            have.contains(&item) || gated.contains_key(key),
            "{item} exists only with the switches on, but no switch of CATALOGUE_SWITCHES alone \
             brings it: add the switch to the list"
        );
    }
    Ref {
        data: all,
        names: names(&root),
        gated,
    }
}

fn fixed(x: laplace_schelling::Fixed) -> String {
    let v = x.to_f64_lossy();
    if (v - v.round()).abs() < 1e-9 {
        format!("{v:.0}")
    } else {
        let s = format!("{v:.3}");
        s.trim_end_matches('0')
            .trim_end_matches('.')
            .replace('.', ",")
    }
}

const HEADER: &str = "<!-- Página gerada de `data/` por `crates/bf-sim/tests/wiki_reference.rs`. Não edite à mão: \
regere com `BF_BLESS=1 cargo test -p bf-sim --test wiki_reference`. -->\n\n";

fn goods_page(r: &Ref) -> String {
    let mut s = String::from(HEADER);
    s.push_str("# Bens\n\nNa ordem do catálogo. Preço-base em dólares internacionais de 2011 por unidade.\n\n");
    s.push_str("| Bem | Chave | Categoria | Preço-base | Desde | Comércio | Estocável |\n|---|---|---|---|---|---|---|\n");
    for g in &r.data.catalogue.goods {
        let trade = if g.local {
            "local"
        } else if g.tradable {
            "entre países"
        } else {
            "não"
        };
        let stock = g
            .stock
            .map(|(w, f)| format!("até {w} semanas, piso {} do preço-base", fixed(f)))
            .unwrap_or_else(|| "—".into());
        writeln!(
            s,
            "| {}{} | `{}` | {} | {} | {} | {} | {} |",
            r.name("good", &g.key),
            r.mark(&g.key),
            g.key,
            r.name("good-category", &g.category),
            fixed(g.base_price),
            g.available_from,
            trade,
            stock
        )
        .unwrap();
    }
    s
}

fn buildings_page(r: &Ref) -> String {
    let cat = &r.data.catalogue;
    let tree = r.data.tree.as_deref();
    let mut s = String::from(HEADER);
    s.push_str("# Prédios e métodos\n\nNa ordem do catálogo. Insumos, produtos e empregos por nível e por semana, na produtividade 1.\n");
    let good = |g: u16| r.name("good", &cat.goods[usize::from(g)].key);
    for (bi, b) in cat.buildings.iter().enumerate() {
        let mut marks = Vec::new();
        if b.public {
            marks.push("público");
        }
        if b.state_firm {
            marks.push("empresa do Estado");
        }
        if b.informal {
            marks.push("informal");
        }
        if b.traditional {
            marks.push("tradicional: só o arranjo de 1925 com a chave `rail_by_line`");
        }
        writeln!(
            s,
            "\n## {} (`{}`)\n\n{}{}\n",
            r.name("building", &b.key),
            b.key,
            r.name("building-group", &b.group),
            if marks.is_empty() {
                String::new()
            } else {
                format!(" · {}", marks.join(" · "))
            }
        )
        .unwrap();
        s.push_str("| Método | Desde | Insumos | Produtos | Empregos |\n|---|---|---|---|---|\n");
        for (mi, m) in b.methods.iter().enumerate() {
            let since = tree
                .and_then(|t| t.method_tech.get(bi)?.get(mi).copied().flatten())
                .map(|t| {
                    let tk = &tree.unwrap().techs[usize::from(t)].key;
                    format!("com {}", r.name("tech", tk))
                })
                .unwrap_or_else(|| m.available_from.to_string());
            let list = |xs: &[(u16, laplace_schelling::Fixed)]| {
                if xs.is_empty() {
                    "—".to_string()
                } else {
                    xs.iter()
                        .map(|(g, q)| format!("{} {}", good(*g), fixed(*q)))
                        .collect::<Vec<_>>()
                        .join(", ")
                }
            };
            let jobs = m
                .jobs
                .iter()
                .map(|(p, n)| {
                    format!(
                        "{} {n}",
                        r.name("profession", bf_sim::economy::PROFESSIONS[usize::from(*p)])
                    )
                })
                .collect::<Vec<_>>()
                .join(", ");
            writeln!(
                s,
                "| {}{} | {} | {} | {} | {} |",
                r.name("method", &m.key),
                r.mark(&format!("{}.{}", b.key, m.key)),
                since,
                list(&m.inputs),
                list(&m.outputs),
                jobs
            )
            .unwrap();
        }
    }
    s
}

fn techs_page(r: &Ref) -> String {
    let cat = &r.data.catalogue;
    let Some(tree) = r.data.tree.as_deref() else {
        return String::from(HEADER);
    };
    let mut s = String::from(HEADER);
    s.push_str("# Tecnologias\n\nPor era, na ordem da árvore. Datas históricas: demonstrada é a primeira vez que funcionou em algum lugar, industrial a primeira produção em escala. Produtividade e efeitos no estágio difundido (metade no industrial).\n");
    for (era, start) in bf_sim::research::ERAS.iter().enumerate() {
        let techs: Vec<_> = tree
            .techs
            .iter()
            .filter(|t| usize::from(t.era) == era)
            .collect();
        if techs.is_empty() {
            continue;
        }
        if era == 0 {
            s.push_str("\n## Antes de 1925\n\n");
        } else {
            writeln!(s, "\n## Era {era} (desde {start})\n").unwrap();
        }
        s.push_str("| Tecnologia | Campo | Demonstrada / industrial | Requer | Libera | Produtividade | Efeitos |\n|---|---|---|---|---|---|---|\n");
        for t in techs {
            let requires = t
                .requires
                .iter()
                .map(|q| r.name("tech", &tree.techs[usize::from(*q)].key))
                .collect::<Vec<_>>()
                .join(", ");
            let mut frees = Vec::new();
            if !t.goods.is_empty() {
                frees.push(format!(
                    "bens: {}",
                    t.goods
                        .iter()
                        .map(|g| r.name("good", &cat.goods[usize::from(*g)].key))
                        .collect::<Vec<_>>()
                        .join(", ")
                ));
            }
            if !t.methods.is_empty() {
                frees.push(format!(
                    "métodos: {}",
                    t.methods
                        .iter()
                        .map(|(b, m)| {
                            let bd = &cat.buildings[usize::from(*b)];
                            r.name("method", &bd.methods[usize::from(*m)].key)
                        })
                        .collect::<Vec<_>>()
                        .join(", ")
                ));
            }
            let productivity = t
                .productivity
                .iter()
                .map(|(g, v)| format!("{} +{}", r.name("building-group", g), pct(*v)))
                .collect::<Vec<_>>()
                .join(", ");
            let effects = t
                .effects
                .iter()
                .map(|(e, v)| {
                    let key = bf_sim::research::EFFECTS[usize::from(*e)];
                    r.names.get(&format!("research-effect-{key}")).map_or_else(
                        || format!("`{key}` {}", pct(*v)),
                        |x| x.replace("{ $pct }", &pct(*v)),
                    )
                })
                .collect::<Vec<_>>()
                .join(", ");
            let dash = |x: String| if x.is_empty() { "—".to_string() } else { x };
            writeln!(
                s,
                "| {}{}{} | {} | {} / {} | {} | {} | {} | {} |",
                r.name("tech", &t.key),
                r.mark(&t.key),
                if t.programme_only {
                    " (só com programa nuclear)"
                } else {
                    ""
                },
                r.name("tech-field", bf_sim::research::FIELDS[usize::from(t.field)]),
                t.demonstrated,
                t.industrialized,
                dash(requires),
                dash(frees.join("; ")),
                dash(productivity),
                dash(effects)
            )
            .unwrap();
        }
    }
    s
}

fn pct(per_mille: u16) -> String {
    let v = f64::from(per_mille) / 10.0;
    if (v - v.round()).abs() < 1e-9 {
        format!("{v:.0} %")
    } else {
        format!("{v:.1} %").replace('.', ",")
    }
}

fn switches_page(root: &Path) -> String {
    let mut s = String::from(HEADER);
    s.push_str("# Chaves de regra\n\nCada regra nova entra desligada, com o jogo igual ao de antes; ligar é outra decisão, medida contra a faixa (`docs/wiki/principios.md`). O estado é o de `data/rules.ron`.\n\n");
    s.push_str("| Chave | Estado | O que faz |\n|---|---|---|\n");
    let text = std::fs::read_to_string(root.join("data/rules.ron")).unwrap();
    for name in Switches::NAMES {
        let line = SWITCHES
            .iter()
            .find(|(k, _)| k == name)
            .map(|x| x.1)
            .unwrap_or_else(|| panic!("the switch {name} has no sentence in SWITCHES"));
        let on = text
            .lines()
            .find(|l| l.trim_start().starts_with(&format!("{name}:")))
            .is_some_and(|l| l.contains("true"));
        writeln!(
            s,
            "| `{name}` | {} | {line} |",
            if on { "ligada" } else { "desligada" }
        )
        .unwrap();
    }
    s
}

fn laws_page(r: &Ref) -> String {
    use bf_sim::politics::{CATEGORIES, EFFECTS};
    let mut s = String::from(HEADER);
    s.push_str("# Leis e efeitos\n\nPor categoria e grupo, na ordem do catálogo. Cada efeito em milésimos: os que multiplicam (alcance da migração, tetos de imposto) valem sobre 1.000; os que somam se somam entre as leis em vigor.\n");
    let Some(p) = r.data.politics.as_deref() else {
        return s;
    };
    for (ci, cat) in CATEGORIES.iter().enumerate() {
        writeln!(s, "\n## {}\n", r.name("law-category", cat)).unwrap();
        for g in p.groups.iter().filter(|g| usize::from(g.category) == ci) {
            writeln!(
                s,
                "### {} (`{}`){}\n",
                r.name("law-group", &g.key),
                g.key,
                if g.colonial { " · colonial" } else { "" }
            )
            .unwrap();
            s.push_str("| Lei | Efeitos |\n|---|---|\n");
            for &l in &g.laws {
                let law = &p.laws[usize::from(l)];
                let effects = law
                    .effects
                    .iter()
                    .map(|(e, v)| {
                        format!("{} {v}", r.name("law-effect", EFFECTS[usize::from(*e)].key))
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                writeln!(
                    s,
                    "| {} (`{}`){} | {} |",
                    r.name("law", &law.key),
                    law.key,
                    if law.targeted {
                        " · dirigida a comunidades"
                    } else {
                        ""
                    },
                    if effects.is_empty() {
                        "—".to_string()
                    } else {
                        effects
                    }
                )
                .unwrap();
            }
            s.push('\n');
        }
    }
    s
}

fn movements_page(r: &Ref) -> String {
    use bf_sim::politics::{Among, Bound, EFFECTS, GoalRef, INDICATORS, Measure};
    let mut s = String::from(HEADER);
    s.push_str("# Movimentos\n\nNa ordem do catálogo. Um movimento cresce quando todas as condições valem (a mais fraca dá o ritmo), em milésimos de quem ele recruta por ano, e perde metade do apoio a cada tantos anos sem causa.\n\n");
    s.push_str("| Movimento | Quer | Onde | Quem recruta | Condições | Crescimento | Meia-vida |\n|---|---|---|---|---|---|---|\n");
    let Some(p) = r.data.politics.as_deref() else {
        return s;
    };
    for m in &p.movements {
        let goal = match m.goal {
            GoalRef::Law(l) => r.name("law", &p.laws[usize::from(l)].key),
            GoalRef::Independence => "independência".to_string(),
            GoalRef::Revision => "revisão das fronteiras".to_string(),
            GoalRef::Peace => "a paz".to_string(),
        };
        let among = match m.among {
            Among::Everyone => "metrópole",
            Among::Colonies => "colônias",
            Among::Targeted => "comunidade visada",
        };
        let who = if m.professions.is_empty() {
            "todos".to_string()
        } else {
            m.professions
                .iter()
                .map(|(q, share)| {
                    format!(
                        "{} {}",
                        r.name("profession", bf_sim::economy::PROFESSIONS[usize::from(*q)]),
                        pct(*share)
                    )
                })
                .collect::<Vec<_>>()
                .join(", ")
        };
        let cause = m
            .cause
            .iter()
            .map(|(measure, bound)| {
                let what = match measure {
                    Measure::Indicator(i) => r.name("indicator", INDICATORS[usize::from(*i)].key),
                    Measure::Effect(e) => r.name("law-effect", EFFECTS[usize::from(*e)].key),
                };
                match bound {
                    Bound::AtLeast(v) => format!("{what} ≥ {v}"),
                    Bound::AtMost(v) => format!("{what} ≤ {v}"),
                }
            })
            .collect::<Vec<_>>()
            .join("; ");
        writeln!(
            s,
            "| {} (`{}`) | {goal} | {among} | {who} | {cause} | {} por ano | {} anos |",
            r.name("movement", &m.key),
            m.key,
            m.growth,
            m.persistence
        )
        .unwrap();
    }
    s
}

fn forces_page(r: &Ref) -> String {
    use bf_sim::war::catalogue::{Domain, Role};
    let mut s = String::from(HEADER);
    s.push_str("# Forças: tipos e gerações\n\nNa ordem do catálogo. Um elemento é mil homens em terra, um navio no mar, uma aeronave no ar, uma arma ou lançador no estratégico. Equipamento por elemento; manutenção por elemento e por semana; papéis em milésimos da força do elemento.\n");
    let Some(w) = r.data.war.as_ref() else {
        return s;
    };
    let cat = &r.data.catalogue;
    let tree = r.data.tree.as_deref();
    let mil = &w.military;
    let good = |g: u16| r.name("good", &cat.goods[usize::from(g)].key);
    let role_name = |role: Role| match role {
        Role::Gun => "canhão",
        Role::Torpedo => "torpedo",
        Role::Asw => "antissubmarino",
        Role::AntiAir => "antiaéreo",
        Role::Mine => "minas",
        Role::AirToAir => "ar-ar",
        Role::GroundAttack => "ataque ao solo",
        Role::Strategic => "estratégico",
        Role::AntiShip => "antinavio",
        Role::Recon => "reconhecimento",
        Role::Engineering => "engenharia",
    };
    for t in &mil.types {
        let domain = match t.domain {
            Domain::Land => "Terra",
            Domain::Sea => "Mar",
            Domain::Air => "Ar",
            Domain::Strategic => "Estratégico",
        };
        writeln!(
            s,
            "\n## {} (`{}`)\n\n{domain}{}\n",
            r.name("unit", &t.key),
            t.key,
            if t.submerged { " · submerso" } else { "" }
        )
        .unwrap();
        s.push_str("| Geração | Requer | Tamanho | Equipamento | Manutenção | Treino | Papéis |\n|---|---|---|---|---|---|---|\n");
        for (gi, g) in t.generations.iter().enumerate() {
            let requires = g
                .requires
                .iter()
                .filter_map(|q| tree.and_then(|tr| tr.techs.get(usize::from(*q))))
                .map(|tech| r.name("tech", &tech.key))
                .collect::<Vec<_>>()
                .join(", ");
            let mut size = Vec::new();
            if g.men > 0 {
                size.push(format!("{} homens", g.men));
            }
            if g.tonnage > 0 {
                size.push(format!("{} t", g.tonnage));
            }
            if g.aircraft > 0 {
                size.push(format!("{} aeronaves", g.aircraft));
            }
            if g.cargo_t > 0 {
                size.push(format!("{} t de carga", g.cargo_t));
            }
            if g.yield_kt > 0 {
                size.push(format!("{} kt", g.yield_kt));
            }
            let list = |xs: &[(u16, laplace_schelling::Fixed)]| {
                if xs.is_empty() {
                    "—".to_string()
                } else {
                    xs.iter()
                        .map(|(g, q)| format!("{} {}", good(*g), fixed(*q)))
                        .collect::<Vec<_>>()
                        .join(", ")
                }
            };
            let roles = Role::ALL
                .iter()
                .filter(|role| g.role(**role) > 0)
                .map(|role| format!("{} {}", role_name(*role), g.role(*role)))
                .collect::<Vec<_>>()
                .join(", ");
            let dash = |x: String| if x.is_empty() { "—".to_string() } else { x };
            writeln!(
                s,
                "| {} | {} | {} | {} | {} | {} semanas | {} |",
                gi + 1,
                dash(requires),
                dash(size.join(", ")),
                list(&g.equipment),
                list(&g.upkeep),
                g.training_weeks,
                dash(roles)
            )
            .unwrap();
        }
    }
    s
}

fn readme() -> String {
    let mut s = String::from(HEADER);
    s.push_str("# Referência dos dados\n\nPáginas geradas dos arquivos de `data/` e dos nomes de `assets/i18n/pt-BR/`; o teste `wiki_reference` falha no CI quando estão desatualizadas.\n\n");
    s.push_str("- [Bens](bens.md)\n- [Prédios e métodos](predios.md)\n- [Tecnologias](tecnologias.md)\n- [Leis e efeitos](leis.md)\n- [Movimentos](movimentos.md)\n- [Forças: tipos e gerações](forcas.md)\n- [Chaves de regra](chaves.md)\n");
    s
}

#[test]
fn the_reference_pages_match_the_data() {
    let root = root();
    let r = load();
    let pages = [
        ("README.md", readme()),
        ("bens.md", goods_page(&r)),
        ("predios.md", buildings_page(&r)),
        ("tecnologias.md", techs_page(&r)),
        ("leis.md", laws_page(&r)),
        ("movimentos.md", movements_page(&r)),
        ("forcas.md", forces_page(&r)),
        ("chaves.md", switches_page(&root)),
    ];
    let dir = root.join("docs/wiki/referencia");
    let bless = std::env::var_os("BF_BLESS").is_some();
    if bless {
        std::fs::create_dir_all(&dir).unwrap();
    }
    for (file, page) in pages {
        let path = dir.join(file);
        if bless {
            std::fs::write(&path, &page).unwrap();
            continue;
        }
        // Git on Windows may check the pages out with CRLF line ends.
        let old = std::fs::read_to_string(&path)
            .unwrap_or_default()
            .replace("\r\n", "\n");
        if old != page {
            let line = old
                .lines()
                .zip(page.lines())
                .position(|(a, b)| a != b)
                .unwrap_or(old.lines().count().min(page.lines().count()));
            panic!(
                "docs/wiki/referencia/{file} is out of date with the data (first difference at line {}): \
                 run BF_BLESS=1 cargo test -p bf-sim --test wiki_reference",
                line + 1
            );
        }
    }
}

#[test]
fn every_switch_has_a_sentence() {
    for name in Switches::NAMES {
        assert!(
            SWITCHES.iter().any(|(k, _)| k == name),
            "the switch {name} has no sentence for the wiki (SWITCHES in tests/wiki_reference.rs)"
        );
    }
}

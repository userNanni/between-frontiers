# Forças armadas (fase 5, fatia A).

gov-tab-forces = Forças
forces-none = Sem forças armadas carregadas.
forces-basis = O Estado repõe o equipamento aos poucos. Em paz, a verba que sobra moderniza parte das tropas toda semana, e o restante abastece o depósito. Unidades sem equipamento recorrem primeiro ao depósito. O treino sobe toda semana, até ficar completo.
forces-reading-month = Leitura mensal: { $month } de { $year }.
forces-reading-week = Leitura semanal: semana de { $date }.
forces-summary = Resumo
forces-men = Homens em serviço, em todas as forças
forces-men-home = Terra, na metrópole
forces-men-raised = Encomendados
forces-men-colonial = Colônias
forces-men-called = Reservistas chamados
forces-men-sea = Marinha
forces-men-air = Aviação
forces-men-strategic = Forças estratégicas
forces-reserve = Reserva treinada
forces-share = Tamanho em paz: parcela dos homens em idade de serviço (fixada em janeiro)
forces-goods = Bens das forças
forces-goods-value = { $week } por semana ({ $gdp } do PIB por ano)
forces-peace = Em paz: a reserva fica em casa.
forces-war-unmobilized = Em guerra, sem mobilização: a reserva fica em casa.
forces-mobilizing = Mobilização em curso: { $reported } reservistas de farda, { $home } ainda em casa.
forces-units = Tipos
forces-col-unit = Tipo
forces-depot = Reserva de guerra em depósito
forces-col-generation = Geração
forces-col-domain = Domínio
forces-col-size = Elementos
forces-col-men = Homens
forces-col-equipment = Equipamento
forces-col-training = Treino
forces-called-up = { $unit } (reservistas)
forces-decision-hint = Para mobilizar a reserva, abra Agendas e confirme a convocação. Para dissolver unidades, escolha uma quantidade inteira e confirme.
forces-decision-hint-levels = Para dissolver unidades, escolha uma quantidade inteira e confirme.
levels-title = Nível de mobilização
levels-col-level = Nível
levels-col-men = Reservistas, até
levels-col-power = Poder em terra
levels-col-cost = Custo por ano (estimativa)
levels-col-cap = Teto de gasto militar
levels-name-0 = 0. Só o exército em serviço
levels-name-1 = 1. Parcial
levels-name-2 = 2. Ampla
levels-name-3 = 3. Geral
levels-now = { $level } (em vigor)
levels-cap = até { $share } do PIB
levels-cap-peace = o da paz
levels-note = Homens pela reserva de hoje; eles se apresentam ao longo de semanas e saem do trabalho. O custo é uma estimativa, a de infantaria equipada: conta soldo, consumo e desgaste e deixa de fora a munição de combate. Sem verba, o Tesouro paga menos e o exército recebe menos.
levels-note-power = O poder em terra compara cada nível com o exército em serviço, que vale 100 %. Conta só o equipamento que as unidades e o depósito têm hoje: sem ele, mais homens quase não acrescentam poder.
levels-capped = O teto da convocação corta a conta: os níveis mais altos não chamam mais homens do que ele deixa.
levels-no-reserve = Não há reservista para chamar: nenhum nível põe mais homens de farda agora. O nível fica valendo para quem entrar na reserva depois.
levels-slack = Há mais reservistas em armas do que o nível pede, mas ninguém volta para casa: a volta só começa quando passam dele em mais de um décimo.
levels-down = Os reservistas acima do nível voltam para casa e para o trabalho na semana seguinte.
levels-down-parts = { $parts ->
    [one] Os reservistas acima do nível voltam para casa e para o trabalho em { $parts } parcela mensal.
   *[other] Os reservistas acima do nível voltam para casa e para o trabalho em { $parts } parcelas mensais.
}
levels-suspends = Neste nível, o exército de paz para: a turma anual de recrutas, o tamanho em paz, a modernização e os navios e aviões novos.
levels-colonial = Numa guerra colonial, mais reservistas de farda cansam a população mais depressa.
levels-no-deficit = No nível 0, a Pasta da Fazenda não abre o teto de déficit da guerra.
levels-confirm = Passar ao nível { $level }
levels-sent = Ordem dada: vale assim que o tempo correr.
forces-umbrella-title = Guarda-chuva nuclear
forces-umbrella = Sob o guarda-chuva { DE($country) }: ele defende você por acordo e tem arma testada; no balanço de dissuasão, o arsenal dele conta do seu lado.
forces-umbrella-ai = Sob um guarda-chuva, a IA não abre programa nuclear nem testa a arma.
forces-disband = Dissolver…
forces-disband-title = Dissolver: { $unit }
forces-disband-count = Elementos
forces-disband-count-tip = Elementos a dissolver: 1.000 homens em terra, um navio, um avião, uma arma
forces-disband-reserve = Homens que vão para a reserva
forces-disband-home = Homens que voltam para casa
forces-disband-depot = Volta ao depósito
forces-disband-good = { $good } { $value }
forces-disband-goods-more = { $goods } e mais { $count ->
    [one] { $n } bem
   *[other] { $n } bens
}
forces-disband-no-goods = Sem equipamento: nada volta ao depósito.
forces-disband-note-peace = O exército de paz volta ao tamanho de paz em janeiro: dissolver agora alivia o orçamento até lá. Para ficar menor de vez, mude a lei do serviço militar.
forces-by-class = Terra, na metrópole, em tempo de paz
forces-by-class-here = Efetivo atual
forces-by-class-target = Meta da lei
forces-by-class-age = Homens por ano de idade
forces-by-class-months = Serviço
forces-by-class-months-value = { N($months, "mês", "meses") }
forces-by-class-there = Já está no tamanho da lei.
forces-by-class-next = Próximo janeiro
forces-by-class-next-value = { $next } ({ $change })
forces-by-class-later = Em { $januaries } janeiros
forces-by-class-chart = Hoje e depois de cada um dos próximos { $januaries } janeiros, com os homens em idade militar e a lei de hoje. A linha tracejada é a meta da lei.
forces-by-class-room = Vagas para crescer por janeiro
forces-by-class-stuck = O próximo janeiro não muda o tamanho: a turma que sai ocupa toda a entrada.
forces-by-class-refill = A entrada de janeiro é só a parte da turma que a lei chama. As vagas para crescer são as que sobram depois de repor a turma que sai.
forces-by-class-budget = O orçamento não paga mais que isso.
forces-budget = Teto do orçamento, em terra
forces-budget-pays = Homens que o orçamento paga
forces-budget-pays-value = { $afford } ({ $share } do PIB)
forces-budget-cost = Soldo e manutenção de um homem, por ano
forces-budget-army = Custo do exército de hoje, por ano
forces-budget-army-value = { $cost } ({ $share } do PIB)
forces-budget-step = Corte máximo por janeiro
forces-budget-over = Acima do teto: o próximo janeiro corta o exército para { $next } homens.
forces-budget-note = O corte é parte dos homens cujo tempo acaba; os outros têm substituto.
forces-pay = Soldo de quem foi chamado
forces-pay-conscript = Conscritos
forces-pay-called = Reservistas convocados
forces-pay-value = { $share } do salário do soldado ({ $men } homens)
forces-pay-family = O convocado ganha o soldo do conscrito ({ $pay }) e um auxílio à família ({ $family }).
forces-pay-note = Voluntários e quadros ganham o salário inteiro. O soldo sobe com a renda do país; comida e roupa do conscrito e do convocado vêm do exército.
forces-room = Teto da convocação
forces-room-uniform = Homens de farda
forces-room-value = { $uniform } de { $top }
forces-room-work = De { $of_age } homens de 18 a 45 anos na metrópole, { $work } ficam no trabalho: minas, ferrovias, fábricas e campo.
forces-room-full = Novas convocações só para repor perdas. Os demais { $reserve } reservistas continuam no trabalho civil.
forces-ammo = Munição da frente
forces-ammo-available = Disponível para a frente, antes do transporte
forces-ammo-market = O mercado entrega
forces-ammo-left = O depósito cobre o que falta por
forces-ammo-alone = Só com o depósito, a frente luta por
forces-ammo-weeks = { N($weeks, "semana", "semanas") }
forces-ammo-rationed = Munição racionada. Mercado e depósito cobrem { $share } do pedido, antes do transporte. Resta menos de uma semana de combate no depósito.
forces-ammo-empty = Depósito sem munição: a frente recebe só o que o mercado entrega, { $share } do que pediu.
forces-ammo-note = Conta no ritmo da última semana, com os convocados. Na frente, a rota ainda pode levar menos.
forces-ammo-fronts = Ver as frentes
forces-depot-cap = Depósito contra o teto
forces-depot-cap-value = { $held } de { $top }
forces-depot-cap-weeks = { $held } de { N($top, "semana", "semanas") } de combate
forces-depot-cap-unused = { $held }, sem uso nas formações
forces-depot-unspent = Sem gastar por causa do teto
forces-depot-unspent-value = { $unspent } de { $left } por semana
forces-depot-cap-note = No teto, o Estado para de comprar o bem para o depósito e o dinheiro fica no Tesouro. O teto acompanha as formações em pé, sem os convocados; o da munição conta também os convocados e os reservistas que uma mobilização chamaria hoje.
forces-depot-week = ({ $week } por semana)
forces-depot-week-top = ({ $week } por semana, teto em { N($weeks, "semana", "semanas") })
forces-depot-week-full = (no teto)
forces-depot-week-note = Por semana: a compra para o depósito menos o desgaste e o que falta às formações. Fora da conta: os reservistas que uma mobilização equipa e a munição da frente.
forces-depot-cap-over = O que passa do teto não some: sai com o desgaste e com o uso das formações.
forces-came-from = Homens de farda, pelo ofício que deixaram
forces-came-from-settled = Conta do último acerto, em { $date }. Quem foi chamado ou teve baixa depois só entra no próximo, no dia 1; por isso o total pode não bater com o Resumo.
forces-came-from-unsettled = Números do começo da campanha. O primeiro acerto é no próximo dia 1; até lá, quem é chamado ou tem baixa não entra na conta.
forces-came-from-unrecorded = Sem ofício anotado
forces-came-from-colonies = Nas colônias
forces-came-from-note = Entre parênteses, a parte de cada ofício da metrópole que está de farda. Na baixa, cada um volta ao ofício que deixou.
forces-came-from-unrecorded-note = Os sem ofício anotado já eram soldados antes de a conta começar; na baixa, eles se espalham pelos ofícios do estado.
forces-came-from-colonies-by-trade = Homens de farda das colônias, pelo ofício que deixaram
forces-came-from-colonies-note = Entre parênteses, a parte de cada ofício das colônias que está de farda. O painel de cada estado mostra os de lá.
forces-kit-short = A reserva só se apresenta até onde o depósito equipa: hoje dá arma para { $equipped } dos { $reserve } reservistas. O resto espera o depósito encher.
forces-kit-goods = Falta no depósito: { $goods }
forces-kit-good = { $good } (só para { $men } homens, { $week } por semana)
forces-kit-enough = O depósito equipa { $equipped } reservistas como infantaria: dá para toda a reserva ({ $reserve }).
forces-kit-none-needed = A infantaria não pede equipamento: a reserva se apresenta sem esperar o depósito.
forces-disband-note-peace-refill = O exército de paz volta ao tamanho de paz aos poucos: cada janeiro repõe só a parte da turma que a lei chama, depois da turma que sai. Dissolver agora alivia o orçamento, mas o exército leva anos para voltar. Para ficar menor de vez, mude a lei do serviço militar.
forces-disband-note-raised = Os homens encomendados vão para a reserva, com o treino que tinham; o equipamento fica no depósito para a próxima encomenda.
forces-disband-note-service = Saem de serviço e não voltam: o que se aproveita deles vai para o depósito. Uma nova encomenda leva meses.
forces-disband-waiting = Dissolução enviada; a tabela se atualiza na próxima semana.
forces-disband-yes = Dissolver
forces-disband-no = Manter
forces-domain-land = Terra
forces-domain-sea = Mar
forces-domain-air = Ar
forces-domain-strategic = Estratégico

journal-group-forces = Forças armadas
journal-forces-title = Forças armadas em paz
journal-forces-mobilizing-title = Mobilização em curso
journal-forces-cause = O exército de paz acompanha os homens em idade de serviço e a lei de conscrição. Mobilizar chama a reserva, que se apresenta ao longo de { N($weeks, "semana", "semanas") } e sai do trabalho.
journal-force-in-service = Homens em serviço
journal-force-reserve = Reserva ainda em casa
journal-force-reported = Reservistas apresentados
journal-forces-returning-title = Reservistas voltando para casa
journal-forces-level = { $called } em armas; o nível mantém { $keeps }
journal-forces-progress = { $reported } de { $total } apresentados
journal-open-forces = Abrir as forças
journal-decision = Decisão
journal-mobilize = Mobilizar a reserva…
journal-mobilize-confirm = Confirmar a mobilização
journal-mobilize-explain = A reserva deixa o trabalho e se apresenta aos poucos; a produção sente a falta. Um ponto de restauração é gravado antes.
journal-mobilize-no-reserve = Não há reservista em casa: mobilizar agora não chama ninguém. A ordem fica valendo, e quem entrar na reserva depois é chamado.
journal-mobilize-where = O nível de mobilização se escolhe na aba Forças do Governo, em Nível de mobilização.
journal-demobilize = Mandar a reserva para casa…
journal-demobilize-confirm = Confirmar a desmobilização
journal-demobilize-explain = Os reservistas voltam para casa e para o trabalho.
journal-decision-cancel = Cancelar

unit-irregular = Milícia e guerrilha
unit-garrison = Guarnição
unit-infantry = Infantaria
unit-light_infantry = Infantaria leve
unit-cavalry = Cavalaria
unit-artillery = Artilharia
unit-engineers = Engenharia
unit-anti_air = Antiaérea
unit-armor = Blindados
unit-mechanized = Motorizada e mecanizada
unit-airborne = Paraquedistas
unit-battleship = Encouraçados
unit-carrier = Porta-aviões
unit-cruiser = Cruzadores
unit-destroyer = Contratorpedeiros
unit-submarine = Submarinos
unit-escort = Escoltas
unit-coastal = Defesa costeira
unit-mine_warfare = Guerra de minas
unit-transport = Transportes
unit-fighter = Caças
unit-attack = Ataque e bombardeio tático
unit-strategic_bomber = Bombardeiros estratégicos
unit-patrol = Reconhecimento e patrulha
unit-air_transport = Transporte aéreo
unit-naval_aviation = Aviação naval
unit-helicopter = Helicópteros
unit-drone = Drones
unit-ballistic_missile = Mísseis balísticos
unit-missile_submarine = Submarinos lança-mísseis
unit-nuclear_warhead = Ogivas nucleares
unit-satellite = Satélites
unit-missile_defense = Defesa antimíssil

# Encomendas de forças, na aba Forças.
orders-title = Encomendas
orders-rule = As encomendas são pagas na ordem da fila, depois de manter abastecidas as forças que já existem; quando o orçamento militar não basta, elas esperam.
orders-room = Sobra do orçamento militar nesta semana, depois de abastecer as forças: { $room }
orders-threat = Encomendar pela ameaça
orders-threat-on = ligado
orders-threat-off = desligado
orders-threat-detail-on = Em janeiro o governo encomenda navios e aviões com { $share } da sobra do ano, como a IA. A sobra sobre as necessidades é { $room } do PIB por ano; sobre o teto de paz de { $cap } do PIB, dá a razão de ameaça de { $ratio }. Com a razão cheia, a encomenda é { $full } da sobra.
orders-threat-detail-off = Navios e aviões só pelas suas encomendas. Ligado, em janeiro o governo encomendaria { $share } da sobra do ano: a sobra sobre as necessidades é { $room } do PIB por ano, razão de ameaça de { $ratio } sobre o teto de paz de { $cap }; com a razão cheia, { $full }.
orders-threat-mobilized = Mobilizado, o governo não encomenda pela ameaça.
orders-threat-start = Ligar a encomenda pela ameaça
orders-threat-stop = Desligar a encomenda pela ameaça
orders-none = Nenhuma encomenda.
orders-generation = { $unit }, geração { $generation }
orders-colonial-unit = { $unit } (colonial)
orders-delivered = { $done } de { $ordered } entregues
orders-raising = { $share } dos homens já se apresentaram; o treino vem depois
orders-building = { $share } do equipamento construído; entram inteiros, no fim
orders-weeks = entregue { N($weeks, "semana", "semanas") } depois da encomenda, prevista para { $month } de { $year }
orders-waiting = { $count ->
    [one] Parada há { $weeks } semana
   *[other] Parada há { $weeks } semanas
}: o teto militar vai todo para manter e abastecer as forças. Anda quando sobrar, ou se o teto subir nas compras do Estado.
orders-waiting-war = { $count ->
    [one] Parada há { $weeks } semana
   *[other] Parada há { $weeks } semanas
}: o teto militar vai todo para manter e abastecer as forças (em guerra, a munição de combate). Anda quando sobrar, ou se o teto subir nas compras do Estado.
orders-no-forecast = sem previsão enquanto o teto militar não tiver sobra
orders-no-maker-short = Sem fabricante:
orders-abroad = comprado fora: { $makers }{ $more ->
    [0] {""}
    [one] {" "}e mais um país
   *[other] {" "}e mais { $more } países
}
orders-no-maker = Sem fabricante: o país não faz este equipamento, e ninguém com quem ele comercia o vende (embargo, guerra ou tecnologia que ninguém fabrica).
orders-cancel = Cancelar
orders-cancel-explain = O que foi construído vai para o depósito; os homens já chamados ficam.
orders-cancel-yes = Cancelar a encomenda
orders-keep = Manter
orders-new = Nova encomenda
orders-nothing = Nada a encomendar ainda.
orders-pick = Escolha um tipo para ver quanto custa.
orders-count = Elementos
orders-count-tip = Elementos: mil homens em terra, um navio, um avião, uma arma
orders-amount-men = { $men } homens
orders-amount-ships = { $count ->
    [one] { $n } navio
   *[other] { $n } navios
}
orders-amount-aircraft = { $count ->
    [one] { $n } avião
   *[other] { $n } aviões
}
orders-amount-weapons = { $count ->
    [one] { $n } arma
   *[other] { $n } armas
}
orders-colonial = Recrutada nas colônias
orders-cost-build = Para construir, aos preços desta semana
orders-cost-yearly = Todo ano, depois de pronta
orders-cost-yearly-share = { $money } ({ $share } do orçamento militar)
orders-lead = Até entrar em serviço
orders-lead-land = { N($weeks, "semana", "semanas") } para os homens se apresentarem, depois { $training } de treino
orders-lead-build = { N($weeks, "semana", "semanas") } no estaleiro ou na linha
orders-confirm = Encomenda grande: { $unit }, { $amount }. Custa { $build } para construir e { $yearly } todo ano depois.
orders-confirm-yes = Fazer a encomenda
orders-confirm-no = Voltar
orders-place = Encomendar

orders-yearly-parts = Por ano: { $pay } de soldo e { $upkeep } de manutenção e desgaste; fica enquanto a força existir.

## A guerra em terra (fatia C): a janela da guerra
cmd-window-war = Guerra
    .short = Guerra
war-title = Guerra
war-off = A guerra em terra está desligada nesta partida.
war-none = O país não está em guerra.
war-sides = { $ours } contra { $theirs }
list-and = { $first } e { $last }
war-since-declared = Declarada em { $date }, há { $count ->
    [one] { $weeks } semana
   *[other] { $weeks } semanas
}.
war-since-declared-on = Declarada contra nós em { $date }, há { $count ->
    [one] { $weeks } semana
   *[other] { $weeks } semanas
}.
war-at-stake = Em jogo
war-at-stake-value = { $clauses } ({ DE($giver) } { A($receiver) })
war-ammo-rationed = Munição racionada: a frente recebe { $share } do que pede, antes do transporte.
war-ammo-place = O depósito e as compras estão em Governo, aba Forças.
war-ammo-place-keys = O depósito e as compras estão em Governo, aba Forças ({ $window }, depois { $tab }).
war-support = Apoio à guerra
war-support-soon = O apoio de cada lado, que decide a paz e a rendição, aparece depois da primeira semana de guerra.
war-occupation = Ocupação
war-taken = Ocupados por nós
war-lost = Nossos, ocupados pelo inimigo
war-occupied-none = Nenhum território ocupado.
war-taken-none = Não ocupamos nenhum território.
war-lost-none = Nenhum território nosso está ocupado.
war-fronts = Frentes
war-fronts-basis = Uma frente por país inimigo, lida da última semana de combate: segmentos, forças, baixas e avanço.
war-front = Frente com { ART($country) }
war-posture = Postura:
war-posture-mixed = Ordem mista: { $n } de { $m } frentes atacando
war-posture-link = Mudar em Frentes
war-attacking = Atacando
war-holding = Segurando
war-hold = Segurar
war-attack = Atacar
war-hold-note = Segurando: as tropas defendem e só lutam se o inimigo atacar.
war-attack-note = Atacando: as tropas avançam em todos os segmentos, com baixas dos dois lados.
war-front-none = Sem fronteira de terra com este inimigo nesta semana.
war-men = Homens na frente
war-us = Nós
war-them = Eles
war-power = Poder de fogo
war-week-losses = Baixas na semana
war-advance-tip = Média, em km, do que a frente avançou ou recuou nos segmentos nesta semana; entre parênteses, o segmento que mais andou. Cada segmento avança até a profundidade do estado vizinho, e aí o estado muda de mãos.
war-enemy-losses = Baixas do inimigo desde o início
war-our-losses = Nossas baixas em terra desde o início
war-advance-value = Avanço na semana: { $mean } em média (até { $most } km num segmento)
war-advance-still = Frente parada nesta semana
war-overrun = População sob o inimigo
war-overrun-value = { $share }, de { $threshold } que derrubam o governo
war-overrun-capital-taken = A capital está tomada: o limiar cai de { $plain } para { $capital }.
war-overrun-capital-held = A capital está livre; tomada, o limiar cai de { $plain } para { $capital }.
war-overrun-fall = Passado o limiar, o governo cai na hora e o novo governo retira a guerra.
war-overrun-colony = Uma colônia ainda livre segura o governo: enquanto houver uma, a ocupação não o derruba.
war-overrun-ally = Um aliado ainda luta: enquanto lutar, a ocupação não derruba o governo.
war-km-gained = ganhamos { $km } km
war-km-lost = perdemos { $km } km
war-km-none = parada
war-segments-show = Ver { $count ->
    [one] { $n } segmento
   *[other] { $n } segmentos
}
war-segments-hide = Esconder { $count ->
    [one] { $n } segmento
   *[other] { $n } segmentos
}
war-segment = { $ours } – { $theirs }
war-quiet = sem combate
war-us-them = { $ours } / { $theirs }
war-segments-hint = Em cada par, nós e depois eles. O ponteiro sobre um número mostra o que está por trás dele.
war-seg-col-states = Nosso estado – estado deles
war-seg-col-power = Poder
war-seg-col-losses = Baixas
war-seg-col-advance = Avanço
war-seg-col-density = Homens por km
war-seg-col-dug = Trincheira
war-seg-col-supply = Suprimento
war-seg-col-taken = Tomado
war-seg-into-theirs = +{ $share }
war-seg-into-ours = −{ $share }
war-terms-ours = Nossos termos:
war-terms-theirs = Termos deles:
war-term = { $term }: { $value }
war-term-number = Número (milhares de homens)
war-term-equipment = Equipamento
war-term-training = Treino
war-term-supply = Suprimento
war-term-terrain = Terreno
war-term-air = Ar
war-into-theirs = Avançamos { $share } do estado deles; em 100 % ele passa a nós.
war-into-ours = Eles avançaram { $share } do nosso estado; em 100 % ele passa a eles.
war-segment-density = Frente de { $width } km · linha cheia: { $full } homens por km
war-segment-density-tip = Quanto mais denso o defensor, mais devagar o atacante avança: diante de uma linha cheia, na velocidade de base; diante de uma linha cinco vezes mais densa, 25 vezes mais devagar; diante de uma linha rala, até 1,75 vez mais rápido. A largura é a fronteira entre os dois estados.
war-segment-dug = Parado há { $weeks ->
    [one] { $weeks } semana
   *[other] { $weeks } semanas
}; cheio em { N($full, "semana", "semanas") }, quando o terreno do defensor conta em dobro.
war-peace = Propor paz { A($country) }…
war-peace-note = A paz é um acordo na mesa de negociação, nas Agendas; assinado entre os líderes, a guerra acaba e a ocupação entre eles termina.
war-support-thresholds = Na barra, o traço claro é a paz e o vermelho, o colapso. Um governo da IA abaixo de { $peace } pede a paz; abaixo de { $collapse }, entra em contagem para cair.
war-support-you = { $country } (você)
war-support-tends-down = Tende a cair para { $target }
war-support-tends-up = Tende a subir para { $target }
war-support-tends-still = Tende a ficar em { $target }
war-support-why-start = Causa da guerra
war-support-why-casualties = Mortos
war-support-why-duration = Guerra longa
war-support-why-deprivation = Privação em casa
war-support-why-territory-lost = Terra perdida
war-support-why-territory-won = Terra tomada
war-support-why-result-down = Frente que recua
war-support-why-result-up = Frente que avança
war-support-measure-killed = { $killed } por mil habitantes
war-support-measure-basic = { $basic } das necessidades básicas
war-support-measure-occupied = { $occupied } do povo sob o inimigo
war-support-measure-front = { $km } km por semana
war-support-col-term = Motivo
war-support-col-points = Pontos
war-support-col-measure = Medida
war-support-col-group = Grupo
war-support-col-support = Apoio
war-support-col-clout = Peso
war-support-pace = metade do caminho em { $count ->
    [one] { $weeks } semana
   *[other] { $weeks } semanas
}
war-support-censored = A censura em vigor atrasa a mudança.
war-support-censored-fall = A censura em vigor atrasa a queda.
war-support-vote-wide = Com o voto amplo, o apoio reage mais rápido.
war-support-vote-narrow = Com o voto restrito, a opinião pesa devagar.
war-support-you-thresholds = Para você: abaixo de { $peace } a IA pediria a paz, mas quem decide é você; abaixo de { $collapse }, o governo cai em { $count ->
    [one] { $weeks } semana
   *[other] { $weeks } semanas
} e o novo governo pede a paz.
war-devastation-ours = Nosso lado
war-devastation-theirs = Lado deles
war-devastation-total = { $count ->
    [one] { $civilians } civil morto
   *[other] { $civilians } civis mortos
} em { $n ->
    [one] { $regions } região
   *[other] { $regions } regiões
}
war-devastation-more = e mais { $count ->
    [one] { $n } região com perda menor
   *[other] { $n } regiões com perdas menores
}
war-support-speed-tip = O apoio anda para o alvo aos poucos. O voto livre faz a opinião pesar mais depressa; a censura das leis em vigor a freia. Mudar a lei de imprensa ou o voto muda essa velocidade.
war-support-countdown = Abaixo do colapso: o governo cai em { $count ->
    [one] { $weeks } semana
   *[other] { $weeks } semanas
}; até lá, ainda dá para fechar a paz nos próprios termos.
war-support-fallen-regime = O governo caiu e veio outra forma de governo ({ $form }); o novo governo pede a paz. A reputação de segurança caiu à metade.
war-support-fallen-cabinet = O gabinete caiu; o novo governo pede a paz.
war-occupied-tip = A resistência sobe com o que o ocupante leva e com a guarnição curta; a guarnição é a parte mantida da tropa que o território pede. O ocupante leva uma parte da produção que cresce com as semanas até o teto, cortada quando a guarnição fica curta. Clique no nome para abrir o painel do estado.
war-occupied-col-state = Estado
war-occupied-col-by = Ocupante
war-occupied-col-weeks = Semanas
war-occupied-col-resistance = Resistência
war-occupied-col-garrison = Guarnição
war-occupied-col-share = Parte da produção
war-occupied-col-taken = Leva por semana
war-occupied-share = { $extraction } (até { $cap })
war-occupied-total = Total
war-devastation = Devastação
war-wreck-ours = { $state } (nosso): { $share } dos edifícios destruídos, { $count ->
    [one] { $civilians } civil morto
   *[other] { $civilians } civis mortos
}
war-wreck-theirs = { $state } (deles): { $share } dos edifícios destruídos, { $count ->
    [one] { $civilians } civil morto
   *[other] { $civilians } civis mortos
}
war-wreck-ours-civilians = { $state } (nosso): { $count ->
    [one] { $civilians } civil morto
   *[other] { $civilians } civis mortos
}
war-wreck-theirs-civilians = { $state } (deles): { $count ->
    [one] { $civilians } civil morto
   *[other] { $civilians } civis mortos
}

composition-title = Composição das forças
composition-basis = Uma vez por ano, a infantaria troca de equipamento rumo à parcela-alvo sobre rodas e em lagarta: no máximo 2 % dos homens de terra por ano, pagos com a sobra do orçamento militar. O exército não cresce: os homens são os mesmos, com o treino que tinham.
composition-target-none = Sem alvo: o país ainda não faz o equipamento da infantaria.
composition-wheels-now = Sobre rodas hoje
composition-tracks-now = Em lagarta hoje
composition-target = Alvo da composição
composition-rule-line = Regra histórica: { $wheels } sobre rodas e { $tracks } em lagarta, pelo que o país já sabe fazer.
composition-fixed-note = O governo fixa as duas parcelas; a conversão anda no mesmo ritmo, só muda o destino.
composition-step-tip = Um ponto percentual por clique; as duas parcelas somam no máximo 100 %.
composition-converting = Em conversão para { $unit }
composition-converting-done = { $done } de { $of } mil homens
composition-stall-maker = Parada há { $count ->
    [one] { $weeks } semana
   *[other] { $weeks } semanas
}: o país ainda não sabe fazer o equipamento deste tipo.
composition-stall-room = Parada há { $count ->
    [one] { $weeks } semana
   *[other] { $weeks } semanas
}: o teto militar das compras do Estado vai todo para abastecer as forças e as encomendas; não sobra para converter.
composition-stall-infantry = Parada há { $count ->
    [one] { $weeks } semana
   *[other] { $weeks } semanas
}: não há mais infantaria em casa para converter.
composition-stall-prices = Parada há { $count ->
    [one] { $weeks } semana
   *[other] { $weeks } semanas
}: a sobra do orçamento militar não paga os veículos aos preços de hoje no mercado.
composition-no-wheels = Nenhum tipo sobre rodas que o país equipe: a parte sobre rodas do alvo fica sem converter.
composition-no-tracks = Nenhum tipo em lagarta que o país equipe: a parte em lagarta do alvo fica sem converter.
composition-wheels = Sobre rodas
composition-tracks = Em lagarta

nuclear-balance = Balanço de dissuasão
nuclear-warheads = { N($n, "ogiva", "ogivas") }
nuclear-warheads-opaque = { N($n, "ogiva", "ogivas") }, como você lê um arsenal que não foi testado
nuclear-umbrella = Sob o guarda-chuva { $who }: se { ART($foe) } { V($foe, "atacar", "atacarem") }, a defesa por acordo os chama, e os arsenais deles contam deste lado.
nuclear-unarmed-allies = Aliados sem bomba que a mesma defesa chama: { $who }.
nuclear-joining = Entram ao lado deste país na guerra que ele declarar contra { ART($foe) }: { $who }; os arsenais deles contam deste lado. O guarda-chuva de quem só o defende não conta no ataque.
nuclear-unarmed-joining = Aliados sem bomba que entram no ataque: { $who }.
nuclear-joining-none = Nenhum aliado entra ao lado deste país na guerra que ele declarar contra { ART($foe) }: o guarda-chuva de quem só o defende não conta no ataque.
nuclear-second-strike = Depois de sofrer o primeiro golpe, ainda entrega { N($delivered, "ogiva", "ogivas") }; o outro tem por inaceitável { $needed }.
nuclear-secure = Segundo golpe garantido: o outro não escapa da resposta.
nuclear-not-secure = Sem segundo golpe garantido: um primeiro golpe do outro o deixa sem resposta que pese.
nuclear-first-strike = Ganha golpeando primeiro: só ele tem segundo golpe garantido.
nuclear-ceiling = Até onde pode subir contra o outro: { $rung }.
nuclear-reach = Até { $capital }, a capital { DE($country) }:
nuclear-reach-bomber = bombardeiros: { $reaching } de { $armed } armados chegam
nuclear-reach-missile = mísseis: { $reaching } de { $armed } armados chegam
nuclear-reach-submarine = submarinos: { $reaching } de { $armed } armados chegam (da costa mais próxima)
nuclear-reach-mobile = lançadores móveis: { $reaching } de { $armed } armados chegam
nuclear-reach-from-home = Os bombardeiros e os mísseis saem do próprio território; o submarino, do mar.
nuclear-reach-from-bases = Os bombardeiros e os mísseis saem do próprio território e de bases no exterior ({ $hosts }); o submarino, do mar.
nuclear-escalation = Em { N($weeks, "semana", "semanas") } de guerra direta, { $chance } % de chance de escalar ao uso da arma. Acima de { $max } %, a IA não declara nem entra na guerra.
nuclear-mutual = Dissuasão mútua: a guerra direta fica aberta, mas carrega { $risk } % por semana de risco de escalada; a coerção não tem crédito.
nuclear-not-mutual = A dissuasão não é mútua: o teto de cada lado está acima.
nuclear-opacity-note = Um arsenal não testado conta { $share } % para os outros; o seu conta inteiro para você. As ogivas cabem nos lançadores (submarinos, mísseis, bombardeiros); sem lançador, não contam.
nuclear-rung-tension = tensão
nuclear-rung-rivalry = rivalidade
nuclear-rung-arms_race = corrida armamentista
nuclear-rung-crisis = crise, sem guerra
nuclear-rung-war = guerra convencional
nuclear-rung-coercion = coerção nuclear
nuclear-rung-use = uso da arma

war-expedition = Expedição { A($country) }
war-expedition-by-land = A colônia é alcançável por terra: o exército chega sem desembarque e sem teto.
war-expedition-landed = Homens desembarcados
war-expedition-goal = Meta da expedição
war-expedition-ordered = A meta é a do governo. Os homens desembarcam, ou voltam, pelos portos, no ritmo de cada semana.
war-expedition-landed-value = { $landed } de no máximo { $cap } (metade dos homens de terra)
war-expedition-rule-line = Regra histórica: { $goal } homens, bastantes para cobrir 20 por mil da população que você segura na unidade (população hostil à ocupação). Na barra, o traço é a meta.
war-expedition-rule-line-fixed = Regra histórica: homens bastantes para cobrir 20 por mil da população que você segura na unidade (população hostil à ocupação).
war-expedition-men = Homens a manter lá
war-expedition-step-tip = Dez mil homens por clique, até a metade dos homens de terra.
war-expedition-tied = Amarrados na unidade
war-expedition-tied-value = { $men } ({ $share } % do exército de terra)
war-expedition-armed = Irregulares armados do inimigo
war-expedition-note = Mais homens cobrem melhor a unidade (a guerrilha perde mais por baixa sua), mas amarram o exército e pesam mais no cansaço da guerra, na proporção do exército empenhado.
composition-apply = Aplicar
army-heading = Geração do exército
army-basis = Um exército de segunda geração luta em frente linear, pelo fogo e pelo desgaste, com o comando no centro; um de terceira age pela intenção do comandante, concentra num ponto, rompe e aproveita. A geração sai da prontidão, somada termo a termo e lida no começo de cada mês.
army-second = 2ª geração · prontidão { $total } de 1.000; passa à 3ª em { $up } (faltam { $short })
army-third = 3ª geração · prontidão { $total } de 1.000; volta à 2ª abaixo de { $down }
army-short-second = 2ª geração, rumo à 3ª
army-short-third = 3ª geração
army-war-tip = A geração com que o nosso exército luta. Na 3ª, a frente põe seis décimos dos homens livres no segmento mais fraco, manda para lá as tropas móveis e rompe quando tem o triplo do poder. O caminho até ela está na aba Forças do Governo.
army-points = { $points } de { $most }
army-points-taken = −{ $points } de { $most }
army-term-officer_education = Oficiais formados para agir pela intenção
army-term-training = Treino
army-term-radio = Rádio
army-term-motorization = Motorização
army-term-experience = Experiência de guerra
army-term-central_control = Controle político dos oficiais
army-do-officer_education = Uma turma de oficiais por ano sai formada no que a escola ensina, na medida do treino.
army-do-training = Manter o exército treinado; recrutas novos diluem o treino.
army-do-radio = A sobra do orçamento militar troca o equipamento pela geração nova, que traz o rádio.
army-do-motorization = Encomendar formações mecanizadas e blindadas.
army-do-experience = Só vem da guerra; some pela metade a cada cinco anos.
army-do-central_control = Trocar a forma de governo põe o corpo de oficiais sob a política por cinco anos.
army-hold-school = A escola ainda não ensina a doutrina: a guerra blindada está em { $stage }. Pesquisá-la até o estágio industrial faz as turmas novas saírem formadas nela.
army-hold-tradition = Sem tradição registrada: conta metade da alfabetização do povo. Alfabetizar sobe este termo.
army-hold-training = Treino incompleto: recrutas novos diluem o treino.
army-hold-equipment = Nenhuma formação em equipamento mais novo que o de 1925; a sobra do orçamento militar moderniza aos poucos.
army-hold-motorized = Nenhuma formação em roda ou lagarta; encomende mecanizadas ou blindadas na Nova encomenda.
army-hold-experience = Sem experiência de guerra: este termo só vem da guerra.
army-hold-regime = A forma de governo mudou: o corpo de oficiais responde à política por mais { $count ->
    [one] { $years } ano
   *[other] { $years } anos
}.

war-expedition-cut = Desembarque parado: a rota { $from }–{ $to } está cortada { EM($zone) }, zona que o inimigo controla.

war-fleet = Frota
war-fleet-blockading = Mais forte na superfície que { ART($country) }: guarda a saída para o mar do inimigo e corta o comércio que passa por ali.
war-fleet-home = Mais fraca na superfície que { ART($country) }: fica na própria saída do mar, como frota em potência, sem buscar batalha.
war-fleet-home-alone = O inimigo não tem frota: a sua fica na própria saída do mar.
war-fleet-ships = Navios
war-fleet-zone = Zona
war-fleet-zone-value = { $zone } · missão: controlar
war-fleet-week = No fim da semana
war-fleet-holds-short = a zona é sua
war-fleet-contested-short = disputada: o inimigo tem mais poder ali
war-fleet-blockade-head = Sob nosso bloqueio: { $countries } · { $count ->
    [one] { $pairs } par cortado
   *[other] { $pairs } pares cortados
}
war-fleet-pair = { ART($a, caps: 1) } e { ART($b) }
war-fleet-pair-value = { $value } por ano
war-fleet-col-partner = Comércio com
war-fleet-col-trade = Valor
war-fleet-pairs-more = e mais { $count ->
    [one] { $n } par
   *[other] { $n } pares
}
war-fleet-blockade-note = O valor é o que o par trocou no último ano, nos dois sentidos, antes do corte. Pares por terra e rotas que não passam pelas zonas que você controla seguem abertos.
# FN14: the enemy navies against the player.
war-against-us = Frotas inimigas contra nós
war-against-us-blockade = { ART($country, caps: 1) } { V($country, "bloqueia", "bloqueiam") } a nossa porta na zona { $zone }, com { $ships } { $count ->
    [one] navio.
   *[other] navios.
}
war-against-us-raid = { ART($country, caps: 1) } { V($country, "ataca", "atacam") } o nosso comércio com submarinos na zona { $zone }, com { $ships } { $count ->
    [one] navio
   *[other] navios
}: corta as rotas que só passam por lá. Uma escolta na zona os enfrenta.
war-against-us-held = Nada nosso está cortado nesta semana: a nossa frota ou a escolta segura as rotas.
war-blockaded = Bloqueio contra nós
war-blockaded-basis = A frota inimiga corta { $count ->
    [one] { $pairs } par
   *[other] { $pairs } pares
} do nosso comércio por mar, que somavam { $total } por ano. Por terra, o comércio segue.
programme-title = Programa nuclear
programme-basis = Uma parcela do PIB por ano, por fora do teto militar. Até a bomba, o dinheiro compra o laboratório e adianta a fissão, o enriquecimento e a bomba; depois, três quartos vão para a encomenda de ogivas, que cresce até onde esse dinheiro compra; cada ogiva leva um núcleo de arma (menos na termonuclear) e um conjunto de montagem, e elas entram uma a uma.
programme-start = Começar o programa (0,1 % do PIB por ano)
programme-share = Parcela do PIB por ano
programme-step-tip = Um décimo de ponto do PIB por ano
programme-cost = Custo por ano nessa parcela
programme-spent = Entregue até agora
programme-stage-unknown = ainda não estudada ({ $progress })
programme-stage-science = entendida; protótipo em { $progress }
programme-stage-prototype = protótipo; indústria em { $progress }
programme-stage-industrial = em produção
programme-stage-diffused = difundida
programme-months = No ritmo do último mês, o passo em curso termina em cerca de { N($months, "mês", "meses") }.
programme-months-none = Sem crédito no último mês ainda, ou a cadeia já está toda em produção.
programme-warheads = Ogivas
programme-warheads-value = { $n } prontas, { $ordered } encomendadas
programme-fissile = Núcleos de arma no mercado
programme-fissile-value = { $price } a unidade; o mercado entregou { $delivered } do que se pediu
programme-end = Encerrar o programa
programme-note = Os núcleos vêm das usinas de núcleos do país e do mercado. A usina faz núcleos por alto enriquecimento ou por reator de produção (que pede a tecnologia do reator, só com programa); as duas rodam com minério de urânio, das minas do país, do estoque do mercado ou de fora.

programme-test = Testar a arma
programme-test-note = O teste torna o arsenal conhecido de todos: até ele, os outros contam metade das suas ogivas. Ele é ouvido no mundo inteiro e não se desfaz.
programme-test-asked = Teste marcado: acontece na semana que vem.
programme-tested = Arma testada: o arsenal é conhecido de todos.

# O uso da arma nuclear (passo 4; N5, N6, N7)
strike-title = Uso nuclear
strike-counterforce = Contraforça
strike-countervalue = Contravalor
strike-warheads = Ogivas
strike-warheads-tip = Quantas ogivas lançar, até as que os lançadores carregam
strike-ready = Ogivas prontas nos lançadores
strike-dead = Mortos estimados, se todas chegarem
strike-men = Homens das forças de terra do inimigo postos fora da guerra
strike-stain = A reputação de segurança perde o equivalente a { $years } anos do custo das nossas forças.
strike-answer = Se o inimigo tiver ogivas prontas, responde na semana seguinte no mesmo degrau e com o mesmo número; sem forças de terra, com tudo nas cidades.
strike-taboo-since = Tabu: { $taboo }; { $years ->
    [one] { $years } ano desde o último uso no mundo
   *[other] { $years } anos desde o último uso no mundo
}. Cada uso derruba o tabu à metade, para todos.
strike-taboo-never = Tabu: { $taboo }; a arma nunca foi usada no mundo. Cada uso derruba o tabu à metade, para todos.
strike-launch = Lançar…
strike-confirm = Confirmar o lançamento
strike-confirm-line = { $n ->
    [one] { $warheads } ogiva
   *[other] { $warheads } ogivas
} sobre { ART($country) }, cerca de { $dead } mortos. Não se desfaz. Um ponto de restauração é gravado antes.

# A precipitação (N8)
war-fallout = Precipitação nuclear
war-fallout-basis = A produtividade que cada estado perdeu para a precipitação. A perda cai com o césio-137: metade em 30 anos.
war-fallout-ours = { $state }: perdemos { $share } da produtividade; cai à metade em { N($half, "ano", "anos") }, abaixo de 1 % em { $year }
war-fallout-theirs = { $state }: eles perderam { $share } da produtividade; cai à metade em { N($half, "ano", "anos") }, abaixo de 1 % em { $year }
war-support-asked = Propôs a paz há { $weeks ->
    [1] 1 semana
   *[other] { $weeks } semanas
}; pode propor de novo a partir de { $again }.
war-support-first-ask = Ainda não propôs a paz: a primeira proposta só pode vir a partir de { $again }, e a frente decide antes da mesa.
war-support-next-regime = Se cair, vem { $form }: é troca de regime, e a reputação de segurança cai à metade.
war-support-next-cabinet = Se cair, só o gabinete cai: a forma de governo fica, sem corte de reputação.
war-rebuild-ours = Reconstrução da nossa terra (níveis de volta, dos destruídos):
war-rebuild-theirs = Reconstrução da terra deles (níveis de volta, dos destruídos):
war-rebuild-building = { $building } { $back } de { $destroyed }
war-rebuild-more = e mais { $n } { $count ->
    [one] prédio
   *[other] prédios
}
war-rebuild-done = { $count ->
    [1] 1 prédio reconstruído
   *[other] { $n } prédios reconstruídos
}
# Mortes tardias pela precipitação (N11)
war-late-ours = Nossa terra: { $committed } mortes comprometidas pela precipitação; { $dead } mortos tardios até agora, à parte dos mortos do ataque.
war-late-theirs = Terra deles: { $committed } mortes comprometidas pela precipitação; { $dead } mortos tardios até agora, à parte dos mortos do ataque.
war-late-basis = O câncer da radiação aparece anos depois: a dose de cada ano compromete mortes, e o estoque cai à medida que as mortes chegam, um décimo por ano.
war-late-state = { $line }; { $committed } mortes comprometidas
state-panel-fallout = Precipitação nuclear
state-panel-fallout-loss = Perdeu { $share } da produtividade para a precipitação.
state-panel-fallout-late = { $committed } mortes comprometidas aqui pelo câncer da radiação. O país já teve { $dead } mortos tardios, à parte dos mortos do ataque.
## FN1 e FN1b: o caminho até a frente e o transporte que o exército compra
war-route-path = { $states ->
    [0] { $sea }sem trecho por terra
    [one] { $sea }{ $n } estado, { $km } km por terra
   *[other] { $sea }{ $n } estados, { $km } km por terra
}
war-route-sea = { $km } km de mar, depois{" "}
war-route-full = Rota: chega tudo o que a frente pede ({ $path }).
war-route-short = Rota: chega { $fill } do que a frente pede; o gargalo é { $state } ({ $path }).
war-route-short-sea = Rota: chega { $fill } do que a frente pede ({ $path }).
war-route-cut = Sem rota desde a capital ou um porto: a frente vive com { $fill } do que pede, o que a tropa carrega e tira da terra.
war-route-tip = O suprimento é a munição que o mercado entregou vezes o que a rota leva. A rota vai da capital, pelos estados que o país controla, até o estado da frente; a frente sem ligação por terra começa num porto, depois do mar. Em cada estado, o exército usa uma parte do transporte dele, dividida entre as rotas que passam ali. O gargalo é o estado cujo trecho leva menos.
war-route-tip-depot = O suprimento é a munição que o mercado entregou, mais a que o depósito completou, vezes o que a rota leva. A rota vai da capital, pelos estados que o país controla, até o estado da frente; a frente sem ligação por terra começa num porto, depois do mar. Em cada estado, o exército usa uma parte do transporte dele, dividida entre as rotas que passam ali. O gargalo é o estado cujo trecho leva menos.
war-supply-full = Suprimento: as rotas levam tudo o que a frente pede, { $need } t por semana em { $count ->
    [one] { $n } estado.
   *[other] { $n } estados.
}
war-supply-whole = Suprimento completo
war-supply = Suprimento: { $fill } em { $state }, o estado mais mal servido
war-supply-short = Suprimento: a frente pede { $need } t por semana. O estado mais mal servido, { $state }, recebe { $fill } pela rota; o gargalo é { $bottleneck } ({ $path }): o exército só pode tomar { $share } do frete do estado.
war-supply-short-sea = Suprimento: a frente pede { $need } t por semana. O estado mais mal servido, { $state }, recebe { $fill } pela rota ({ $path }).
war-supply-cut = Suprimento: a frente pede { $need } t por semana. { $state } não tem rota desde a capital ou um porto e vive com { $fill }, o que a tropa carrega e tira da terra.
war-transport = Transporte do exército
war-transport-basis = Nesta semana o exército encomenda { $lots } lotes de transporte em { $count ->
    [one] { $n } estado
   *[other] { $n } estados
} por onde passam as rotas, até { $share } do que os outros compradores pedem ali. Pago pelo Tesouro, custa cerca de { $cost } por semana.
war-transport-col-state = Estado
war-transport-col-lots = Lotes
war-transport-col-met = Atendido
war-transport-more = { $count ->
    [one] e mais { $n } estado.
   *[other] e mais { $n } estados.
}

# IU1: a parte do frete que o exército toma.
war-requisition = Frete do exército
war-requisition-lever = Parte do frete de cada estado
war-requisition-rule-line = Pela regra, o exército toma até { $share } do frete de cada estado por onde passam as rotas.
war-requisition-rule-line-fixed = A parte que o governo fixou vale em todas as rotas a partir da próxima semana.
war-requisition-ordered = Fixado pelo governo
war-requisition-share = Parte do frete
war-requisition-step-tip = Cinco pontos por clique; digite para outro valor.
war-requisition-note = Mais frete para a frente é menos frete para as fábricas e os outros compradores dos estados por onde passam as rotas.
war-transport-taken = As fábricas e os outros compradores desses estados ficam sem { $lots } lotes de frete por semana.
# A guerra que acabou: o registro final no lugar de uma guerra de zeros.
war-ended = Guerra contra { ART($theirs) }: encerrada
war-ended-declared = Declarada em { $date }; durou { $count ->
    [one] { $weeks } semana.
   *[other] { $weeks } semanas.
}
war-ended-declared-on = Declarada contra nós em { $date }; durou { $count ->
    [one] { $weeks } semana.
   *[other] { $weeks } semanas.
}
war-ended-peace = Paz assinada em
war-ended-terms = Termos da paz
war-ended-gone = Encerrada em
war-ended-states = Estados ocupados no fim
war-ended-states-value = { $lost } nossos, { $taken } deles
war-ended-withdrawn-ours = Sem paz assinada: desistimos da guerra, e ela acabou como começou, sem cláusulas. As ocupações acabam.
war-ended-withdrawn-theirs = Sem paz assinada: o inimigo desistiu da guerra, e ela acabou como começou, sem cláusulas. As ocupações acabam.

# A conta da colônia: o valor contra o custo da guerra.
war-colony-account = A conta da colônia
war-colony-value = Vale por ano
war-colony-cost = A guerra custa por ano
war-colony-term = { $term } { $value }
war-colony-term-tribute = tributo
war-colony-term-trade = comércio
war-colony-term-capital = capital
war-colony-term-settlers = colonos
war-colony-costlier = A guerra custa mais do que a colônia vale: um governo da IA desistiria dela.
war-colony-worth = A colônia ainda vale mais do que a guerra custa: um governo da IA seguiria lutando.

# O teto de ogivas do jogador.
programme-cap = Teto de ogivas
programme-cap-none = Sem teto
programme-cap-set = Com teto
programme-cap-value = Ogivas no teto
programme-cap-step-tip = Muda o teto em dez ogivas.
programme-cap-line = O programa só encomenda ogivas até o teto, contando as que já tem.
programme-cap-line-none = Sem teto, o programa encomenda ogivas enquanto houver dinheiro e núcleos.
programme-cap-reached = No teto: a encomenda de ogivas fecha no que já foi entregue, e o dinheiro do estoque não é gasto.

school-title = Escola de estado-maior
school-lever = Formação dos oficiais
school-rule-line = Regra histórica: a cada ano sai das escolas uma turma de 1/{ $years } do corpo de oficiais, sem custo no orçamento.
school-fixed-note = Fixado pelo governo: a escola compra serviços (instrutores e cursos) do orçamento militar, antes do resto das forças.
school-share = Parte do orçamento militar
school-step-tip = Muda a parte em 1 %.
school-pace = Custa { $cost } por semana; a turma do ano sai { $speed }× mais depressa que pela regra (no máximo { $max }×, a partir de { $at }).
school-none = Nada na escola: nenhuma turma nova; o corpo fica como está.
school-note = A turma aprende o que a escola ensina: a doutrina nova quando a guerra blindada chega ao estágio industrial, a tradição até lá. Um exército sem tradição registrada que paga a escola funda uma, a partir do corpo que tem.

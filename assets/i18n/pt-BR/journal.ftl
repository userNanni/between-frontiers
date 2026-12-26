## Janela de agendas (J) e o painel lateral do mapa.

bar-journal = Agendas
journal-title = Agendas
journal-not-ready = As agendas aparecem depois do primeiro dia da campanha.
journal-empty = Nada em curso: nem fila, pesquisa, alerta fiscal ou movimento para acompanhar.
journal-pin = Fixar no painel
journal-unpin = Desafixar
journal-pinned = fixada
journal-unknown = sem leitura agora: a simulação só guarda a condição mais fraca
journal-measured = agora { $value }
journal-limit-at-least = precisa ≥ { $value }
journal-limit-at-most = precisa ≤ { $value }
journal-weeks = { $weeks } sem.
journal-enter = CONDIÇÕES DE INÍCIO
journal-milestones = MARCOS
journal-forces = FATORES
journal-exit = CONDIÇÕES DE ENCERRAMENTO
journal-completes = AO COMPLETAR
journal-open-budget = Abrir o orçamento
journal-open-money = Abrir moeda e dívida
journal-open-laws = Abrir as leis
journal-open-research = Abrir a pesquisa
journal-group-politics = Política
journal-group-fiscal = Tesouro e moeda
journal-group-works = Obras
journal-group-research = Pesquisa

journal-works-title = Fila de obras
journal-works-cause = Todo nível novo, público ou privado, espera numa fila nacional pelos pontos de construção da construção civil. As obras recebem os pontos na ordem da fila, cada uma no máximo um vinte e seis avos do custo por semana.
journal-works-enter = Obras na fila
journal-works-exit = Fila vazia
journal-works-progress = { $public } públicas · { $private } privadas
journal-works-completes = Cada nível pronto começa a funcionar e as obras seguintes sobem na fila.
journal-work-line = { $building } · { $state }
journal-force-points = Pontos de construção entregues por semana
journal-bottleneck-builders = A construção civil atendeu só { $met } da demanda
journal-bottleneck-price = A construção custa { $price } do preço-base
journal-bottleneck-input = Falta { $good }: { $met } da demanda atendida

journal-large-title = { $building } em { $state }
journal-large-cause = A maior obra pública da fila: { $points } pontos de construção.
journal-large-enter = Lugar na fila
journal-large-points = Pontos de construção entregues
journal-large-exit = Pontos que faltam
journal-force-ahead = Obras à frente na fila
journal-force-min-weeks = Prazo mínimo de uma obra
journal-weeks-left = cerca de { $weeks } para terminar no ritmo da última semana
journal-weeks-beyond = mais de { $weeks } no ritmo da última semana
journal-waiting = esperando: as obras anteriores levam todos os pontos
journal-large-completes = A obra ({ $building }) abre e o Estado deixa de pagar por ela.

journal-research-title-focus = Pesquisando { $tech }
journal-research-title-auto = A caminho: { $tech }
journal-research-cause-focus = A tecnologia que o governo escolheu pesquisar.
journal-research-cause-auto = Sem foco escolhido: o país distribui a pesquisa sozinho. Estes são os protótipos mais perto da indústria.
journal-research-enter-focus = Foco escolhido
journal-research-enter-auto = Sem foco escolhido
journal-research-milestone = { $tech } → { $stage }
journal-research-exit = Chega ao estágio { $stage }
journal-research-progress = rumo a { $stage }
journal-research-completes = A tecnologia chega ao estágio { $stage }; no industrial, os métodos dela começam a subir a produtividade.

journal-cond-cash = Caixa do Tesouro
journal-cond-kept = Parte das compras planejadas mantida
journal-cond-room = Folga de déficit que a dívida deixa
journal-cond-defaults = Calotes até agora
journal-cond-year = Ano
journal-cond-inflation = Inflação
journal-cond-measure = { $measure }

journal-force-balance = Saldo da última semana, num ano nesse ritmo

journal-unfunded-title = Tesouro no vermelho
journal-unfunded-cause = O Tesouro ficou com o caixa negativo porque não conseguiu vender todos os títulos. Quanto maior a falta de caixa, maior o corte nas compras. Com os impostos na regra automática, as alíquotas sobem a cada ano de caixa negativo, até um teto.
journal-unfunded-completes = O Tesouro volta a tomar emprestado e os cortes param.
journal-force-kept = Compras mantidas pela regra de orçamento
journal-force-tax-rule = Correção fiscal da regra de imposto

journal-purchases-title = Compras cortadas
journal-purchases-cause = A regra de orçamento corta as compras do Estado quando o Tesouro não conseguiu tomar emprestado ou quando os juros levam da receita mais do que a regra tolera.
journal-purchases-progress = { $kept } das compras planejadas mantidas
journal-purchases-completes = O Estado volta a comprar o plano inteiro.
journal-force-interest = Parte da receita que vai para juros

journal-debt-title = Dívida fechando o crédito
journal-debt-cause = A regra da dívida deixa o Estado tomar emprestado para compras enquanto dívida e juros estão baixos e estreita a folga conforme sobem. Esta entrada abre quando a dívida já tomou metade da folga que um país sem dívida teria.
journal-debt-closed = Sem folga: o Estado não toma nada emprestado para compras
journal-debt-progress = { $room } da folga sobrando
journal-debt-completes = As compras ficam só na receita; o déficit para de crescer.
journal-force-debt-gdp = Dívida sobre o PIB
journal-force-bond-rate = Juro dos títulos novos

journal-shutout-title = Sem crédito externo
journal-shutout-cause = Depois de um calote os credores estrangeiros somem por anos e o prêmio de risco fica alto ({ $defaults } até agora).
journal-shutout-back = Os credores estrangeiros voltam em { $year }
journal-shutout-completes = A poupança estrangeira volta a comprar os títulos.
journal-force-default-history = Histórico de calote que o prêmio lê

journal-inflation-title = Inflação acima da meta
journal-inflation-cause-subordinate = Os preços sobem mais rápido que a meta do banco central. O banco obedece ao Tesouro e compra os títulos que ninguém compra.
journal-inflation-cause-autonomous = Os preços sobem mais rápido que a meta do banco central. O banco autônomo sobe a taxa para segurar.
journal-inflation-completes = Inflação de volta à meta.
journal-force-policy-rate = Taxa do banco central
journal-force-monetized = Moeda criada fora da regra
journal-force-expected = Inflação esperada

journal-movement-title = Movimento: { $movement }
journal-movement-cause = { $desc }
journal-movement-progress = { $support } de apoio
journal-movement-exit = Sem a causa, o apoio cai à metade a cada { N($years, "ano", "anos") }
journal-goal-law = Aprovar { $law }
journal-goal-independence = Independência
journal-goal-revision = Recuperar território e posição perdidos
journal-goal-peace = Acabar com a guerra
journal-force-pressure = Pressão da causa
journal-force-growth = Crescimento por ano com pressão máxima
journal-force-weakest = Folga da condição mais fraca: { $measure }
journal-force-leader = Líder do movimento
journal-force-history = Pressão histórica

journal-pending-title = Lei pedida: { $law }
journal-pending-cause = O governo pediu esta lei; o sistema de política a aprova.
journal-pending-enter = Pedida
journal-pending-exit = Aprovada
journal-pending-completes = { $law } em vigor.

journal-changes-title = Mudanças de lei
journal-changes-cause = Leis que mudaram nesta campanha. Legitimidade: { $legitimacy }.
journal-changes-enter = Mudanças
journal-change-line = { $from } → { $to }
journal-force-legitimacy = Legitimidade

outliner-title = Acompanhamento
journal-war-group = Guerra
outliner-crisis-answer = { ART($rival, caps: 1) } { $article ->
    [os] exigem: cabe a nós responder
    [as] exigem: cabe a nós responder
   *[other] exige: cabe a nós responder
}
outliner-crisis-refused = { ART($rival, caps: 1) } { $article ->
    [os] recusaram a nossa exigência
    [as] recusaram a nossa exigência
   *[other] recusou a nossa exigência
}
outliner-crisis-refused-line = Cabe a nós declarar ou recuar. Clique para ver.
outliner-answer-line = { $weeks ->
    [0] Responder nesta semana. Clique para ver.
    [1] Responder em 1 semana. Clique para ver.
   *[other] Responder em { $weeks } semanas. Clique para ver.
}
outliner-war = Em guerra contra { ART($enemy) }
outliner-war-line = Clique para abrir a janela Guerra.
outliner-war-allies = { $allies ->
    [1] Com 1 aliado. Clique para abrir a janela Guerra.
   *[other] Com { $allies } aliados. Clique para abrir a janela Guerra.
}
outliner-rival-mobilized = { ART($rival, caps: 1) } { $article ->
    [os] mobilizaram na crise
    [as] mobilizaram na crise
   *[other] mobilizou na crise
}
outliner-rival-mobilized-line = Nós não. Clique para mobilizar.
outliner-rival-mobilized-none = Nós não, e não temos reserva.
outliner-proposal = { ART($country, caps: 1) } { $article ->
    [os] propõem: { $kinds }
    [as] propõem: { $kinds }
   *[other] propõe: { $kinds }
}
outliner-proposal-line = { $count ->
    [one] Responder em { $weeks } semana. Clique para ver.
   *[other] Responder em { $weeks } semanas. Clique para ver.
}
outliner-journal = Agendas →
outliner-works = Obras
outliner-works-count = { $public } públicas · { $private } privadas
outliner-works-none = A fila está vazia.
outliner-weeks = ~{ $weeks } sem.
outliner-weeks-beyond = > { $weeks } sem.
outliner-waiting = esperando
outliner-work-tip-public = Obra pública, { $done } construída. Clique para o orçamento e a fila inteira.
outliner-work-tip-private = Obra privada, { $done } construída. Clique para o orçamento e a fila inteira.
outliner-research = Pesquisa
outliner-research-focus = foco
outliner-research-auto = foco automático
outliner-research-none = Nada a caminho.
outliner-pinned = Agendas fixadas
outliner-pinned-none = Fixe agendas na janela Agendas (J).
outliner-pinned-closed = Uma agenda fixada foi encerrada.

journal-difference = diferença de { $value }
journal-agendas = Agendas
journal-agendas-none = Nenhum alerta fiscal, movimento ou lei em curso agora.
journal-followed = Acompanhamento
journal-followed-hint = Obras e pesquisa: progresso para acompanhar, sem condição que as encerre.
journal-work-line-many = { $building } ×{ $count } · { $state }
journal-work-line-states = { $building } em { N($states, "estado", "estados") }
journal-noworks-title = Sem verba para obra pública nova
journal-noworks-cause = Todo mês o Estado começa obras públicas com o caixa acima da reserva de { $weeks } semanas de receita, menos o que as obras da fila ainda custam, mais o que a regra da dívida deixa tomar para obra. Essa soma está em zero ou abaixo: a fila não recebe obra pública nova.
journal-cond-works-budget = Verba para obra pública nova
journal-force-over-reserve = Caixa acima da reserva de { $reserve }
journal-force-committed = Ainda a pagar das obras públicas da fila
journal-force-borrowing = Empréstimo que a regra da dívida permite para obra
journal-noworks-completes = As obras públicas voltam a começar, pelos pesos do orçamento.
journal-bottleneck-cash = Sem verba para obra pública nova: o caixa acima da reserva não cobre a fila
outliner-research-focus-tip = O governo escolheu esta tecnologia na tela de Pesquisa (R).
outliner-research-auto-tip = Sem foco: o país distribui o esforço de pesquisa sozinho. Escolha um foco na tela de Pesquisa (R).

journal-revolt-title = Um país nasceu em revolta: { $country }
journal-revolt-cause = { ART($owner, caps: 1) } { V($owner, "recusou", "recusaram") } a independência e { ART($country) } se { V($country, "proclamou", "proclamaram") } sem acordo. Começou uma guerra colonial: a metrópole quer a união de volta e luta com a guarnição e os homens que desembarca; o país novo luta com irregulares, armados aos poucos.
journal-revolt-irregulars = Combatentes irregulares
journal-revolt-armed = Desses, armados
journal-revolt-landed = Homens desembarcados pela metrópole
journal-revolt-switch = Para jogar pelo país novo ou pela metrópole, troque de país no menu “…” da campanha, na tela de Campanhas.
journal-civil-title = Guerra civil { EM($country) }: { ART($rebels) } se proclamou
journal-civil-cause = O movimento { $movement } passou da marca com o governo sem legitimidade, e os estados com menos soldados por pessoa se proclamaram { $rebels }, com parte do exército. Lados: o governo { DE($country) } ({ $form }) quer a união de volta; os rebeldes querem { $goal }.
journal-civil-cond-movement = Apoio a { $movement } na proclamação
journal-civil-cond-legitimacy = Legitimidade do governo
journal-civil-rebel-states = Estados { DE($rebels) }
journal-civil-rebel-army = Soldados do exército que passaram { A($rebels) }
journal-civil-government-army = Soldados { DE($country) }
journal-civil-government-states = Estados que { ART($country) } ainda tem
journal-civil-exit-gives-up = O governo desiste (apoio à guerra { EM($country) }): o país passa a { $goal } e os estados dos rebeldes voltam a ele
journal-civil-exit-rebels-lose = { ART($rebels, caps: 1) } perde (irregulares armados; a união assinada na mesa): { $movement } recomeça de { $after } de apoio
journal-civil-switch = Para jogar pelo governo ou pelos rebeldes, troque de país no menu “…” da campanha, na tela de Campanhas.

journal-programme-title = Programa nuclear
journal-programme-cause = { $share } do PIB por ano para o Projeto: o dinheiro adianta a fissão, o enriquecimento e a bomba, e depois mantém a encomenda de ogivas, que depende do material físsil do mercado.
journal-programme-progress = { $done } de { $total } passos em produção
journal-programme-warheads = Ogivas prontas
journal-programme-months = Meses do passo em curso, no ritmo do último mês
journal-programme-where = Encerrar o programa se decide na aba Forças do Governo, em Programa nuclear.
journal-programme-where-test = Há ogiva para testar. O teste e o fim do programa se decidem na aba Forças do Governo, em Programa nuclear.
journal-programme-end = Encerrar o programa…
journal-programme-end-confirm = Confirmar o fim do programa
journal-programme-end-explain = O dinheiro para na hora; a pesquisa feita fica, as ogivas prontas ficam, e as usinas seguem rodando para o mercado. Um ponto de restauração é gravado antes.
journal-programme-test = Testar a arma…
journal-programme-test-confirm = Confirmar o teste
journal-programme-test-explain = O teste torna o arsenal conhecido de todos: até ele, os outros contam metade das suas ogivas. Ele é ouvido no mundo inteiro e não se desfaz. Um ponto de restauração é gravado antes.

# Navios e aviões que saem em janeiro.
journal-aging-title = Navios e aviões dão baixa em janeiro
journal-aging-cause = Chegam ao fim da vida e saem das forças em janeiro de { $year }; o equipamento vira sucata. Os países da IA repõem os seus; os seus, você encomenda em Forças.
journal-aging-type = { $unit }
journal-under-one = menos de 1
journal-whole-tip = A conta é de { $n }: as idades de 1925 foram espalhadas por igual, e a cada ano chega ao fim da vida uma fração.
journal-aging-cost = Repor na geração mais nova, a preços de hoje

outliner-partner-left = Pacto rompido: { $treaty }
outliner-partner-left-line = { ART($country, caps: 1) } { $article ->
    [os] saíram sem aviso. Clique para ver.
    [as] saíram sem aviso. Clique para ver.
   *[other] saiu sem aviso. Clique para ver.
}

# O que passou a correr contra o país do jogador (H5, H6). $weight: "+20 %".
outliner-agenda-against = Agenda contra nós: { $country }
outliner-agenda-against-line = { $name }, { $weight }. Clique para ver.
outliner-push-against = Pressão por guerra: { $country }
outliner-push-against-line = O povo cobra guerra contra nós: { $weight }.
outliner-push-against-grew = Cresceu contra nós: agora { $weight }.

# Personagem histórico que surgiu ou morreu nos últimos doze meses (H7).
outliner-character-appeared = Surgiu { $name }
outliner-character-died = Morreu { $name }
outliner-character-line = { $country }. { $role }
outliner-character-movement = Movimento: { $name }
outliner-character-group = Grupo: { $name }

# A munição da frente racionada (MU1).
outliner-ammo = Munição racionada
outliner-ammo-line = A frente recebe { $share } do que pede.

# A queda da maior bolsa do mundo (ET4).
outliner-crowd = Multidão diante de um prédio
outliner-crowd-line = O homem no alto era um operário.
outliner-crowd-tip = Uma multidão se juntou diante de um prédio do centro financeiro ao ver um homem no alto. Era um operário trabalhando.
outliner-crowd-cause = { $country }: as ações caíram { $fall } ou mais desde o pico. Clique para ver em Moeda e dívida.

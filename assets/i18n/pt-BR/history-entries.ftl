# As entradas históricas do país (H2, regra history_entries), nas Agendas.

journal-history = Trilho histórico
journal-history-now = Trilho histórico aberto
journal-history-hint = As entradas dizem o que a história fez neste país e quando. A partida só mede: nada aqui empurra o país.
journal-history-pressure-hint = A entrada aberta reforça os movimentos que pedem as leis que ainda faltam. A força deles cresce em proporção à margem que já têm.
history-rule-on = Regra de partida: pressão histórica. As entradas, a pressão da história, o casus belli, a pressão popular por guerra, as agendas e os personagens estão ligados juntos. Só assim o século tende a seguir a história, e mesmo assim ele desvia com o que muda na partida.
history-rule-off = Sem a regra de partida pressão histórica; ligados só: { $parts }. A história segue as causas simuladas, sem promessa de resultado histórico.
history-rule-part-casus_belli = casus belli
history-rule-part-characters = personagens
history-rule-part-history_agendas = agendas
history-rule-part-history_entries = entradas
history-rule-part-history_pressure = pressão da história
history-rule-part-history_war_push = pressão popular por guerra
history-pressure = Pressão da história
history-war-push = Pressão popular por guerra
history-war-push-hint = Enquanto uma entrada aberta tem um marco de guerra que ainda não veio, o povo do país cobra essa guerra: a IA soma a pressão ao valor de uma exigência ao alvo e ao ganho de entrar numa guerra contra ele. Cresce perto da janela do marco e some quando ele vem ou a entrada fecha.
history-war-push-line = { ART($by, caps: 1) } contra { ART($against) }
history-war-push-against-you = { ART($by, caps: 1) } contra você
history-war-push-own = Seu povo cobra guerra contra { ART($against) }; a decisão é sua
history-agendas = Agendas das potências
history-agendas-hint = Enquanto a condição de uma agenda vale, a IA do país soma o peso dela, por nome, ao valor de exigir dos alvos, ao ganho de entrar em guerra contra eles e à hostilidade com que escolhe o inimigo principal. A agenda nunca escolhe a ação: sem motivo não há exigência. Quando a condição deixa de valer, a agenda some.
history-agenda-title = { $country }: { $name }
history-agenda-on = vale agora
history-agenda-off = não vale agora
history-agenda-rearm = Também soma ao impulso de rearmar.
history-agenda-own = É a agenda do seu país: pesa só na IA; a decisão é sua.
history-characters = Personagens
history-characters-hint = Personagens históricos que movem uma entrada. Vivos e no posto, cada um muda o que a linha "Efeito" diz. Quem já governava antes de 1925 começa no cargo. Os outros aparecem por sorteio, dentro da janela e com a condição cumprida.
history-characters-death = Todos morrem pela mortalidade do país na idade deles, não na data da história.
history-characters-death-historical = Nenhum morre antes da data em que morreu na história. Depois dela, cada um pode morrer a qualquer mês, pela mortalidade do país na idade dele.
history-character-title = { $name } ({ $country })
history-character-agitator = Agitador do movimento { $movement }
history-character-group-leader = Líder do grupo { $group }
history-character-head = Chefe de governo
history-character-in-office = No cargo desde { $date }.
history-character-appeared = Apareceu em { $date }.
history-character-waiting = Janela de { $from } a { $to }; ainda não apareceu.
history-character-missed = Não apareceu na janela de { $from } a { $to }.
history-character-died = Morreu em { $date }, aos { $age } anos (na história, { $reference }).
history-character-office-ref = Na história, no cargo desde { $date }.
history-character-source = Fonte: Wikidata { $item }
history-character-effect-agitator = lidera o movimento { $movement } e soma { $share } da margem de uma causa que vale (nunca cria a causa); a lei que o movimento vence sai como liderada por ele
history-character-effect-group = move o apoio do grupo { $group } a { $laws } em { $share } de uma unidade de postura
history-character-effect-head = soma { $share } à legitimidade enquanto ocupa o cargo
history-character-effect-on = Efeito agora: { $effect }.
history-character-effect-off = Efeito quando estiver no posto: { $effect }.
history-character-effect-dead = Sem efeito: morreu. Vivo, { $effect }.
history-character-push = Hoje a pressão do movimento é de { $pressure }; sem ele, seria de { $without }.
history-character-push-none = Hoje a causa do movimento não vale, e ele não soma nada.
history-character-push-next = Apareceu neste mês: começa a somar no dia 1º do mês que vem.

# O trilho em linhas: situação, linha do tempo, condições e origem dos empurrões.
history-month = { $month } { $year }
history-how = Como funciona
history-rule = Regra de partida
history-rule-value-on = pressão histórica
history-rule-value-off = sem pressão histórica
history-state = Situação
history-state-open = aberta
history-state-waiting = ainda não abriu
history-state-missed = não abriu
history-state-done = concluída
history-state-failed = fechou incompleta
history-opened = Aberta em
history-closed = Fechada em
history-window = Janela
history-window-value = { $from } a { $to }
history-milestones = Marcos
history-count = { $done } de { $total }
history-timeline-tip = Acima da linha, os marcos na história. Abaixo, os da partida. O traço vertical é hoje; a parte grossa é a janela da entrada.
history-dates = História: { $reference } · Partida: { $date }
history-dates-pending = História: { $reference } · Partida: ainda não
history-late-same = no mesmo mês
history-late-before = { $months ->
    [1] 1 mês antes
   *[other] { $months } meses antes
}
history-late-after = { $months ->
    [1] 1 mês depois
   *[other] { $months } meses depois
}
history-late-overdue = { $months ->
    [1] 1 mês de atraso
   *[other] { $months } meses de atraso
}
history-late-came = veio
history-late-never = não veio
history-late-pending = ainda não
history-conditions = Condições
history-enter = Para abrir
history-enter-none = Nenhuma: abre com a janela.
history-exit = Para fechar incompleta
history-exit-failing = Condição sem valer por
history-exit-since = Sem valer desde
history-exit-holding = vale hoje
history-exit-closes = Se nada mudar, fecha em
history-years = { $years ->
    [1] 1 ano seguido
   *[other] { $years } anos seguidos
}
history-condition-law = Lei: { $law }
history-condition-not-law = Sem a lei: { $law }
history-condition-movement = Apoio: { $movement }
history-condition-unemployment = Desemprego
history-condition-legitimacy = Legitimidade
history-condition-dependence = Importado: { $good }
history-condition-least = { $now } (mínimo { $at })
history-condition-most = { $now } (máximo { $at })
history-condition-met = cumprida
history-condition-unmet = falta
history-plus = + { $share }
history-minus = − { $share }
history-pressure-value = + { $share } da margem
history-pressure-margin = Movimento sem margem não ganha nada.
history-from = Vem de: { $entries }
history-source = { $entry }: condições a { $proximity }, janela a { $window }
history-from-milestone = Vem da entrada "{ $entry }", pelo marco "{ $milestone }", que ainda não veio.
history-war-push-weight = No valor da guerra para a IA
history-agenda-weight = Peso na IA
history-agenda-targets = Alvos
history-agendas-others = Outras potências ({ $n })
history-characters-others = De outros países ({ $n })

history-entry-revisionist_rise = Ascensão revisionista
history-entry-fascist_regime = Regime fascista
history-entry-peace_preservation = Lei de Preservação da Paz
history-entry-national_mobilisation = Mobilização nacional
history-entry-revolution_from_above = Revolução vinda de cima
history-entry-new_deal = New Deal
history-entry-end_of_free_trade = Fim do livre comércio
history-entry-rearmament = Rearmamento
history-entry-social_insurance = Seguros sociais
history-entry-nanjing_decade = Década de Nanquim

history-milestone-political_police = Polícia política
history-milestone-state_unions = Sindicatos do Estado
history-milestone-single_party = Partido único
history-milestone-conscription = Serviço militar obrigatório
history-milestone-racial_laws = Leis raciais
history-milestone-censorship = Censura prévia
history-milestone-single_list = Lista única nas eleições
history-milestone-labour_requisition = Requisição de mão de obra
history-milestone-five_year_plan = Plano quinquenal
history-milestone-collectivisation = Coletivização
history-milestone-internal_passports = Passaporte interno
history-milestone-nkvd = NKVD
history-milestone-tva = Autoridade do Vale do Tennessee
history-milestone-wagner_act = Lei Wagner
history-milestone-social_security = Previdência social
history-milestone-fair_labor = Lei do trabalho justo
history-milestone-import_duties = Tarifa geral de importação
history-milestone-military_training = Treinamento militar obrigatório
history-milestone-health_insurance = Seguro-saúde
history-milestone-tariff_autonomy = Autonomia tarifária
history-milestone-factory_law = Lei das fábricas

# A agenda e a pressão popular no painel do país e no rascunho de exigência. $weight: "+20 %".
history-on-title = Agenda histórica
history-on-off = Não vale agora.
history-on-you = Contra você: { $weight }
history-on-targets = Alvos: { $targets } ({ $weight })
history-on-push = O povo cobra guerra contra { ART($against) }: { $weight }
history-on-push-you = O povo deste país cobra guerra contra você: { $weight }
history-on-against = Contra este país
history-on-against-you = O que corre contra você
history-on-agenda = { $country }, { $name }: { $weight }
history-on-pushed = { $country }, pressão popular por guerra: { $weight }
history-on-weight = A porcentagem entra na conta da IA ao exigir do alvo ou entrar em guerra contra ele.
history-on-open = Ver nas Agendas

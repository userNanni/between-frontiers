# Reassentamento da população numa guerra colonial (GC7, Agendas)
points-reason-resettle = Antes de reassentar a população de um estado
resettle-open = Reassentar a população: guerra com { ART($country) }…
resettle-open-ordered = Reassentar a população: guerra com { ART($country) } ({ $count ->
    [one] { $n } ordem dada
   *[other] { $n } ordens dadas
})…
resettle-title = Reassentamento da população: guerra com { ART($country) }
resettle-basis = A metrópole leva a população rural de um estado que controla para aldeias vigiadas, como o plano Briggs na Malásia e o reagrupamento na Argélia. O preço são mortes por fome e doença nos campos, dinheiro do tesouro e mais mobilização do movimento no resto da unidade.
resettle-rule = Move { $share } dos camponeses e assalariados rurais em { N($weeks, "semana", "semanas") } · Recruta entre os movidos: -{ $cut } · Mortes entre os movidos: { $deaths } por ano
resettle-moved-now = Movidos hoje
resettle-moved-now-value = { $share } da população da unidade ({ $people } pessoas)
resettle-candidates = Estados que podem ser reassentados
resettle-candidates-none = Nenhum estado da unidade sob nosso controle falta reassentar.
resettle-candidates-note = Os números são os desta semana. Mortos por ano: depois de todos movidos. Gasto: a mudança inteira, saída do tesouro ao longo das semanas.
resettle-col-state = Estado
resettle-col-people = Pessoas a mover
resettle-col-deaths = Mortos por ano
resettle-col-cost = Gasto do tesouro
resettle-col-rise = Alta da mobilização
resettle-col-order = Ordem
resettle-rise = +{ $value } p.p.
resettle-order = Reassentar…
resettle-confirm-explain = Reassentar { $state }: { $people } pessoas levadas em { N($weeks, "semana", "semanas") }; { $deaths } delas morrem por ano nos campos; { $cost } do tesouro; a mobilização do movimento sobe { $rise } p.p. no resto da unidade. A ordem não se desfaz.
resettle-confirm = Confirmar o reassentamento
resettle-orders = Ordens em curso
resettle-col-target = Meta
resettle-col-moved = Movidos
resettle-col-dead = Mortos
resettle-col-spent = Gasto
resettle-col-status = Situação
resettle-status-waiting = Começa no passo da semana
resettle-status-done = Concluído
resettle-status-weeks = { $weeks ->
    [one] Falta { $weeks } semana
   *[other] Faltam { $weeks } semanas
}
resettle-orders-note = A meta fica fixa no primeiro passo semanal. Os mortos seguem contando enquanto durar a guerra.

# As obras (D8), na janela do Governo: como a fila anda, as obras públicas, as privadas e o
# pedido de obra nova.

gov-tab-works = Obras
cmd-gov-tab-works = Governo: obras
    .short = Obras
works-stat-public = Obras públicas
works-stat-private = Obras privadas
works-stat-left = Falta pagar
works-stat-pace = Ritmo da semana passada
works-held-none = Nada trava a fila: cada obra recebe a parte inteira dos seus pontos.
works-held-cement = Trava a fila: falta cimento ({ $met } do pedido atendido). Todas as obras andam mais devagar até ele chegar.
works-held-steel = Trava a fila: falta aço ({ $met } do pedido atendido). Todas as obras andam mais devagar até ele chegar.
works-held-price = Trava a fila: a construção custa { $price } do preço-base, porque a fila é longa.
works-held-cash = Trava a fila: o Tesouro paga com atraso ({ $paid } da folha paga) e faltam { $short } para voltar a pagar em dia; nenhuma obra pública nova começa até lá.
works-queue = Obras públicas: { $n }
works-basis = Na ordem em que recebem os pontos de construção. Mudar a ordem muda quem recebe primeiro quando falta material.
works-order-arrival = Ordem de chegada (regra)
works-order-mine = Minha ordem
works-only-mine = Só a minha lista (a regra não propõe obra nova)
works-weights = O que a regra constrói
works-weights-note = O peso de cada tipo divide o dinheiro de obra nova.
works-progress-tip = { $done } de { $points } pontos de construção entregues.
works-none = Nenhuma obra pública na fila.
works-col-building = Obra
works-col-state = Estado
works-col-progress = Andamento
works-col-ready = Pronta em
works-col-has = Já tem
works-col-cost = Custo
works-fixed = { $building } (posição fixada)
works-ready-month = { $month } de { $year }
works-ready-tip = { N($weeks, "semana", "semanas") } no ritmo da semana passada, { $full } sem o que trava a fila. Falta pagar { $cost }.
works-cancel = Cancelar a obra
works-cancel-explain = Os pontos já pagos se perdem.
works-cancel-yes = Cancelar a obra
works-keep = Manter
works-private-show = Mostrar { N($n, "obra privada", "obras privadas") } da mesma fila
works-private-hide = Esconder { N($n, "obra privada", "obras privadas") }
works-private-note = São decisão de quem investe; o governo não as move nem cancela, mas elas usam os mesmos construtores.
works-new = Mandar construir
works-new-note = A obra entra no fim da sua ordem na hora, se a regra a aceitar, e leva { N($weeks, "semana", "semanas") } no ritmo de agora (pronta em { $ready }).
works-new-here = Só o que cabe em { $state }
works-new-everywhere = Todos os estados
works-new-here-none = Nada do que a regra aceita agora cabe neste estado.
works-new-step-building = 1. O que construir
works-new-step-state = 2. Onde construir: { $building }
works-kind = { $building } · { $states ->
    [1] 1 estado
   *[other] { $states } estados
} · desde { $cost }
works-levels-queued = { $levels } +{ $queued }
works-order = Mandar construir
works-nothing-buildable = Nenhuma obra que a regra aceite agora.
works-asked-row = Pedida: { $building } em { $state }. Entra na fila no próximo dia.
works-new-public = Obras públicas
works-new-factories = Fábricas do Estado
works-new-factories-note = O Tesouro paga a obra, e os níveis são do Estado: o lucro ou o prejuízo deles vai ao orçamento, e eles não fecham pelo prejuízo (só você os fecha, no painel do estado). A fábrica usa o método das outras do mesmo tipo no país, ou o fixado pelo governo.
works-search = Buscar prédio
works-search-none = Nenhum prédio com esse nome.
works-sector = { $marker } { $sector } · { $n }
works-fits = { $states ->
    [1] cabe em 1 estado
   *[other] cabe em { $states } estados
}
works-from = desde { $cost }

# The war window's "Frentes" tab and the map's "Frentes" lens (switch fronts).
war-tab-war = Guerra
war-tab-fronts = Frentes
fronts-basis = Cada frente é um trecho da linha que você desenha no mapa, com as divisões que você manda para ela. O trecho da linha sem frente fica vazio, e o inimigo entra se atacar. Toda mudança vale na hora; a lente "Frentes" do mapa mostra a linha.
fronts-strip = { $fronts ->
    [1] 1 frente
   *[other] { $fronts } frentes
} · na reserva: { $reserve ->
    [1] 1 divisão
   *[other] { $reserve } divisões
} ({ $reserve_men } homens) · a caminho: { $moving } · sem frente: { $idle }
fronts-uncovered = Linha sem frente: { $km } km descobertos ({ $states }). O inimigo entra sem combate onde atacar.
fronts-reinforced = Na última semana a reserva reforçou { $front }.
fronts-heading = Frentes
fronts-none = Nenhuma frente: toda a linha está descoberta.
fronts-front-name = Frente contra { ART($enemy) }
fronts-front-figures = { $states ->
    [1] 1 estado
   *[other] { $states } estados
} · { $km } km · { $density } homens por km · { $divisions ->
    [1] 1 divisão
   *[other] { $divisions } divisões
}
fronts-front-incoming = { $n ->
    [1] 1 a caminho
   *[other] { $n } a caminho
}, a última chega em { $weeks ->
    [1] 1 semana
   *[other] { $weeks } semanas
}
fronts-orders = Postura contra cada inimigo
fronts-orders-note = Vale para todas as frentes contra o inimigo, inclusive as que ainda vão abrir, até você tratar uma delas de outro jeito nos botões dela, abaixo.
fronts-orders-waiting = Sem frente aberta: a ordem vale quando ela abrir.
fronts-orders-apart-attack = Ordem geral: atacar. { $n } de { $m } { $count ->
    [1] frente
   *[other] frentes
} atacando.
fronts-orders-apart-hold = Ordem geral: segurar. { $n } de { $m } { $count ->
    [1] frente
   *[other] frentes
} atacando.
fronts-exception = exceção
fronts-objective = Objetivo: { $state }
fronts-objective-none = nenhum
fronts-objective-other = { $state } ({ $country })
fronts-objective-chosen = Objetivo escolhido no mapa: { $state }
fronts-objective-set = Fixar o objetivo
fronts-draw-map = Desenhar no mapa
fronts-draw-list = Editar os estados
fronts-select-front = Selecionar as divisões
fronts-more = Mais opções da frente
fronts-delete = Apagar a frente…
fronts-new = Nova frente contra { ART($enemy) }
fronts-drawing = Desenhando a frente contra { ART($enemy) }
fronts-drawing-help = Clique nos estados da linha, no mapa, para pôr ou tirar. { $states ->
    [1] 1 estado
   *[other] { $states } estados
}, { $km } km de linha. Enter conclui, Escape cancela.
fronts-draw-save = Salvar a frente
fronts-draw-cancel = Cancelar
fronts-line-state = { $state } · { $km } km · contra { ART($enemies) }
fronts-confirm-draw = Os estados que saem desta frente ficam sem frente: { $km } km de linha descobertos, onde o inimigo entra sem combate. Salvar assim?
fronts-confirm-delete = Apagar a frente deixa { $km } km de linha descobertos, e as divisões dela ficam sem frente (não lutam nem reforçam). Apagar?
fronts-confirm-send = Mandar estas divisões embora deixa frentes sem nenhuma divisão: { $km } km de linha descobertos. Mandar assim?
fronts-confirm-yes = Confirmar
fronts-confirm-no = Manter como está
fronts-divisions = Divisões
fronts-show-all = Todas
fronts-show-moving = A caminho
fronts-place-reserve = Reserva
fronts-place-idle = Sem frente
fronts-place-gone = Frente apagada
fronts-select-kind = Selecionar por tipo:
fronts-kind = { $unit }, geração { $generation }
fronts-select-clear = Limpar a seleção
fronts-selected = { $n ->
    [1] 1 divisão selecionada
   *[other] { $n } divisões selecionadas
} · { $men } homens. Clique numa linha para pôr ou tirar; Shift e clique, ou arrastar sobre as linhas, pega o intervalo.
fronts-send = Mandar para:
fronts-send-to = { $place } (até { $weeks ->
    [1] 1 semana
   *[other] { $weeks } semanas
} de trem)
fronts-divisions-none = Nenhuma divisão aqui.
fronts-division = Nº { $id } · { $unit }, geração { $generation }
fronts-men = { $men } homens
fronts-arrives = { $place }, chega em { $weeks ->
    [1] 1 semana
   *[other] { $weeks } semanas
}
lens-ties-fronts = Frentes: as suas, e a linha descoberta
legend-fronts-none = Sem frentes desenhadas: a regra está desligada ou o país não está em guerra.
legend-fronts-front = Frente contra { ART($enemy) }
legend-fronts-objective = Objetivo da frente (hachurado)
legend-fronts-open = Linha sem frente: { $km } km
tip-fronts-front = Frente contra { ART($enemy) } · { $density } homens por km · { $divisions ->
    [1] 1 divisão
   *[other] { $divisions } divisões
}
tip-fronts-open = Sem frente: { $km } km descobertos
tip-fronts-objective = Objetivo da frente contra { ART($enemy) }
points-reason-front = Antes de deixar linha sem frente
fronts-see = Ver a frente no mapa

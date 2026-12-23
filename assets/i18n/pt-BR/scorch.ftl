# Terra arrasada (Agendas e janela da guerra)
points-reason-scorch = Antes de ordenar terra arrasada
scorch-open = Terra arrasada contra { ART($country) }…
scorch-open-ordered = Terra arrasada contra { ART($country) } (ordem dada)…
scorch-title = Terra arrasada contra { ART($country) }
scorch-basis = Com a ordem dada, a região que passar ao lado deste inimigo perde parte dos edifícios na semana em que cai, indústria, minas e energia primeiro: { $first } na primeira semana de luta, até { $cap } em { N($weeks, "semana", "semanas") }. Vale contra todo o lado do inimigo e também para a terra que o país ocupa. O que queimou volta pela fila de obras.
scorch-status-ordered = A ordem está dada.
scorch-status-none = Nenhuma ordem dada.
scorch-order = Terra arrasada
scorch-order-given = ordem dada
scorch-regions = Regiões em luta com este inimigo
scorch-regions-none = Nenhuma região do país está em luta com este inimigo nesta semana.
scorch-alike = { $weeks ->
    [0] Em todas, a luta começou nesta semana; { $burn } dos níveis queimariam se caíssem agora.
    [1] Em todas, 1 semana de luta; { $burn } dos níveis queimariam se caíssem agora.
   *[other] Em todas, { $weeks } semanas de luta; { $burn } dos níveis queimariam se caíssem agora.
}
scorch-col-state = Região
scorch-col-levels = Níveis de edifício
scorch-col-output = Da produção do país
scorch-col-weeks = Semanas de luta
scorch-col-burn = Queimaria se caísse agora
scorch-burn-note = A parte dos níveis destruída se a região caísse nesta semana. Sobe a cada semana de luta.
scorch-burned = O que já queimou
scorch-burned-line = { $state }, ao cair para { ART($to) } em { $date }: { N($levels, "nível destruído", "níveis destruídos") } ({ $share }).
scorch-give = Dar a ordem…
scorch-give-confirm = Confirmar a terra arrasada
scorch-give-explain = A ordem vale até ser retirada. Um ponto de restauração é gravado antes.
scorch-withdraw = Retirar a ordem…
scorch-withdraw-confirm = Confirmar a retirada
scorch-withdraw-explain = Sem a ordem, a região que cair passa inteira ao inimigo.

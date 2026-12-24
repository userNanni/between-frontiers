# Monumentos por decisão (screens/monuments.rs; docs/monuments.pt-BR.md).

monuments-open = Monumentos ({ $n ->
        [one] { $count } disponível
       *[other] { $count } disponíveis
    })
monuments-title = Monumentos
monuments-basis = Uma decisão rara: cada monumento se ergue uma vez só, no lugar em que a história o pôs, por quem governa o estado. O Tesouro paga a obra semana a semana.
monuments-none = Nenhum monumento da lista fica em estado do país.
monuments-line = { $state } · { $standing }
monuments-available = pode começar
monuments-needs = falta uma condição
monuments-occupied = estado ocupado pelo inimigo
monuments-busy = outro monumento em obras no estado
monuments-in-works = em obras, { $share } prontos
monuments-done = concluído em { $date }
monuments-cost = Custa cerca de { $cost } e leva pelo menos { $time }.
monuments-need-law = Lei em vigor: { $name }
monuments-need-not-law = Sem a lei: { $name }
monuments-need-technology = Tecnologia dominada: { $name }
monuments-need-year = A partir de { $year }
monuments-need-great-war = Depois de uma grande guerra, vivida pelo país e já terminada
monuments-need-civil-war = Depois de uma guerra civil terminada
monuments-build = Construir…
monuments-authorise = Autorizar…
monuments-build-yes = Construir
monuments-authorise-yes = Autorizar
monuments-on-map = Ver no mapa
monuments-explain = { $name }: a obra entra no fim da fila de obras públicas, a cerca de { $cost } pelo preço de hoje, e não termina em menos de { $time }. Cancelar perde o que já foi pago.
monuments-explain-private = É uma obra privada que o Estado autoriza; por enquanto o Tesouro também paga por ela.
monuments-effect = Pronto, soma { $gain } ponto de legitimidade, que se apaga aos poucos em { $years } anos. A soma dos monumentos do país não passa de { $most } pontos.
monuments-restore-point = Um ponto de restauração é gravado antes.
monuments-sent = Ordem enviada: { $name } entra na fila de obras amanhã.
monuments-months = { $n ->
        [one] { $count } mês
       *[other] { $count } meses
    }
monuments-years = { $n ->
        [one] { $count } ano
       *[other] { $count } anos
    }
monuments-years-and-months = { $years } e { $months }

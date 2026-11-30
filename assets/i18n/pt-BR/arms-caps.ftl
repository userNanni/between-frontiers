## Tetos de armas por tipo dos tratados (AL1 a AL6): a encomenda e a denúncia nas Agendas
arms-units-armor = { $count ->
    [0] nenhum tanque
    [one] { $n } tanque
   *[other] { $n } tanques
}
arms-units-aircraft = { $count ->
    [0] nenhum avião
    [one] { $n } avião
   *[other] { $n } aviões
}
arms-units-submarines = { $count ->
    [0] nenhum submarino
    [one] { $n } submarino
   *[other] { $n } submarinos
}
arms-units-artillery = { $count ->
    [0] nenhum canhão
    [one] { $n } canhão
   *[other] { $n } canhões
}
arms-units-army = { $n } homens
arms-units-capital_ships = { $n } toneladas de navios capitais
arms-units-carriers = { $n } toneladas de porta-aviões
orders-arms-cap = Teto do tratado: { $cap }. O país tem e encomendou: { $held }.
orders-arms-allowed = O país já decidiu passar deste teto: cada mês acima dele é uma quebra do acordo.
orders-arms-cut = A encomenda será cortada no teto: { $count ->
    [0] nenhum elemento entra.
    [one] entra { $kept } elemento.
   *[other] entram { $kept } elementos.
}
orders-arms-breach = Passar do teto…
orders-arms-breach-explain = O país passa do teto do tratado nesta categoria até o fim da partida. Cada mês acima dele é uma quebra do acordo: as duas reputações caem, e os outros signatários ganham causa e podem suspender o que davam em troca.
orders-arms-breach-yes = Passar do teto
agreements-arms-caps = Tetos de armas que o acordo põe no país: { $caps }.
agreements-arms-denounce = Denunciar os limites de armas…
agreements-arms-explain = Os tetos por tipo caem na hora. { $clauses ->
    [one] A cláusula conta
   *[other] Cada uma das { $clauses } cláusulas conta
} como quebrada inteira, valendo doze meses acima do teto: { $cost } para os outros signatários, com as duas reputações. O teto de homens fica.
agreements-arms-yes = Denunciar os limites

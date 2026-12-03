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
orders-arms-secret = Passar em segredo…
orders-arms-secret-explain = O país passa do teto escondido, sem quebra pública. Cada mês acima dele deixa indício, que a comissão de controle ou a informação dos outros podem achar; com indício alto, os outros signatários desconfiam e a relação piora um pouco. Descoberto, vale como quebra de todos os meses escondidos.
orders-arms-secret-yes = Passar em segredo
orders-arms-secret-state = Em segredo: indício de { $evidence }, escondido há { $count ->
    [one] { $months } mês.
   *[other] { $months } meses.
}
orders-arms-secret-chance = Chance de ser descoberto neste mês: { $chance }.
orders-arms-secret-chance-inspected = Chance de ser descoberto neste mês: { $chance }, com a comissão de controle do acordo trabalhando.
orders-arms-secret-chance-blind = Chance de ser descoberto neste mês: { $chance }. A comissão de controle do acordo só inspeciona o próprio país: a quebra guardada fora escapa dela, e só a informação dos outros pode achá-la.
orders-arms-secret-suspected = { $count ->
    [one] Um signatário já desconfia.
   *[other] { $count } signatários já desconfiam.
}
agreements-suspects = O país desconfia de que rearmam em segredo: { $countries }.
agreements-suspected-by = Desconfiam de que o país rearma em segredo: { $countries }.
## AL10: fabricar fora, sob uma cláusula de cooperação militar
orders-arms-where = Onde o país fabrica e treina em segredo
orders-arms-where-home = Em casa: indício de { $evidence } por mês
orders-arms-where-host = No território { $article ->
    [o] do
    [a] da
    [os] dos
    [as] das
   *[other] de
} { $country }: indício de { $evidence } por mês
orders-arms-where-host-party = No território { $article ->
    [o] do
    [a] da
    [os] dos
    [as] das
   *[other] de
} { $country }: indício de { $evidence } por mês (parte do acordo que põe o teto, vê como em casa)
orders-arms-where-lapsed = Acabou a cooperação militar { $article ->
    [o] do
    [a] da
    [os] dos
    [as] das
   *[other] de
} { $country }: o que está lá deixa indício como em casa.
orders-arms-where-none = Nenhum país dá ao nosso a cooperação militar. Ela se pede na mesa de acordos, como a URSS deu à Alemanha depois de Rapallo.
orders-arms-where-note = Fora, longe dos olhos dos signatários, cada mês deixa { $share } do indício de casa. A escolha vale para todos os tetos passados em segredo; a chance de descoberta e a comissão de controle seguem iguais.
orders-arms-where-note-blind = Fora, longe dos olhos dos signatários, cada mês deixa { $share } do indício de casa, e a comissão de controle não o vê. A escolha vale para todos os tetos passados em segredo.

## Treaty caps on arms by type (AL1 to AL6): the order and the denunciation in the Agendas
arms-units-armor = { $count ->
    [0] no tanks
    [one] { $n } tank
   *[other] { $n } tanks
}
arms-units-aircraft = { $count ->
    [0] no aircraft
    [one] { $n } aircraft
   *[other] { $n } aircraft
}
arms-units-submarines = { $count ->
    [0] no submarines
    [one] { $n } submarine
   *[other] { $n } submarines
}
arms-units-artillery = { $count ->
    [0] no guns
    [one] { $n } gun
   *[other] { $n } guns
}
arms-units-army = { $n } men
arms-units-capital_ships = { $n } tons of capital ships
arms-units-carriers = { $n } tons of carriers
orders-arms-cap = Treaty cap: { $cap }. The country has and has on order: { $held }.
orders-arms-allowed = The country already chose to pass this cap: every month above it breaks the agreement.
orders-arms-cut = The order will be cut to the cap: { $count ->
    [0] no element goes in.
    [one] { $kept } element goes in.
   *[other] { $kept } elements go in.
}
orders-arms-breach = Pass the cap…
orders-arms-breach-explain = The country goes past the treaty's cap in this category until the end of the game. Every month above it breaks the agreement: both reputations fall, and the other signatories gain a cause and may suspend what they gave in return.
orders-arms-breach-yes = Pass the cap
agreements-arms-caps = Caps on arms the agreement puts on the country: { $caps }.
agreements-arms-denounce = Denounce the arms limits…
agreements-arms-explain = The caps by type fall at once. { $clauses ->
    [one] The clause counts
   *[other] Each of the { $clauses } clauses counts
} as broken whole, worth twelve months above the cap: { $cost } to the other signatories, with both reputations. The cap on men stays.
agreements-arms-yes = Denounce the limits
orders-arms-secret = Pass it in secret…
orders-arms-secret-explain = The country goes past the cap in hiding, with no public breach. Every month above it leaves evidence, which the control commission or the others' intelligence may find; with high evidence the other signatories suspect, and relations worsen a little. Found, it counts as a breach for every month hidden.
orders-arms-secret-yes = Pass it in secret
orders-arms-secret-state = In secret: evidence at { $evidence }, hidden for { $count ->
    [one] { $months } month.
   *[other] { $months } months.
}
orders-arms-secret-chance = Chance of being found this month: { $chance }.
orders-arms-secret-chance-inspected = Chance of being found this month: { $chance }, with the agreement's control commission at work.
orders-arms-secret-suspected = { $count ->
    [one] One signatory already suspects.
   *[other] { $count } signatories already suspect.
}
agreements-suspects = The country suspects these of rearming in secret: { $countries }.
agreements-suspected-by = These suspect the country of rearming in secret: { $countries }.

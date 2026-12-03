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
orders-arms-secret-chance-blind = Chance of being found this month: { $chance }. The agreement's control commission inspects only the country itself: the breach kept abroad escapes it, and only the others' intelligence can find it.
orders-arms-secret-suspected = { $count ->
    [one] One signatory already suspects.
   *[other] { $count } signatories already suspect.
}
agreements-suspects = The country suspects these of rearming in secret: { $countries }.
agreements-suspected-by = These suspect the country of rearming in secret: { $countries }.
## AL10: making arms abroad, under a military cooperation clause
orders-arms-where = Where the country makes arms and trains in secret
orders-arms-where-home = At home: { $evidence } evidence a month
orders-arms-where-host = On the territory of { $named }: { $evidence } evidence a month
orders-arms-where-host-party = On the territory of { $named }: { $evidence } evidence a month (a party to the agreement that sets the cap, it sees as at home)
orders-arms-where-lapsed = Military cooperation with { $named } has ended: what is kept there leaves evidence as at home.
orders-arms-where-none = No country gives ours military cooperation. It is asked for at the negotiation table, as the USSR gave it to Germany after Rapallo.
orders-arms-where-note = Abroad, out of the signatories' sight, each month leaves { $share } of the evidence at home. The choice holds for every cap passed in secret; the chance of discovery and the control commission stay the same.
orders-arms-where-note-blind = Abroad, out of the signatories' sight, each month leaves { $share } of the evidence at home, and the control commission does not see it. The choice holds for every cap passed in secret.

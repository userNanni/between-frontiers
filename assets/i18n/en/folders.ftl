# The government's folders: who decides each lever (switch folder_delegation)

folder-money = Money folder
folder-all-delegated = The folder decides every lever the government has on this tab.
folder-all-yours = Every lever the government has on this tab is yours.
folder-yours-count = { $n ->
    [1] 1 of { $total } levers is yours
   *[other] { $n } of { $total } levers are yours
}; the folder decides the others.
folder-directive = Directive: stay the course. A lever you take starts from today's value, and the folder goes on with the rest.
folder-directive-all-yours = The folder decides none of these levers until you hand one back.
folder-count-bank = The policy rate is not in the count: the central bank is autonomous and decides it.
folder-take-all = Take the folder
folder-give-back-all = Hand the folder back
folder-take = Take over
folder-give-back = Hand back
folder-seal-yours = Yours
folder-seal-bank = Central bank

folder-bank = Central bank
folder-bank-tip = Whoever commands the central bank decides the rate and whether it buys the treasury's new bonds.
folder-bank-why-subordinate = The bank answers to the treasury until 1990, or until a stabilization plan after a year of inflation above 200%.
folder-bank-why-since = The bank has been autonomous since { $year }.
folder-bank-why-autonomous = The bank is autonomous: it decides the rate and buys no new treasury bonds.
folder-bank-means-subordinate = The government may decide the rate, and the bank buys the bonds nobody else does. Printing money to pay the treasury's bills turns into inflation.
folder-bank-means-autonomous = The bank sets the rate to bring inflation to its target and buys no new treasury bonds. The government loses the rate until the bank answers to the treasury again.

folder-rate-why = Inflation is { $inflation } and the target is { $target }: the folder raises the rate when inflation passes the target and when plants work above their usual pace.
folder-rate-why-bank = The central bank is autonomous and decides the rate. For the government to decide, the bank must answer to the treasury.
folder-rate-why-gold = Defending gold adds { $points }.
folder-rate-kept = Your rate of { $rate } is kept and holds again if that happens.
folder-rate-means = A rate below what inflation asks for creates money and pushes prices up; above it, prices and jobs are held back.
folder-rate-set = The government's rate
folder-rate-step = Half a point per click.

folder-issue-order = At home first
folder-issue-home = { $share } at home
folder-issue-tip = The market where the treasury sells its new bonds.
folder-issue-why = The treasury turns first to savings at home, then to the central bank, if it answers to the treasury, and last to lenders abroad. Foreign lenders set the share in dollars. Once you take it over, the split starts from the one the debt has today.

folder-posture-leave = Leave gold
folder-posture-tip = What the country does when the reserves' cover spends weeks below the floor. Once taken over, the government starts by defending the parity.

folder-controls-why = The folder closes the border to capital only when it holds the parity behind exchange control.
folder-controls-means = The government decides when capital may come and go.

gold-by-folder = changed in the Agendas
gold-below-floor-folder = Below the floor for { $weeks } { $weeks ->
    [one] week
   *[other] weeks
}: the folder takes the country off gold in { $left } { $left ->
    [one] week
   *[other] weeks
}.
gold-choice-folder-title = Hand the exchange back to the money folder
gold-choice-folder-means = The folder decides again: it leaves gold below the floor and returns with low inflation and enough cover.
gold-choice-folder-confirm = Handing the exchange back to the money folder takes effect next week. A restore point is saved first.

folder-trade = Trade folder
folder-goods = Tariff by good
folder-goods-tip = The tariff each imported good pays. The points by partner add to it, and the agreements in force cap the result.
folder-goods-why = The folder charges every good the same tariff, the one of the trade law in force.
folder-goods-means = The goods the government has not fixed keep the tariff of the trade law.
folder-goods-rule = The folder's
folder-goods-basis = Each good pays the tariff of the trade law in force, which the folder follows, or the rate the government fixed. A partner's points add to every good's tariff, and the agreements in force hold the result.
folder-partners = Points by partner
folder-partners-count = { $n ->
    [0] no country
    [1] 1 country
   *[other] { $n } countries
}
folder-partners-why = Each quarter the folder raises by one step the tariff on a hostile country the economy depends little on, and lowers it when the hostility falls. Changing a country's points takes the lever.
folder-partners-still = The folder leaves the points as they are. Changing a country's points takes the lever.
folder-partners-means = The folder no longer changes these points. Handed back, it starts from today's points, one step a quarter.
folder-moves = What the folder changed
folder-move-points = { $when }, { $country }: from { $from } to { $to }. { $why }

folder-motive-hostility = Hostility with { ART($country) } reached { $value } out of 1,000.
folder-motive-calmer = Hostility with { ART($country) } fell to { $value } out of 1,000.
folder-motive-dependence = { ART($country, caps: 1) } { V($country, "sells", "sell") } { $value } of what the country imports: pressing it would cost too much.
folder-motive-no-substitute = { ART($country, caps: 1) } { V($country, "is", "are") } the only large seller of a kind of good the country buys.
folder-motive-war = The country is at war with { ART($country) }.
folder-motive-crisis = A crisis is open with { ART($country) }.
folder-motive-peace = There is no longer a war or a crisis with { ART($country) }.
folder-motive-cover = Reserves have been below the legal cover for { $weeks } { $weeks ->
    [one] week
   *[other] weeks
}, and unemployment rose { $points } in a year.

folder-offers = Proposals from the folders
folder-offers-hint = Rare acts a government folder carries out only with your signature.
folder-offer-embargo = Embargo on { ART($country) }
folder-offer-lift = Lift the embargo on { ART($country) }
folder-offer-devalue = Devalue and stay on gold
folder-offer-devalue-means = The parity goes from { $from } to { $to } (1925 = 100), { $share } at once, next week: the reserves cover more of the money and exports get cheaper abroad. The country stays on the gold standard.
folder-offer-by = Proposed by the { $folder }, since { $when }.
folder-offer-why = Why
folder-offer-changes = What changes
folder-offer-refuse-means = If refused, the folder asks again only after the reason has passed and come back.
folder-offer-sign = Sign
folder-offer-refuse = Refuse
outliner-folder-offer = A government folder asks for your signature. Click to see.

# The government's folders: who decides each lever (switch folder_delegation)

folder-money = Money folder
folder-all-delegated = The folder decides every lever it has.
folder-all-yours = Every lever of the folder is yours.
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

folder-defence = Defence folder
folder-military-tip = How much of the state's goods budget buys military goods. The rest buys civilian goods. The military ceiling pays for the forces' upkeep, the orders and the depot.
folder-military-room = Military ceiling this week: { $room }.
folder-military-why = Each quarter the folder takes a step towards what the threat of hostile countries asks for. At war it takes a step a month, by the support for the war.
folder-military-still = The folder follows the weight of military goods in the state's basket of purchases.
folder-military-means = The folder no longer changes this share. Handed back, it starts from today's value, one step at a time.
folder-military-means-basket = The folder no longer changes this share. Handed back, it returns to the weight of military goods in the state's basket of purchases.
folder-military-elsewhere = Military share of purchases: { $share }, in the Defence folder
folder-military-open = Open Forces
folder-orders = Orders of January
folder-orders-tip = Ships and aircraft ordered at the start of each year with part of what is left of the military budget. The orders you place by hand join the same queue.
folder-orders-january = the folder's
folder-orders-yours = only yours
folder-orders-why = In January the folder orders ships and aircraft with part of what is left of the year's military budget, unless the country is mobilized.
folder-orders-means = The folder orders nothing in January any more. What is already in the queue goes on.
folder-move-military = { $when }, military share of purchases: from { $from } to { $to }. { $why }
folder-move-orders = { $when }, { $unit }: { $amount }. { $why }

folder-motive-threat = The hostile powers that reach the country add up to { $value } of its strength.
folder-motive-support = The country is at war, and the support for it is { $value }.
folder-motive-no-forces = The country has no forces and no orders.
folder-motive-spare = The order uses { $value } of what is left of the year's military budget.
folder-motive-rival-bomb = A hostile country tested a nuclear weapon.
folder-motive-powers-war = The country is at war with another great power.
folder-motive-drive = The country's military effort is at { $value } of the most a time of peace allows.
folder-motive-war-time = The country is at war.
folder-motive-service-law = Service goes to the length set by the conscription law in force.

folder-offer-programme = Start a nuclear programme
folder-offer-programme-means = The programme starts at { $share } of GDP a year, outside the military ceiling. On the Forces tab you change that share or end the programme.

folder-service = Months of service
folder-service-tip = How long a conscript serves. A longer service makes the army in peace larger and keeps more men out of work.
folder-service-why = In January the folder fits the length to the country's military effort, a few months a year. With no threat it goes back to the law's.
folder-service-means = The folder no longer changes the length. You change it in the Agendas, under "Armed forces in peace".
folder-move-service = { $when }, months of service: from { $from } to { $to }. { $why }

folder-offer-law = Change the conscription law: { $law }
folder-offer-law-means = { $what } The law changes the next day. The Laws tab shows the groups for and against it.

folder-research = Research folder
folder-works = Works folder
folder-motive-nothing-in-time = No open military technology is in its time yet.

folder-order = Order of the works
folder-order-tip = Which works get construction points first when materials or money run short.
folder-order-rule = order of arrival
folder-order-yours = yours
folder-order-why = The folder follows the order of arrival. Moving a work up or down takes the order.
folder-order-means = The folder no longer changes the order. Handed back, the queue returns to the order of arrival.
folder-weights = Weights of new works
folder-weights-tip = How the money for new works is split among the kinds of public works.
folder-weights-rule = the folder's
folder-weights-yours = yours
folder-weights-why = The folder splits the money by the same weights as other countries. Changing one weight takes them all.
folder-weights-means = The folder follows your weights when it proposes new works. Handed back, they return to the folder's.

folder-focus = Research focus
folder-focus-why = Each January the folder picks a military technology if the country's military effort calls for it. Otherwise research goes to the cheapest science.
folder-focus-still = Without a focus, research goes to the cheapest science. Choosing a technology takes the focus.
folder-focus-moved = The folder changed the focus in { $when }. { $why }
folder-focus-means = The folder no longer changes the focus.
folder-focus-done = Focus completed: until January, research goes to the cheapest science.
folder-focus-done-yours = Focus completed: research goes to the cheapest science. Choose another technology or hand the focus back to the folder.

folder-overview = Government folders
folder-overview-here = On this tab
folder-overview-delegated = the folder decides everything
folder-overview-yours = all yours
folder-overview-some = { $n } of { $total } levers are yours
folder-overview-open = Open

folder-treasury = Treasury folder
folder-treasury-tax = Income tax is not in the count: without rates of yours, it still follows the calendar.
folder-treasury-war-economy = The war economy is not in the count either.
folder-treasury-basis = A decree holds from the next month and the effect moves at the real pace: hiring and firing take months.

folder-payroll-tip = Servants and clergy paid by the treasury, per thousand people.
folder-payroll-why = Servants: { $servants }. Clergy: { $clergy }. Each month the folder hires a tenth of what is missing, and it never fires.
folder-pay-tip = The servants' pay against the private wage of the same profession.
folder-pay-why = The folder follows the custom of the time: each profession gets this share of the private wage.
folder-reserve-tip = Weeks of revenue the treasury keeps in cash before starting works.
folder-reserve-value = { $weeks } { $weeks ->
    [one] week
   *[other] weeks
}
folder-reserve-why = Above twice this reserve, the folder spends a tenth of the excess each week, and repays debt when it is above 60% of GDP.

folder-cap-tip = The largest deficit the state's purchases may open in a year, as a share of GDP. Debt and interest still hold it back.
folder-cap-why = In peace, { $rule } of GDP a year. Any war, even a colonial revolt, opens the cap to { $war }, and the excess becomes debt. The new money also pays for civilian purchases.
folder-cap-why-levels = In peace, { $rule } of GDP a year. A war opens the cap to { $war } only from level 1 of mobilization; at level 0 it stays the one of peace. The excess becomes debt. The new money also pays for civilian purchases.
folder-cap-still = The folder keeps this target in peace and at war. Debt and interest still hold it back.
folder-cap-means = The folder no longer changes this cap, not even at war. Handed back, it returns to { $rule } of GDP a year.

folder-purchases-tip = The goods and services the state buys, against the budget that revenue and the deficit cap allow.
folder-purchases-why = The folder spends the whole budget: { $budget } a week. At war it goes over it when the largest military share is not enough.
folder-purchases-still = The folder spends the whole budget: { $budget } a week.

folder-propaganda-tip = What the government pays for propaganda, as a share of GDP a year, beyond the media the state already has.
folder-propaganda-why = The folder pays for no propaganda: it counts only on the state media the laws give.

folder-move-cap-up = { $when }, deficit cap: from { $from } to { $to } of GDP a year, paid with debt. { $why }
folder-move-cap-down = { $when }, deficit cap: from { $from } to { $to } of GDP a year. { $why }
folder-move-purchases = { $when }, state purchases: from { $from } to { $to } of the budget. { $why }
folder-motive-war-over = The country is no longer at war.

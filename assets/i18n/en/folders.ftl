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
folder-seal-money = Money folder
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

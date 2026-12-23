# Scorched earth (Agendas and war window)
points-reason-scorch = Before ordering scorched earth
scorch-open = Scorched earth against { ART($country) }…
scorch-open-ordered = Scorched earth against { ART($country) } (ordered)…
scorch-title = Scorched earth against { ART($country) }
scorch-basis = With the order given, a region that passes to this enemy's side loses part of its buildings the week it falls, industry, mines and power first: { $first } in the first week of fighting, up to { $cap } after { N($weeks, "week", "weeks") }. It holds against the enemy's whole side and for the land the country occupies. What burned comes back through the works queue.
scorch-status-ordered = The order is given.
scorch-status-none = No order given.
scorch-order = Scorched earth
scorch-order-given = ordered
scorch-regions = Regions fought over against this enemy
scorch-regions-none = No region of the country is fought over against this enemy this week.
scorch-alike = { $weeks ->
    [0] In all of them the fighting began this week; { $burn } of the levels would burn if they fell now.
    [1] In all of them, 1 week of fighting; { $burn } of the levels would burn if they fell now.
   *[other] In all of them, { $weeks } weeks of fighting; { $burn } of the levels would burn if they fell now.
}
scorch-col-state = Region
scorch-col-levels = Building levels
scorch-col-output = Of the country's output
scorch-col-weeks = Weeks of fighting
scorch-col-burn = Would burn if it fell now
scorch-burn-note = The share of the levels destroyed if the region fell this week. It rises with each week of fighting.
scorch-burned = What has burned
scorch-burned-line = { $state }, falling to { $to } on { $date }: { N($levels, "level", "levels") } destroyed ({ $share }).
scorch-give = Give the order…
scorch-give-confirm = Confirm scorched earth
scorch-give-explain = The order holds until withdrawn. A restore point is written first.
scorch-withdraw = Withdraw the order…
scorch-withdraw-confirm = Confirm the withdrawal
scorch-withdraw-explain = Without the order, a region that falls passes whole to the enemy.

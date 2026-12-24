# Resettlement of the population in a colonial war (GC7, Agendas)
points-reason-resettle = Before resettling the people of a state
resettle-open = Resettle the population: war with { ART($country) }…
resettle-open-ordered = Resettle the population: war with { ART($country) } ({ $count ->
    [one] { $n } order given
   *[other] { $n } orders given
})…
resettle-title = Resettlement of the population: war with { ART($country) }
resettle-basis = The metropole moves the rural people of a state it holds into guarded villages, as the Briggs plan did in Malaya and the regroupement in Algeria. The price is deaths from hunger and disease in the camps, money from the treasury and a higher mobilization of the movement in the rest of the unit.
resettle-rule = Moves { $share } of the peasants and farm labourers in { N($weeks, "week", "weeks") } · Recruits among the people moved: -{ $cut } · Deaths among the people moved: { $deaths } a year
resettle-moved-now = Moved today
resettle-moved-now-value = { $share } of the unit's people ({ $people } people)
resettle-candidates = States that may be resettled
resettle-candidates-none = No state of the unit under our control is left to resettle.
resettle-candidates-note = The numbers are this week's. Deaths a year: once all are moved. Cost: the whole move, paid from the treasury over the weeks.
resettle-col-state = State
resettle-col-people = People to move
resettle-col-deaths = Deaths a year
resettle-col-cost = Treasury cost
resettle-col-rise = Mobilization rise
resettle-col-order = Order
resettle-rise = +{ $value } pp
resettle-order = Resettle…
resettle-confirm-explain = Resettle { $state }: { $people } people moved in { N($weeks, "week", "weeks") }; { $deaths } of them die each year in the camps; { $cost } from the treasury; the movement's mobilization rises { $rise } pp in the rest of the unit. The order cannot be undone.
resettle-confirm = Confirm the resettlement
resettle-orders = Orders under way
resettle-col-target = Target
resettle-col-moved = Moved
resettle-col-dead = Dead
resettle-col-spent = Spent
resettle-col-status = Status
resettle-status-waiting = Starts at the week's step
resettle-status-done = Done
resettle-status-weeks = { $weeks ->
    [one] { $weeks } week left
   *[other] { $weeks } weeks left
}
resettle-orders-note = The target is fixed at the first weekly step. The deaths go on counting while the war lasts.

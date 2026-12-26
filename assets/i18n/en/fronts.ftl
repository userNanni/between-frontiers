# The war window's "Frentes" tab and the map's "Frentes" lens (switch fronts).
war-tab-war = War
war-tab-fronts = Fronts
fronts-basis = Each front is a stretch of the line you draw on the map, with the divisions you send to it. The line no front covers stands empty, and the enemy walks in if it attacks. Every change holds at once; the map's "Fronts" lens shows the line.
fronts-strip = { $fronts ->
    [one] 1 front
   *[other] { $fronts } fronts
} · in reserve: { $reserve ->
    [one] 1 division
   *[other] { $reserve } divisions
} ({ $reserve_men } men) · on the way: { $moving } · sent nowhere: { $idle }
fronts-uncovered = Line without a front: { $km } km uncovered ({ $states }). The enemy walks in where it attacks.
fronts-reinforced = Last week the reserve reinforced { $front }.
fronts-heading = Fronts
fronts-none = No front: the whole line is uncovered.
fronts-front-name = Front against { ART($enemy) }
fronts-front-figures = { $states ->
    [one] 1 state
   *[other] { $states } states
} · { $km } km · { $density } men per km · { $divisions ->
    [one] 1 division
   *[other] { $divisions } divisions
}
fronts-front-incoming = { $n } on the way, the last arriving in { $weeks ->
    [one] 1 week
   *[other] { $weeks } weeks
}
fronts-orders = Posture against each enemy
fronts-orders-note = Holds on every front against the enemy, those still to open included, until you treat one of them differently with its own buttons, below.
fronts-orders-waiting = No front open: the order holds when one opens.
fronts-orders-apart-attack = General order: attack. { $n } of { $m } { $count ->
    [one] front
   *[other] fronts
} attacking.
fronts-orders-apart-hold = General order: hold. { $n } of { $m } { $count ->
    [one] front
   *[other] fronts
} attacking.
fronts-exception = exception
fronts-objective = Objective: { $state }
fronts-objective-none = none
fronts-objective-other = { $state } ({ $country })
fronts-objective-chosen = Objective chosen on the map: { $state }
fronts-objective-set = Set the objective
fronts-draw-map = Draw on the map
fronts-draw-list = Edit the states
fronts-select-front = Select its divisions
fronts-more = More about the front
fronts-delete = Delete the front…
fronts-new = New front against { ART($enemy) }
fronts-drawing = Drawing the front against { ART($enemy) }
fronts-drawing-help = Click the line's states on the map to put them in or take them out. { $states ->
    [one] 1 state
   *[other] { $states } states
}, { $km } km of line. Enter ends the choice, Escape cancels.
fronts-draw-save = Save the front
fronts-draw-cancel = Cancel
fronts-line-state = { $state } · { $km } km · against { ART($enemies) }
fronts-confirm-draw = The states that leave this front stand without a front: { $km } km of line uncovered, where the enemy walks in. Save it so?
fronts-confirm-delete = Deleting the front leaves { $km } km of line uncovered, and its divisions are sent nowhere (they neither fight nor reinforce). Delete?
fronts-confirm-send = Sending these divisions away leaves fronts with no division: { $km } km of line uncovered. Send them so?
fronts-confirm-yes = Confirm
fronts-confirm-no = Keep as it is
fronts-divisions = Divisions
fronts-show-all = All
fronts-show-moving = On the way
fronts-place-reserve = Reserve
fronts-place-idle = Sent nowhere
fronts-place-gone = Deleted front
fronts-select-kind = Select by kind:
fronts-kind = { $unit }, generation { $generation }
fronts-select-clear = Clear the selection
fronts-selected = { $n ->
    [one] 1 division selected
   *[other] { $n } divisions selected
} · { $men } men. Click a line to put it in or take it out; Shift and click, or a drag over the lines, takes the range.
fronts-send = Send to:
fronts-send-to = { $place } (up to { $weeks ->
    [one] 1 week
   *[other] { $weeks } weeks
} by rail)
fronts-divisions-none = No division here.
fronts-division = No. { $id } · { $unit }, generation { $generation }
fronts-men = { $men } men
fronts-arrives = { $place }, arriving in { $weeks ->
    [one] 1 week
   *[other] { $weeks } weeks
}
lens-ties-fronts = Fronts: yours, and the line uncovered
legend-fronts-none = No fronts drawn: the rule is off or the country is not at war.
legend-fronts-front = Front against { ART($enemy) }
legend-fronts-objective = The front's objective (hatched)
legend-fronts-open = Line without a front: { $km } km
tip-fronts-front = Front against { ART($enemy) } · { $density } men per km · { $divisions ->
    [one] 1 division
   *[other] { $divisions } divisions
}
tip-fronts-open = No front: { $km } km uncovered
tip-fronts-objective = Objective of the front against { ART($enemy) }
points-reason-front = Before leaving line without a front
fronts-see = See the front on the map

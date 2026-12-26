# Reserve by class and length of service (Forces tab and Agendas)
reserve-title = Reserve
reserve-trained = Trained reserve at home
reserve-service = Service of { N($months, "month", "months") }; a class stays { N($years, "year", "years") } in the reserve.
reserve-service-moving = Service of { N($law, "month", "months") } by law, { $now } in effect now (rising 12 a year); a class stays { N($years, "year", "years") } in the reserve.
reserve-no-conscription = No conscription: the army in peace is of volunteers and the reserve takes no classes.
reserve-mobilizable = Can be mobilized on land, in the metropole
reserve-in-service = In service
reserve-total = Total
reserve-mobilizable-note = The navy, the air force, the colonial troops and those raised by order are left out of the sum.
reserve-col-year = Left in
reserve-col-men = Men
reserve-col-training = Training
reserve-youngest-first = Mobilization calls the youngest classes first; each class loses training every year out of service.
reserve-service-shortening = Service of { N($law, "month", "months") } by law, { $now } in effect until January; a class stays { N($years, "year", "years") } in the reserve.
points-reason-service = Before changing the length of service
service-title = Length of military service
service-now = Service is { N($months, "month", "months") } today.
service-ask = Change the length of service…
service-today = Today: { N($months, "month", "months") }
service-months = { N($months, "month", "months") }
service-bounds = Between { $min } and { $max } months, in steps of 6.
service-effect-longer = The army in peace grows by about { $men } men, over { $years } { $years ->
    [one] year
   *[other] years
} from January (the class stays longer), and costs { $cost } more a year.
service-effect-shorter = The army in peace shrinks by about { $men } men the next January and spends { $cost } less a year.
service-effect-class-longer = The target of the land army in peace rises by { $men } men, who cost { $cost } more a year.
service-effect-class-shorter = The target of the land army in peace falls by { $men } men, who cost { $cost } a year.
service-effect-class-strength = Its strength goes from { $here } today to about { $later } in { $januaries } Januaries.
service-effect-class-held = Today's budget pays for only { $paid } men. Without that ceiling, the army would go from { $here } today to about { $later } in { $januaries } Januaries.
service-effect-same = Nothing changes: it is today's length.
service-effect-none = Without conscription in effect, the army in peace does not grow with the months of service.
service-explain = With a longer service the reserve takes fewer men a year; the extra men leave work. A restore point is written first.
service-confirm = Confirm the new length

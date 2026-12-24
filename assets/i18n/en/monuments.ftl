# Monuments by decision (screens/monuments.rs; docs/monuments.pt-BR.md).

monuments-open = Monuments ({ $n } available)
monuments-title = Monuments
monuments-basis = A rare decision: each monument is raised only once, where history put it, by whoever governs the state. The treasury pays for the works week by week.
monuments-none = No monument of the list stands in a state of the country.
monuments-line = { $state } · { $standing }
monuments-available = may begin
monuments-needs = a condition is missing
monuments-occupied = state held by the enemy
monuments-busy = another monument in works in the state
monuments-in-works = in works, { $share } done
monuments-done = finished on { $date }
monuments-cost = Costs about { $cost } and takes at least { $time }.
monuments-need-law = Law in force: { $name }
monuments-need-not-law = Without the law: { $name }
monuments-need-technology = Technology mastered: { $name }
monuments-need-year = From { $year } on
monuments-need-great-war = After a great war the country lived through, now over
monuments-need-civil-war = After a civil war, now over
monuments-build = Build…
monuments-authorise = Authorise…
monuments-build-yes = Build
monuments-authorise-yes = Authorise
monuments-on-map = See on the map
monuments-explain = { $name }: the work joins the end of the public works queue, at about { $cost } at today's price, and takes no less than { $time }. Cancelling loses what was paid.
monuments-explain-private = It is a private work the state authorises; for now the treasury pays for it too.
monuments-effect = Once finished it adds { $gain } point of legitimacy, which fades little by little over { $years } years. The country's monuments together never add more than { $most } points.
monuments-restore-point = A restore point is written first.
monuments-sent = Order sent: { $name } joins the works queue tomorrow.
monuments-months = { $n ->
        [one] { $count } month
       *[other] { $count } months
    }
monuments-years = { $n ->
        [one] { $count } year
       *[other] { $count } years
    }
monuments-years-and-months = { $years } and { $months }

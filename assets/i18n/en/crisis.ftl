# Crisis and declaration (phase 5, slice B), in the Agendas.

crisis-section = Crises and calls
crisis-list = { ART($by, caps: 1) } demands of { ART($target) } · { $stage }
crisis-title = { ART($by, caps: 1) } demands of { ART($target) }
crisis-stage-answer = ours to answer
crisis-stage-waiting = waiting for the answer
crisis-stage-decide = refused: ours to declare or back down
crisis-stage-refused = we refused: the other side decides
crisis-stage-accepted = accepted: becomes a treaty next week
crisis-deadline = { $count ->
    [one] { $left } week left; no answer counts as a refusal
   *[other] { $left } weeks left; no answer counts as a refusal
}
crisis-takes-union = The whole country: { ART($country) } ceases to exist
crisis-takes-states = States: { $list }
crisis-takes-money = Money: { $money }
crisis-takes-nothing = No clause yet
crisis-no-cause = No recognised cause: the demand is recorded as made without a casus belli.
crisis-cause-breach = Casus belli: the target broke an agreement with you.
crisis-cause-claim = Casus belli: you claim territory the target holds.
crisis-cause-entry = Casus belli: a war milestone of your country's historical entry, not reached yet.
cause-breach = Broke an agreement with you
cause-claim = Territorial claim
cause-claim-states = Claim: { $states }
cause-milestone = War milestone: { $milestone } ({ $entry })
cause-until-year = to the end of { $year }
cause-until-month = to { $month }, if nothing changes
crisis-no-cause-cost = Without a casus belli, the demand costs general reputation of { $reputation } of your GDP, as a breach would, and adds { $grudge } to the others' grudge against you.
crisis-grudge-now = The other countries' grudge against you now: { $grudge }. It enters the relations and falls a little every month.
crisis-weighing = How the target weighs it
crisis-force = Land force of the side that demands over the target's
crisis-force-value = { $ratio } ({ $by } against { $target } men)
crisis-share = Share of the country asked
crisis-needed = Force that would make it yield
crisis-needed-never = never: it is existential
crisis-yields = Expected answer: yields
crisis-refuses = Expected answer: refuses
crisis-third-parties = Who would join, and by which clause
crisis-accept = Accept…
crisis-refuse = Refuse…
crisis-accept-confirm = Accepting carries the clauses out as a treaty next week. A restore point is saved first.
crisis-refuse-confirm = Refusing hands the decision back to the side that demanded: declare war or back down. A restore point is saved first.
crisis-declare = Declare war…
crisis-back-down = Back down…
crisis-declare-confirm = The war cannot be undone. A restore point is saved first.
crisis-back-down-confirm = Backing down closes the crisis with nothing. A restore point is saved first.
crisis-confirm = Confirm
crisis-cancel = Back
crisis-war-line = At war: { ART($a) } against { ART($b) }, since { $year }
crisis-war-side-a = { $more ->
    [0] { $country }
   *[other] { $country } and { $more } more
}
crisis-war-side-b = { $more ->
    [0] { $country }
   *[other] { $country } and { $more } more
}
crisis-war-against = against
crisis-blocked-war = We are already at war with this country.
crisis-blocked-open = A crisis with this country is already open.
crisis-demand-title = Demand of another country
crisis-demand-from = Demand of { ART($country) }…
crisis-demand-pick-target = Select on the map the country to demand of, or choose it by name.
crisis-demand-of = Of { ART($country) }
crisis-demand-clauses = What to demand
crisis-demand-union = The whole country (annexation)
crisis-demand-states = States to cede
crisis-demand-payment = One payment, % of the target's GDP
crisis-demand-tribute = Tribute a year, % of the target's GDP
crisis-demand-of-gdp = As a percentage of last year's GDP of the country the demand is made of
crisis-demand-deadline = Time to answer: { N($weeks, "week", "weeks") }
crisis-demand-review = Review the demand
crisis-demand-confirm = Send the demand to { ART($country) }?
crisis-demand-send = Send the demand
crisis-demand-final = Refused, it is ours to declare war or back down. A restore point is saved before sending.
crisis-share-all = the whole country
crisis-third-parties-off = No agreement in force in this campaign: nobody is called (the agreements are switched off in the rules).
crisis-third-parties-none = No agreement in force calls a third party in this crisis.
crisis-agreement = { $name }, { $year }
crisis-duty-defend = { $party } — defence ({ $agreement }) — with { $partner }
crisis-duty-attack = { $party } — offence ({ $agreement }) — with { $partner }
crisis-duty-neutral = { $party } — neutrality ({ $agreement }): does not join against { $partner }
crisis-duty-not-attack = Declaring breaks the non-aggression with { $partner } ({ $agreement })
crisis-duty-suspended = suspended: the partner broke the agreement first
crisis-duty-barred = barred: a neutrality forbids it
call-title = { ART($ally, caps: 1) } calls: { ART($enemy) } attacked it
call-by = By the agreement: { $agreement }
call-deadline = { $count ->
    [one] { $left } week left; no answer counts as honouring
   *[other] { $left } weeks left; no answer counts as honouring
}
call-honour-means = Honour
call-honour-what = enter the war: reserve called up and a weekly cost
call-refuse-means = Do not honour
call-refuse-what = the breach goes on the record, and costs { $price } (a year of the forces)
call-honour = Join the war for the ally…
call-refuse = Do not honour…
call-honour-confirm = Honouring enters the war and cannot be undone. A restore point is saved first.
call-refuse-confirm = Not honouring records the breach of the agreement. A restore point is saved first.

crisis-coerced = The demander can coerce: it holds a secure second strike and the target does not. On the periphery its nuclear advantage adds to the force; the existential the target never yields.
crisis-nuclear-term = Nuclear advantage added to the force
crisis-deterred = The target holds a secure second strike and the demander does not: the target's nuclear advantage is taken from the demander's force.
crisis-declare-blocked = The declaration is blocked: the target (or who protects it by a defence clause) holds a secure second strike, and you do not. Against it the ceiling is the crisis; only backing down is left.
## IA13 and FN12: how the AI reads the crisis
crisis-ai = How the AI reads the crisis
crisis-ai-reach = Reachable force of { ART($by) } over { ART($target) }
crisis-ai-marks = The AI declares after a refusal from { $war }; below it, it backs down.
crisis-ai-marks-mobilise = The AI declares after a refusal from { $war }, and the parties it plays mobilize while the crisis waits from { $mobilise }.
crisis-ai-tip = The combat power of the side that demands, with those who would join it, over the target's with those who would join the target. The demander's counts whole against a neighbour or between two powers, and only in part against a distant country. The AI checks the crisis on the 1st of each month.
crisis-ai-mobilized = The forces of { ART($country) } are mobilized: the force is past { $mobilise }.
crisis-ai-mobilized-stands-down = The forces of { ART($country) } are mobilized, but the force fell below { $mobilise }: they stand down next month, out of war.
crisis-ai-will-mobilise = The forces of { ART($country) } mobilize next month: the force is past { $mobilise }.
crisis-ai-not-mobilized = The forces of { ART($country) } do not mobilize: the force stays below { $mobilise }.
crisis-ai-overwhelming = more than { $x }
crisis-no-troops = the target has no troops

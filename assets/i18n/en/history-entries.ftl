# The country's historical entries (H2, rule history_entries), in the Agendas.

journal-history = Historical track
journal-history-now = Historical track now open
journal-history-hint = The entries say what history did in this country, and when. The game only measures: nothing here pushes the country.
journal-history-pressure-hint = An open entry strengthens the movements that ask for the laws still to come. Their force grows in proportion to the margin they already have.
history-rule-on = Starting rule: historical pressure. The entries, the pressure of history, the casus belli, the popular pressure for war, the agendas and the characters are on together. Only then does the century tend to follow history, and even so it deviates with what changes in the run.
history-rule-off = Without the starting rule historical pressure; only these are on: { $parts }. History follows the simulated causes, with no promise of a historical result.
history-rule-part-casus_belli = casus belli
history-rule-part-characters = characters
history-rule-part-history_agendas = agendas
history-rule-part-history_entries = entries
history-rule-part-history_pressure = pressure of history
history-rule-part-history_war_push = popular pressure for war
history-pressure = Pressure of history
history-war-push = Popular pressure for war
history-war-push-hint = While an open entry has a war milestone that has not come yet, the country's people demand that war: the AI adds the pressure to the value of a demand on the target and to the gain of entering a war against it. It grows near the milestone's window and goes away when the milestone comes or the entry closes.
history-war-push-line = { ART($by, caps: 1) } against { ART($against) }
history-war-push-against-you = { ART($by, caps: 1) } against you
history-war-push-own = Your people demand war against { ART($against) }; the decision is yours
history-agendas = The powers' agendas
history-agendas-hint = While an agenda's condition holds, the country's AI adds its weight, by name, to the value of a demand on its targets, to the gain of entering a war against them and to the hostility by which it chooses its main enemy. An agenda never picks the action: without a motive there is no demand. When the condition stops holding, the agenda goes.
history-agenda-title = { $country }: { $name }
history-agenda-on = holds now
history-agenda-off = does not hold now
history-agenda-rearm = Also adds to the drive to rearm.
history-agenda-own = Your country's agenda: it weighs only on the AI; the decision is yours.
history-characters = Characters
history-characters-hint = Historical characters who move an entry. Alive and in place, each changes what its "Effect" line says. Those who governed before 1925 start in office. The others appear by a draw, inside their window and with their condition met.
history-characters-death = All die by their country's mortality at their age, not on the historical date.
history-characters-death-historical = None dies before the date of their death in history. After it, each may die in any month, by their country's mortality at their age.
history-character-title = { $name } ({ $country })
history-character-agitator = Agitator of the { $movement } movement
history-character-head = Head of government
history-character-group-leader = Leader of the { $group } group
history-character-in-office = In office since { $date }.
history-character-appeared = Appeared on { $date }.
history-character-waiting = Window from { $from } to { $to }; not appeared yet.
history-character-missed = Did not appear in the window from { $from } to { $to }.
history-character-died = Died on { $date }, aged { $age } (in history, { $reference }).
history-character-office-ref = In history, in office since { $date }.
history-character-source = Source: Wikidata { $item }
history-character-effect-agitator = leads the { $movement } movement and adds { $share } of the margin of a cause that holds (never creates the cause); a law the movement wins is enacted as led by them
history-character-effect-group = moves the { $group } group's backing of { $laws } by { $share } of a stance unit
history-character-effect-head = adds { $share } to the legitimacy while in office
history-character-effect-on = Effect now: { $effect }.
history-character-effect-off = Effect once in place: { $effect }.
history-character-effect-dead = No effect: dead. Alive, { $effect }.
history-character-push = Today the movement's pressure is { $pressure }; without the leader it would be { $without }.
history-character-push-none = Today the movement's cause does not hold, so the leader adds nothing.
history-character-push-next = Appeared this month: starts adding on the 1st of next month.

# The track in rows: state, timeline, conditions and where the pushes come from.
history-month = { $month } { $year }
history-how = How it works
history-rule = Starting rule
history-rule-value-on = historical pressure
history-rule-value-off = no historical pressure
history-state = State
history-state-open = open
history-state-waiting = not open yet
history-state-missed = did not open
history-state-done = finished
history-state-failed = closed unfinished
history-opened = Opened on
history-closed = Closed on
history-window = Window
history-window-value = { $from } to { $to }
history-milestones = Milestones
history-count = { $done } of { $total }
history-timeline-tip = Above the line, the milestones in history. Below it, those of the run. The vertical mark is today; the thick part is the entry's window.
history-dates = History: { $reference } · Run: { $date }
history-dates-pending = History: { $reference } · Run: not yet
history-late-same = in the same month
history-late-before = { $months ->
    [one] 1 month earlier
   *[other] { $months } months earlier
}
history-late-after = { $months ->
    [one] 1 month later
   *[other] { $months } months later
}
history-late-overdue = { $months ->
    [one] 1 month overdue
   *[other] { $months } months overdue
}
history-late-came = came
history-late-never = did not come
history-late-pending = not yet
history-conditions = Conditions
history-enter = To open
history-enter-none = None: it opens with the window.
history-exit = To close unfinished
history-exit-failing = Condition not met for
history-exit-since = Not met since
history-exit-holding = met today
history-exit-closes = If nothing changes, closes in
history-years = { $years ->
    [one] 1 year in a row
   *[other] { $years } years in a row
}
history-condition-law = Law: { $law }
history-condition-not-law = Without the law: { $law }
history-condition-movement = Support: { $movement }
history-condition-unemployment = Unemployment
history-condition-legitimacy = Legitimacy
history-condition-dependence = Imported: { $good }
history-condition-least = { $now } (at least { $at })
history-condition-most = { $now } (at most { $at })
history-condition-met = met
history-condition-unmet = missing
history-plus = + { $share }
history-minus = − { $share }
history-pressure-value = + { $share } of the margin
history-pressure-margin = A movement without a margin gains nothing.
history-from = From: { $entries }
history-source = { $entry }: conditions at { $proximity }, window at { $window }
history-from-milestone = From the entry "{ $entry }", for the milestone "{ $milestone }", still to come.
history-war-push-weight = On the war's value to the AI
history-agenda-weight = Weight on the AI
history-agenda-targets = Targets
history-agendas-others = Other powers ({ $n })
history-characters-others = Of other countries ({ $n })

history-entry-revisionist_rise = Revisionist rise
history-entry-fascist_regime = Fascist regime
history-entry-peace_preservation = Peace Preservation Law
history-entry-national_mobilisation = National mobilisation
history-entry-revolution_from_above = Revolution from above
history-entry-new_deal = New Deal
history-entry-end_of_free_trade = End of free trade
history-entry-rearmament = Rearmament
history-entry-social_insurance = Social insurance
history-entry-nanjing_decade = Nanjing decade

history-milestone-political_police = Political police
history-milestone-state_unions = State unions
history-milestone-single_party = Single party
history-milestone-conscription = Conscription
history-milestone-racial_laws = Racial laws
history-milestone-censorship = Prior censorship
history-milestone-single_list = Single electoral list
history-milestone-labour_requisition = Labour requisition
history-milestone-five_year_plan = Five-year plan
history-milestone-collectivisation = Collectivisation
history-milestone-internal_passports = Internal passports
history-milestone-nkvd = NKVD
history-milestone-tva = Tennessee Valley Authority
history-milestone-wagner_act = Wagner Act
history-milestone-social_security = Social security
history-milestone-fair_labor = Fair Labor Standards Act
history-milestone-import_duties = General import duties
history-milestone-military_training = Compulsory military training
history-milestone-health_insurance = Health insurance
history-milestone-tariff_autonomy = Tariff autonomy
history-milestone-factory_law = Factory law

# The agenda and the popular pressure in the country panel and the draft of a demand. $weight: "+20%".
history-on-title = Historical agenda
history-on-off = Does not hold now.
history-on-you = Against you: { $weight }
history-on-targets = Targets: { $targets } ({ $weight })
history-on-push = The people demand war against { ART($against) }: { $weight }
history-on-push-you = This country's people demand war against you: { $weight }
history-on-against = Against this country
history-on-against-you = What stands against you
history-on-agenda = { $country }, { $name }: { $weight }
history-on-pushed = { $country }, popular pressure for war: { $weight }
history-on-weight = The percentage weighs in the AI's choice to make a demand on the target or enter a war against it.
history-on-open = See in the Agendas

# Grant of the citizen's status to a colonial community (CM3, Agendas)
points-reason-status = Before granting the citizen's status
status-open = Grant the citizen's status… ({ $count ->
    [one] { $n } community
   *[other] { $n } communities
})
status-title = Grant the citizen's status
status-basis = The metropole gives a community of the colony the rights of a citizen, as France gave them to the Jews of Algeria in 1870. The community loses the cause of independence and gains an organization loyal to the metropole. It takes effect on the next January 2nd and cannot be undone.
status-none = None of your colonies has a community without the status.
status-states = States: { $list }
status-support = Support for the movement
status-mobilized = Mobilization
status-mobilized-value = { $value } (demand at { $demand } ‰, revolt at { $revolt } ‰)
status-per-mille = { $value } ‰
status-col-community = Community
status-col-people = People
status-col-support = Support
status-col-organization = Organization
status-col-rival = Loyal
status-col-status = Status
status-citizen = citizen
status-granted = granted
status-granted-note = Granted: takes effect on January 2, { $year }.
status-grant = Grant…
status-confirm-title = Grant the citizen's status to { $community } ({ $unit })?
status-effect-cause = The community becomes citizen and loses its cause: its support for the movement, { $support } today, falls slowly, by half in { $years ->
    [one] { $years } year
   *[other] { $years } years
}.
status-effect-rival = It gains a loyal organization: from { $before } to { $after }. It holds support back and, with the war, gives the metropole local forces.
status-effect-unit = The unit's support is the sum of its communities and changes on January 2, { $year }.
status-effect-final = There is no way back: the status cannot be withdrawn.
status-confirm = Grant the status
status-units = Colonies and support
status-unit-button = { $unit } · { $support }

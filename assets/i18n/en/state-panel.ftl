## State panel: the state clicked on the map, with its country above
state-panel-country = { $country } ›
state-panel-up = Back to the country
state-panel-none = The simulation does not run this state.
state-panel-colony = Colony
state-panel-gdp = GDP (estimated)
state-panel-gdp-note = share of the country's GDP by household income
state-panel-income = Income per head
state-panel-income-own-food = of which { $food } is food they grow for themselves
state-panel-hand-pay = A hand earns { $land } a week on the land and { $town } in the towns. Farms weigh their machines against what the land pays in the whole country, averaged over a year.
state-panel-urban = Urbanization
state-panel-buildings = Buildings: { N($levels, "level", "levels") } ({ $state } state), { $output } of output a year
state-panel-switch-month = This state's buildings review their methods in { $month } (gradual switching).
state-panel-no-buildings = No buildings.
state-panel-plant = { N($levels, "level", "levels") } · { N($workers, "worker", "workers") }
state-panel-more = and { $n } more kinds of building (Economy › Buildings)
state-panel-works = Under construction here: { $public } public, { $private } private
state-panel-deposits = Known deposits
state-panel-no-deposits = No known deposits.
state-panel-deposit = { $resource } { $size }/5
state-panel-employed = At work in plants and for the state
state-panel-employed-share = { $share } of the labour force
state-panel-subsistence = On their own plot
state-panel-subsistence-note = peasants with no job in a plant, living off what they grow
state-panel-unemployment = Unemployment (without peasants)
state-panel-unemployment-note = { $n } without a job, among those who are not peasants
state-panel-search = Search a building in this state
state-panel-search-none = No building by that name here.
state-panel-owned = the state's: { $levels ->
    [one] 1 level
   *[other] { $levels } levels
}; its profit or loss is the treasury's
state-panel-close = Close the state's levels…
state-panel-close-what = Closes the state's { $levels ->
    [one] level
   *[other] { $levels } levels
} of { $building } here: the workers lose their posts and the treasury no longer gets the profit, or covers the loss. It cannot be undone; a restore point is saved first if the Settings ask for it.
state-panel-close-yes = Close the state's levels
state-panel-close-no = Keep
# The resistance in occupied land.
state-panel-resistance = Resistance against { ART($by) }
state-panel-resistance-support = Popular support
state-panel-resistance-armed = Armed fighters
state-panel-resistance-week = Last week, ambushes killed or wounded { $occupier } of the garrison, and the resistance lost { $fighters }.
state-panel-resistance-note = Support follows the people's hostility to the occupier, little by little, and only some of those who back it take up arms. Each fighter calls for more garrison.
# The hands that are short (EW1).
state-panel-uniform = In uniform, by the trade they left
state-panel-uniform-others = Other trades
state-panel-uniform-note = In brackets, the share of each trade of the state that is in uniform.
state-panel-scarcity = Short of hands
state-panel-scarcity-manual = Empty manual jobs
state-panel-scarcity-manual-note = { $empty } of { $places } jobs for farm labourers and labourers
state-panel-scarcity-factor = Wage from the shortage
state-panel-scarcity-wage = Wages' share
state-panel-scarcity-wage-note = How much of the value made goes to wages, from the building that pays least to the one that pays most: without the shortage and with it.
state-panel-scarcity-relative = Wage against the average
state-panel-scarcity-relative-note = × 1 is the country's average, colonies included. This is the wage investors and changes of method weigh here: above the average, a building that employs many people earns less and machines pay off sooner.
state-panel-scarcity-pull = Pull on migrants within the country
state-panel-scarcity-pull-note = Immigration from abroad follows the empty manual jobs of the whole territory, not of this state alone.
state-panel-scarcity-none = No empty job in the buildings here.
state-panel-scarcity-by-prof = Empty jobs by profession
state-panel-scarcity-closed = A new building that asks for a profession with { $limit } or more of its jobs empty cannot hire from the others: it opens only if there are enough idle hands.

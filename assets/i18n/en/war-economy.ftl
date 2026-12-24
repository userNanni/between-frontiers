# War economy (EG1, Budget)
war-economy = War economy
war-economy-rule = At war, when a military good is bought below { $short } of what was asked, the state converts { $pace } a month of the nearby civilian plants, up to { $ceiling } of each. The levels stand idle in conversion for { N($months, "month", "months") }. After { N($calm, "month", "months") } of peace, { $pace } a month go back, idle for the same time.
war-economy-note = The fixed share holds at war or at peace. Above it, the levels go back to the civilian plants. Fixing 0% keeps civilian industry even at war.
war-economy-fixed = Share of the civilian source levels
war-economy-limits = From 0% to 100% of the levels of each civilian source plant. The state's levels do not convert.
war-economy-at-war = The country is at war.
war-economy-at-peace = The country is at peace.
war-economy-calm = At peace: { $n } of { N($of, "month", "months") } of calm before the levels go back.
war-economy-totals = In conversion to military industry: { N($going, "level", "levels") } · going back: { $back } · converted: { $converted }
war-economy-retool = Retooling this week: { $money } in machinery and tools, paid by the treasury.
war-economy-months = { $n ->
    [one] { $n } month left
   *[other] { $n } months left
}
war-economy-months-span = { $lo } to { N($hi, "month", "months") } left
war-economy-levels-left = { $n } ({ $months })
war-economy-pair = { $from } → { $to }
war-economy-pairs-note = Levels in conversion stand idle, and their workers go to the labour market. Converted levels go back to their source plant at peace.
war-economy-pairs = By pair of plants, civilian → military
war-economy-sources = at source { $n }
war-economy-going = in conversion { $levels }
war-economy-back = going back { $levels }
war-economy-converted = converted { $n }, going back at peace

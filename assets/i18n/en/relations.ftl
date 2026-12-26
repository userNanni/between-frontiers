# Relations' measures (country panel)
relations-title = Power and relations
relations-power = Power (CINC)
relations-power-value = { $cinc } of the world · #{ $rank }
relations-role = Role
relations-role-leading = leading power
relations-role-great = great power
relations-role-rising = rising power
relations-role-declining = declining power
relations-role-small = lesser power
relations-trend = Share of world GDP, change over 10 years
relations-trend-short = not yet 10 years of accounts
relations-threat = Threat (of its own power)
relations-lost = Lost territory (of its own people)
relations-share-military_spending = Military spending
relations-share-military_personnel = Military personnel
relations-share-steel = Steel
relations-share-energy = Energy
relations-share-population = Population
relations-share-urban_population = Urban population
relations-pair = { $a }–{ $b } { $hostility }: { $terms }
relations-pair-none = { $a }–{ $b }: no cause of hostility.
relations-term = { $term } { $points }
relations-most-hostile = The most hostile to you
relations-term-territory = territory
relations-term-minority = minority
relations-term-regime = regime
relations-term-causes = causes
relations-term-arms_race = arms race
relations-term-war = war
relations-term-trade = trade
relations-term-agreement = agreement
relations-term-common_enemy = common enemy
relations-term-deterrence = deterrence
relations-term-claim = claim
# The AI's military budget (switch ai_budget)
relations-budget = Military target (the AI's)
relations-budget-player = Military target (if it were the AI's)
relations-budget-value = { $target } of GDP
relations-budget-detail = Military goods over GDP: now { $now }, floor { $floor } (the forces' upkeep).
relations-budget-why-threat = By the threat: the floor is the forces' upkeep, and the threat adds up to { $cap } of GDP.
relations-budget-why-peace-ceiling = At the peace ceiling ({ $cap } above the floor): the threat is past the one that takes it whole.
relations-budget-why-no-forces = Without forces, and none ordered, there is nobody to arm.
relations-budget-why-support = At war, a support of { $support } holds the target below the war ceiling of { $cap }.
relations-budget-why-war-ceiling = At war, at the war ceiling of { $cap } of GDP.
relations-budget-pace = It rises by steps: rearming takes years, a war economy months.
relations-budget-fund = Extra taxes and debt pay { $extra } of GDP of this spending.
relations-budget-credit = Credit holds the spending: the budget reaches { $reach } of GDP.
# The neutral's grievance over the blockade (NB1)
relations-term-grievance = blockade grievance
relations-term-memory = memory of war
relations-term-agenda = government's agenda
relations-term-pretext = grudge for a demand without a casus belli
relations-term-rivalry = great power rivalry
relations-grudge = The others' grudge for demands without a casus belli
relations-casus-belli = Your casus belli against this country
relations-casus-belli-own = Your casus belli
relations-casus-belli-line = { $country }: { $cause }
relations-peace = Peace that holds off the AI's crises
relations-peace-in-force = { $country }: opens no crisis against you while the agreement holds.
relations-peace-until = { $country }: opens no crisis against you until { $month }.
relations-grievances = Blockade grievances
relations-grievance = { ART($neutral, caps: 1) } against { ART($against) }: { $value } ‰
relations-grievance-sunk = Merchant ships sunk by submarines this month: { $tonnes } t (+{ $added } ‰)
relations-grievance-note = A neutral whose trade with a blockaded country is cut builds a grievance against the blockader. Without a cut, it falls { $decay }% a month. A thousand per mille is a whole term of hostility.
relations-grievance-sunk-note = Submarines raiding an enemy's trade also sink the ships of the neutrals trading with it; each thousand tonnes sunk adds { $per } ‰ to the neutral's grievance against the raider.

# FN18: the revisionist movement the lost territory feeds.
relations-revisionism = Revisionism
relations-revisionism-value = { $support } support, pressure { $pressure }
relations-revisionism-cause = It grows while this holds: { $cause }.
relations-cause-at-least = { $measure } of at least { $limit }
relations-cause-at-most = { $measure } of at most { $limit }
relations-cause-and = {" "}and{" "}
relations-revisionism-grows = The cause holds: support grows every month.
relations-revisionism-held = Not growing now: the condition that fails is { $measure }.
# IA15 and FN21: the AI's drive to rearm.
relations-drive = Drive to rearm
relations-drive-player = Drive to rearm (if it were the AI's)
relations-drive-revisionism = Of which { $part } comes from revisionism.
relations-drive-rule = In January the AI asks for a stronger conscription law above { $up } and a weaker one below { $down }; from { $research } it puts new science into weapons.
relations-drive-war = At war the drive is at its maximum.
# FN17: the orders of ships and aircraft by the threat ratio.
relations-orders = Orders of ships and aircraft
relations-orders-detail = Share of the year's room that becomes ships and aircraft in January. The room over the needs is { $room } of GDP a year; over the peace ceiling of { $cap } of GDP, it gives a threat ratio of { $ratio }. At a full ratio the AI orders { $full } of the room.

# The memory of war.
relations-memory = Memory of war
relations-memory-line = Against { $against }: dead { $losses } ‰ · people under the enemy { $occupation } ‰
relations-memory-note = Those who lived the war remember its dead and the land held; the memory falls as that generation dies. The larger of the two weighs on hostility, and that of the occupation feeds revisionism. A thousand per mille is a whole memory.

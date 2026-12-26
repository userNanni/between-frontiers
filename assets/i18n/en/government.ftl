## Government window: budget, money and debt. Amounts in dollars at 1925 base prices.

gov-pct = { $value }%
gov-pct-under = under { $value }%
gov-pct-gdp-year = { $value }% of GDP/year
gov-no-economy = This country has no simulated economy.
gov-pending = Paused: changes take effect when time runs again.
gov-budget-basis = Yearly estimate in dollars at 1925 base prices (last week × 52). Hover over a value to see how it is worked out.
gov-gdp-with-colonies = The GDP behind the percentages is last year's, colonies included: { $gdp }.
gov-money-basis = Rates and inflation in % a year; indices with 1925 = 100. Hover over a value to see how it is worked out.

## Budget
gov-revenue = Revenue per year
gov-income-tax = Income tax
gov-tip-income-tax = The three classes' income tax, the lines below.
gov-indirect-tax = Tax on consumption
gov-cap-class = { $class } { $cap }
gov-tip-indirect =
    The taxation law in force caps the income tax: { $caps }.
    What the caps keep the rule from charging (the mean cut of the three classes) is charged on what people buy, up to { $ceiling }.
    Rate on consumption: { $rate }. Last week: { $week }.
gov-state-firms = State share of industry
gov-tip-state-firms =
    The state owns { $ownership } of industry; { $paid } of what that share earns goes to the treasury, by the ownership law in force. The profit of the state's own firms comes in whole.
    Last week: { $week }.
gov-customs = Customs revenue
gov-tip-customs =
    The tariff on every good bought abroad, partner by partner: each good's rate (the historical rule or the one the government fixed, plus the partner's points, under the agreements in force) times what was imported, at base prices, summed.
    Last week: { $week } × 52 = { $year } ({ $gdp } of GDP).
gov-revenue-total = Total revenue
gov-class-0 = Lower class
gov-class-1 = Middle class
gov-class-2 = Upper class
gov-class-0-members = peasants, farm labourers, workers, clergy and soldiers
gov-class-1-members = skilled workers, clerks, engineers, professionals and civil servants
gov-class-2-members = managers, capitalists and landowners
gov-tip-class-tax =
    { $people } people: { $members }.
    Income after tax: { $income } a year.
    Rate: { $rate }. Tax = income × rate ÷ (1 − rate) = { $tax }.
gov-tip-revenue =
    Revenue last week, every source: { $week } × 52 = { $year } ({ $gdp } of GDP).
    Quarter's average: { $avg } a year.
gov-spending = Spending per year
gov-spending-total = Total spending
gov-spend-0 = Payroll
gov-spend-1 = Purchases
gov-spend-2 = Schools, health, research
gov-spend-3 = Public works
gov-spend-4 = Interest
gov-spend-research = …of which research
gov-tip-payroll =
    { $workers } civil servants, clergy and soldiers, paid { $pay } of the country's average wage times their profession's weight.
    An obligation: paid even with the treasury in the red.
gov-tip-goods =
    What the state buys, at base prices: services 30%; transport 10%; paper 10%; medicine 10%; small arms 10%; ammunition 10%; warships 10%; artillery 5%; military aircraft 5%.
    This week's rule, per year: average revenue { $revenue } + the deficit the debt rule allows { $room } − payroll, schools and hospitals, works and interest { $committed } = { $planned }.
    At least 60% of the payroll: { $floor }. { $kept } of the plan is kept (cut with negative cash or interest above 10% of revenue) = { $total }.
gov-tip-services = The state buys everything schools, hospitals and laboratories produce; it becomes the pay of teachers, doctors and staff.
gov-tip-research = Laboratories: the treasury pays { $state } a year ({ $share } of the cost, by the ownership law) and the firms pay { $firms } out of their fund; { $gdp } in all. How much to research comes from the value industry adds and from state revenue times the weight of "Research" among public works.
gov-tip-works = Construction points paid to the public works in the queue as they arrive.
gov-tip-interest =
    Interest on debt held privately and abroad ({ $cost } a year on { $debt } of debt).
    The central bank's interest goes back to the treasury and is left out.
gov-to-governments = To other governments
gov-to-governments-tip = Interest and principal the treasury paid on the debts between governments (reparations and war debts). The creditors and the terms are in Debts between governments. Payments by treaty or occupation are not counted here: they are in Money and debt, in the external accounts.
gov-from-governments = From other governments
gov-from-governments-tip = Interest and principal other governments paid the treasury on the debts between governments (reparations and war debts). The debtors and the terms are in Debts between governments. Payments by treaty or occupation are not counted here: they are in Money and debt, in the external accounts.
gov-tip-yearly = Last week: { $week }; × 52 = { $year } ({ $gdp } of GDP).
gov-tip-spending = { $gdp } of GDP.
gov-balance = Balance
gov-of-gdp = { $gdp } of GDP
gov-amount-gdp = { $amount } · { $gdp } of GDP
gov-tip-deficit =
    Revenue { $revenue } − spending { $spending } = deficit of { $balance } ({ $gdp } of GDP).
    The treasury sells bonds to cover it; the central bank bought { $bank } of them.
gov-tip-surplus =
    Revenue { $revenue } − spending { $spending } = surplus of { $balance } ({ $gdp } of GDP).
    What passes the reserve becomes new public works.
gov-treasury = Treasury cash
gov-tip-treasury =
    Cash: { $cash }. Reserve: { $weeks } weeks of average revenue ({ $avg } a week) = { $reserve }.
    What passes the reserve becomes public works.
gov-issued = Bonds sold to the central bank
gov-tip-issued = New money the central bank lent the treasury by buying bonds, last week × 52. Only a subordinate bank does this.

gov-taxes = Income tax
gov-tax-rule = Historical rule
gov-tax-fixed = Set by the government
gov-tip-tax-rule =
    Rule for { $year }: { $base } × fiscal correction { $adjust } = { $rule }.
    The rule rises in a straight line from 1925 to 1975. Ceiling of { $max } per class.
gov-tax-adjust = Fiscal correction of the rule: × { $adjust } (rises when debt costs too much, falls when cash piles up).

gov-elsewhere = On other tabs
gov-elsewhere-works = Public works: { $n ->
    [0] nothing in the queue
    [1] 1 in the queue
   *[other] { $n } in the queue
}
gov-elsewhere-works-open = Open Works
gov-elsewhere-migration = Moving house within the country: { $law }
gov-elsewhere-migration-open = Open Laws

gov-cat-0 = Infrastructure ({ $share })
gov-cat-1 = Education ({ $share })
gov-cat-2 = Health ({ $share })
gov-cat-3 = Urban housing ({ $share })
gov-cat-4 = Research ({ $share })
gov-tip-priority =
    Weight { $weight } of { $sum } = { $share } of the money for new works (default: { $default }).
    In the queue: { $works } works of this kind, { $done } of their points delivered.
gov-works-stopped = Every weight at zero: no new public works.

gov-migration = Moving house within the country
gov-migration-both = It holds together with this group's law in force.
gov-migration-open = Free
gov-migration-restricted = Restricted
gov-migration-open-tip = Anyone may move to the city that pays best.
gov-migration-restricted-tip = Only 1/4 of the flow within a state and 1/10 between states get through.

## Money and debt
gov-prices = Prices and exchange
gov-inflation = Inflation
gov-tip-inflation-subordinate =
    Now { $now } a year; last year { $last }; expected { $expected }.
    With a subordinate bank, expectations follow the past and the world, and the { $target } target only a little.
    Money created beyond the rule: { $monetized } of GDP a year (each point adds 1.5 points of inflation).
gov-tip-inflation-autonomous =
    Now { $now } a year; last year { $last }; expected { $expected }.
    Autonomous bank: expectations stay anchored on the { $target } target.
    Money created beyond the rule: { $monetized } of GDP a year (each point adds 1.5 points of inflation).
gov-price-level = Price level (1925 = 100)
gov-tip-price-level =
    On January 1st: { $jan }.
    Currency reforms (three zeros cut): { $reforms }.
gov-exchange = Exchange rate (1925 = 100)
gov-tip-exchange =
    Local currency per reference unit: { $rate }. Purchasing-power parity: { $parity }.
    Real exchange rate = rate ÷ parity × 100 = { $real } (above 100: a cheap currency).
    The rate moves 1/26 a week toward parity, weakened by the risk premium.
gov-central-bank = Central bank
gov-policy-rate = Policy rate
gov-tip-rate-fixed = Set by the government at { $rate } a year.
gov-tip-rate-taylor =
    Taylor rule: real rate { $real } + inflation { $inflation } = neutral { $neutral };
    + half the inflation above the { $target } target: { $infl_term };
    + half the plants' utilization gap: { $gap_term };
    = { $rate } (floored at zero).
gov-regime = Regime in force
gov-regime-subordinate = Subordinate to the treasury
gov-regime-autonomous = Autonomous
gov-tip-regime-historical = Historical rule: subordinate until 1990, or until a stabilization plan after inflation above 200%.
gov-tip-regime-historical-since = Historical rule: autonomous since { $year }.
gov-tip-regime-cause-closed = Rule by cause: answers to the treasury. Turns autonomous on the gold standard, after inflation above 20% that falls, or after 12 years with most neighbours autonomous; never at war.
gov-tip-regime-cause-gold = Rule by cause: autonomous since { $year }, by the gold standard. Leaving gold gives it back to the treasury; so does a war.
gov-tip-regime-cause-inflation = Rule by cause: autonomous since { $year }, after high inflation. Only a war gives it back to the treasury.
gov-tip-regime-cause-region = Rule by cause: autonomous since { $year }, following the neighbours. Only a war gives it back to the treasury.
gov-tip-regime-autonomous = Chosen by the government: follows its rule and buys no new treasury bonds.
gov-tip-regime-subordinate = Chosen by the government: buys the bonds nobody else does.
gov-credit = Credit to banks
gov-tip-credit =
    Money the central bank created and lent to banks, which put it in the firms' investment pool: { $gdp } of GDP.
    It matters because it pays for plants and private works without drawing on household savings; withdrawn, investment falls.
gov-monetized = Money beyond the rule
gov-tip-monetized =
    Money the central bank created beyond its rule: treasury bonds it bought because nobody else would, or a rate set below the rule. Last year's average, in % of GDP.
    It matters because each point adds 1.5 points of inflation; bonds bought within the rule do not count here.
gov-bank-controls = Monetary policy
gov-bank-historical = Historical
gov-bank-by-cause = By cause
gov-bank-autonomous = Autonomous
gov-bank-subordinate = Subordinate
gov-rate-rule = Taylor rule
gov-rate-fixed = Fixed rate
gov-tip-rate-step = Half a point per click. Changing the rate fixes it; go back to the rule with the selector above.

gov-debt = Public debt by holder
gov-debt-home = At home
gov-debt-bank = Central bank
gov-debt-abroad = Abroad, local currency
gov-debt-fx = Abroad, in dollars
gov-tip-debt-home = The country's savers and banks: { $amount } ({ $gdp } of GDP, { $share } of the debt).
gov-tip-debt-bank = Bonds at the central bank: { $amount } ({ $gdp } of GDP, { $share } of the debt). Its interest goes back to the treasury.
gov-tip-debt-abroad = Foreigners, in the country's currency: { $amount } ({ $gdp } of GDP, { $share } of the debt). Inflation eats it.
gov-tip-debt-fx =
    In foreign currency: { $fx } in reference units × real exchange rate { $real } ÷ 100 = { $amount } ({ $gdp } of GDP, { $share } of the debt).
    It does not shrink with the country's inflation and grows when the currency loses value.
gov-debt-total = Total
gov-debt-total-value = { $amount } · { $gdp } of GDP
gov-tip-debt-total = The four holders against last year's GDP ({ $gdp_value }) = { $gdp }.
gov-debt-governments = Apart: to other governments
gov-debt-governments-tip = Reparations and war debts, made by treaty, outside the total above. The amount is at today's exchange rate; Debts between governments, which lists the creditors, shows it without the exchange rate. What is paid each year is in the Budget, under "To other governments".
gov-interest = Interest
gov-interest-paid = Interest paid per year
gov-tip-interest-paid =
    Last week: { $week } × 52.
    { $revenue } of revenue, { $gdp } of GDP.
gov-bond-rate = New bond, local currency
gov-tip-bond-rate = Half the central bank's rate + half the world rate corrected for the country's inflation, + the risk premium.
gov-fx-rate = New bond, in dollars
gov-tip-fx-rate = World rate + the risk premium.
gov-cost-local = Average cost of the stock, local
gov-cost-fx = Average cost of the stock, dollars
gov-tip-cost = The cost of old debt follows the market rate over about five years.
gov-defaults = Defaults
gov-defaults-count = Defaults so far
gov-tip-defaults = History the risk premium reads: { $history } (loses 10% a year; each default adds 1).
gov-foreign-credit = Foreign credit
gov-excluded-until = Closed until { $year }
gov-tip-excluded = After a default, the country sells no bonds abroad for three years.
gov-credit-open = Open
gov-tip-credit-open = Foreigners buy the country's bonds.
gov-foreign-assets = Bonds of other countries
gov-tip-foreign-assets = What the country's savers lent to other states.
gov-waiting = The accounts show once the first day has passed.
gov-no-player = No country to govern in this campaign.

gov-campaign = Adult literacy campaign
gov-campaign-offer = { $illiterate } adults aged 15 to 49 cannot read. A five-year campaign enrols { $enrolled } a year, and { $readers } of them keep reading for good. It costs { $cost } a year.
gov-campaign-running = Under way, { N($years, "year", "years") } left. At the last school year, { $taught } adults learned to read. It costs { $cost } a year.
gov-campaign-note = Half drop out, half of those who stay pass, and some forget without practice (Abadzi 2003). It takes effect at the next school year, in January.
gov-campaign-start = Start a campaign…
gov-campaign-stop = Stop the campaign…
gov-campaign-confirm-start = Start the campaign? It costs { $cost } a year for five years.
gov-campaign-confirm-stop = Stop the campaign? Those who learned keep reading.
gov-campaign-yes = Confirm
gov-campaign-no = Cancel
gov-external = External accounts
gov-external-year = External accounts of { $year }
gov-external-none = No full year of external accounts yet: the lines show in January.
gov-external-value = { $amount } · { $share } of GDP
gov-external-line = { $line }: { $amount }
gov-current-account = Current account
gov-financial-account = Financial account
gov-tip-current = What the country sold and bought abroad in the year, at base prices, plus income and transfers; positive, the country earned foreign currency.
gov-tip-financial = How the balance was paid: bonds sold or bought abroad, principal received or paid and direct investment; positive, capital came in.
gov-external-goods = Goods
gov-external-services = Services and finance within the customs union
gov-external-interest = Interest received less paid
gov-external-remittances = Profits of plants: those abroad sent home, less those here sent abroad
gov-external-transfers = Trade margins and payments between treasuries (treaty, occupation)
gov-external-bonds = Bonds sold less bought
gov-external-principal = Principal received less paid
gov-external-fdi = Direct investment in less out
gov-external-not-settled = Not settled in the year

## C2: private debt
gov-private-debt = Private debt
gov-private-debt-stock = Stock
gov-tip-private-debt-stock = What the banks lent the investment fund out of the idle savings, against last year's GDP ({ $gdp_value }). It grows with each week's lending and with the interest left unpaid; it falls with the principal paid. It is nominal: inflation erodes its real value and deflation raises it.
gov-private-debt-rate = Rate on the loans
gov-tip-private-debt-rate = The rate of the government's new bond plus the banks' premium ({ $premium }). Each loan is paid back in { N($weeks, "week", "weeks") }.
gov-private-debt-interest = Interest last week
gov-tip-private-debt-interest = What the fund paid in interest last week. It goes back to the savers, in proportion to their savings.
gov-private-debt-principal = Principal last week
gov-tip-private-debt-principal = The part of the stock the fund paid back last week: the stock over the term.
gov-private-debt-arrears = Unpaid last week
gov-tip-private-debt-arrears = The interest the fund could not pay last week, for lack of cash. It is added to the stock.

## Foreign capital and the brake (foreign_flow, capital_brake)
gov-foreign-capital = Foreign capital
gov-foreign-here = Foreign plants here
gov-foreign-here-value = { N($levels, "level", "levels") } · { $share } of all plants
gov-foreign-top = largest owner: { $country }, { N($levels, "level", "levels") }
gov-foreign-top-none = no foreign owner
gov-tip-foreign-here = Plant levels that funds of other countries paid for and own in this country's states, and their share of every level here. { N($owners, "owner country", "owner countries") }; { $top }. Building, paid from abroad: { N($building, "level", "levels") }. Earnings the owners keep here to build with: { $retained }.
gov-foreign-abroad = Our plants abroad
gov-foreign-abroad-value = { N($levels, "level", "levels") } in { N($hosts, "country", "countries") }
gov-tip-foreign-abroad = Levels this country's investment fund paid for and owns in other countries. Earnings kept abroad to build with: { $retained }.
gov-foreign-brake = Capital brake
gov-foreign-brake-value = { $state } · { $used } of the ceiling used
gov-tip-foreign-brake = On, a fund sends abroad at most { $abroad } of what it has left at home in a month, and a country takes at most { $inflow } of its GDP a year ({ $ceiling }); a host without room this month for one level of a kind gets none. Off, the wide caps apply. The bar compares the direct investment that came in during { $year } ({ $in }; out { $out }) with the year's ceiling; each month's use is not kept.
gov-tip-foreign-brake-gap = On, a country takes at most { $inflow } of its GDP a year ({ $ceiling }); a host without room this month for one level of a kind gets none. What leaves each fund follows the gap in return (line below), not the brake's cap. Off, the wide cap applies. The bar compares the direct investment that came in during { $year } ({ $in }; out { $out }) with the year's ceiling; each month's use is not kept.
gov-foreign-by-gap = Outflow by the gap in return
gov-foreign-by-gap-value = up to { $cap } of the free money a month
gov-tip-foreign-by-gap = The fund sends abroad a part of its free money before the works at home: { $cap } times g / (g + h), where g is how much the best site abroad earns above home and h the return at home. The wider the gap, the more leaves; with no gap, nothing. Never more than the cash the works at home did not spend.
gov-foreign-share-risk = Risk of the foreign share
gov-foreign-share-risk-value = +{ $premium } a year asked here
gov-tip-foreign-share-risk = The more of the country's plants are foreign, the more return a foreign fund asks to build here: the foreign share times { $slope } a year, added to the premium for past expropriations. It is the competition with the foreign plants already here and the political risk of a large foreign stake.
gov-foreign-takings = Past expropriations
gov-foreign-takings-value = +{ $premium } a year · last in { $year }
gov-tip-foreign-takings = Extra return a foreign fund asks to build here because the country has taken foreign plants without paying. In { $year } it took { $share } of the foreign capital in the country. The weight of each expropriation halves every { $half } years and adds to the risk of the foreign share.
gov-foreign-local-payout = Payout stays here
gov-tip-foreign-local-payout = On, of a foreign plant's profit the share a domestic plant pays its owners goes to this country's capitalists, and the foreign owner takes the rest.

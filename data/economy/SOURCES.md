# Economy catalogue: sources and licences

## `buildings.ron`, `capital_years`

Read with the switch `cost_by_building` (`docs/economy.pt-BR.md`, "O custo da obra por prédio").
Years of the value a building adds that a new level costs: **net stock ÷ value added × factor**.
United States; millions of current dollars.

- **Net stock**: fixed assets at current cost, without land or inventories. Source: U.S. Bureau of
  Economic Analysis, Fixed Assets Accounts, tables 3.1ESI (private, by industry), 2.1 (residential
  structures) and 7.1 (government).
- **Value added**: Source: U.S. Bureau of Economic Analysis, *GDP by Industry, Value Added
  1947–2017*, release of April 19, 2018 (`GDPbyInd_VA_1947-2017.xlsx`). It uses the same industries
  as the stock. The year is 1947, the first with detail, or 1963 where the industry only appears
  then. Farms and housing: National Income and Product Accounts, 1929.
- **Factor**: net stock leaves out what the plants have already lost, and a builder pays for a new
  one. **1.7 is this project's assumption, not a BEA figure**: straight-line wear, a life of 40
  years, growth of 2.5 % a year (1.85 for a life of 20 years, 1.61 for 60). Housing lasts longer:
  1.47, from BEA's own depreciation (1.6 % a year) and average age (23.8 years) in 1929.

"Own": the ratio of the trade itself. "Grouped": of a larger industry, alike for several buildings.
**"Borrowed" is this project's assumption**: the building has no source of its own and takes the
nearest industry's number. "Approximate": schools, a value inside a range.

| Buildings | Industry and year | Net stock | Value added | Net years | Factor | `capital_years` | Standing |
|---|---|---:|---:|---:|---:|---:|---|
| 13 crops, `vineyard`, `livestock_ranch`, `dairy_farm` | Farms, 1929 | 10,227 | 8,900 (NIPA) | 1.15 | 1.7 | 1.95 | grouped; no land; US farms stand for tropical crops |
| `forestry`, `fishery` | as farms |  |  | 1.15 | 1.7 | 1.95 | borrowed (assumption) |
| `oil_well`, `gas_field` | Oil and gas extraction, 1947 | 13,237 | 2,030 | 6.52 | 1.7 | 11.09 | own |
| 16 mines | Mining, except oil and gas, 1947 | 3,771 | 3,295 | 1.14 | 1.7 | 1.95 | grouped |
| `steel_mill`, `aluminium_smelter`, `copper_smelter`, `base_metal_smelter`, `ferroalloy_plant` | Primary metals, 1947 | 6,744 | 5,407 | 1.25 | 1.7 | 2.12 | grouped |
| `oil_refinery` | Petroleum and coal products, 1947 | 3,243 | 1,743 | 1.86 | 1.7 | 3.16 | own |
| `chemical_plant`, `fertilizer_plant`, `explosives_plant`, `pharmaceutical_plant` | Chemical products, 1947 | 5,108 | 3,724 | 1.37 | 1.7 | 2.33 | grouped |
| `rare_earth_refinery`, `nuclear_fuel_plant`, `weapon_core_plant`, `weapon_assembly_plant` | as chemicals |  |  | 1.37 | 1.7 | 2.33 | borrowed (assumption) |
| `synthetic_rubber_plant`, `plastics_plant` | Plastics and rubber products, 1947 | 853 | 1,766 | 0.48 | 1.7 | 0.82 | grouped; the wares, not the material |
| `cement_plant`, `glassworks` | Nonmetallic mineral products, 1947 | 2,743 | 2,025 | 1.35 | 1.7 | 2.30 | grouped |
| `textile_mill` | Textile mills and textile product mills, 1947 | 3,616 | 4,425 | 0.82 | 1.7 | 1.39 | own |
| `food_industry` | Food and beverage and tobacco products, 1947 | 9,570 | 11,082 | 0.86 | 1.7 | 1.47 | own |
| `furniture_workshop` | Furniture and related products, 1947 | 364 | 1,199 | 0.30 | 1.7 | 0.52 | own |
| `paper_mill` | Paper products, 1947 | 2,778 | 2,590 | 1.07 | 1.7 | 1.82 | own |
| `garment_factory` | Apparel and leather and allied products, 1947 | 585 | 4,144 | 0.14 | 1.7 | 0.24 | own |
| `tool_works` | Fabricated metal products, 1947 | 2,259 | 4,588 | 0.49 | 1.7 | 0.84 | grouped |
| `machinery_plant`, `engine_works` | Machinery, 1947 | 2,242 | 5,047 | 0.44 | 1.7 | 0.76 | grouped |
| `electrical_works`, `electronics_plant`, `appliance_factory` | Computer and electronic products + Electrical equipment, 1947 | 3,203 | 4,776 | 0.67 | 1.7 | 1.14 | grouped |
| `automobile_plant` | Motor vehicles, 1947 | 2,144 | 4,588 | 0.47 | 1.7 | 0.79 | own |
| `rolling_stock_works`, `shipyard`, `aircraft_plant` | Other transportation equipment, 1947 | 1,464 | 1,716 | 0.85 | 1.7 | 1.45 | grouped |
| `household_goods_factory`, `luxury_workshop` | Miscellaneous manufacturing, 1947 | 1,105 | 1,626 | 0.68 | 1.7 | 1.16 | borrowed (assumption) |
| `small_arms_factory`, `munitions_plant`, `artillery_foundry`, `armor_plant`, `naval_yard`, `military_aircraft_plant` | Manufacturing, 1947 | 49,855 | 63,540 | 0.78 | 1.7 | 1.33 | borrowed (assumption) |
| `power_plant` | Utilities, 1947 | 22,449 | 3,466 | 6.48 | 1.7 | 11.01 | grouped; electric power is 67 % of the stock |
| `telecom_exchange` | Broadcasting and telecommunications, 1963 | 36,518 | 14,173 | 2.58 | 1.7 | 4.38 | grouped |
| `railway` | Railroad transportation, 1963 | 66,627 | 7,997 | 8.33 | 1.7 | 14.16 | own; rail was already losing traffic, so it may be high for 1925 |
| `road_transport` | Truck transportation, 1963 | 4,396 | 6,317 | 0.70 | 1.7 | 1.18 | own; without the road, which is public |
| `port` | Water transportation + Other transportation and support activities, 1963 | 20,456 | 5,473 | 3.74 | 1.7 | 6.35 | grouped; includes ships |
| `trade_center` | Wholesale trade + Retail trade, 1947 | 17,126 | 38,783 | 0.44 | 1.7 | 0.75 | own; no inventories |
| `bank` | Federal Reserve banks + Credit intermediation, 1963 | 7,348 | 10,584 | 0.69 | 1.7 | 1.18 | own |
| `construction_sector` | Construction, 1947 | 2,929 | 8,920 | 0.33 | 1.7 | 0.56 | own |
| `urban_housing` | Residential structures (table 2.1), 1929 | 114,241 | 9,900 (NIPA) | 11.54 | 1.47 | 16.96 | own |
| `school`, `secondary_school`, `university` | Education, private (3.1ESI) + government (7.1), 1947 | 21,370 | 4,610 to 6,002 | 4.10 | 1.7 | 7.00 | approximate: 3.56 to 4.64 net, 6.05 to 7.89 new; see below |
| `hospital` | Hospitals + Nursing and residential care facilities, 1963 | 13,063 | 6,706 | 1.95 | 1.7 | 3.31 | grouped; private ones only |
| `laboratory` | Miscellaneous professional, scientific, and technical services, 1963 | 4,625 | 8,614 | 0.54 | 1.7 | 0.91 | borrowed (assumption) |

**Education.** Stock: 3,943 private and 17,427 government. Value added: 815 for private schools
(BEA) plus 3,795 of current expenditures of public elementary and secondary schools in 1947–48
(U.S. Bureau of the Census, *Historical Statistics of the United States, Colonial Times to 1970*,
series H 494, p. 373). Public higher education is not told apart from private: leaving it out gives
4.64 years, and counting all of higher education (1,392, series H 729, p. 384) gives 3.56. The file
uses 4.1, between the two.

`informal_trade` and `traditional_transport` have no number because nobody builds them;
`monument`, because it adds no value.

**Licences.** BEA: "Unless stated otherwise, the information posted on this website may be used or
reproduced without specific permission" (https://www.bea.gov/help/faq/147), and the workbook of
value added says its statistics "are not copyrighted". BEA does not endorse this project.
*Historical Statistics* (1975): "the tables and text in this volume may be reproduced at will",
except what a source marks as copyright; series H 494 and H 729 carry no such mark (pp. 362, 366).

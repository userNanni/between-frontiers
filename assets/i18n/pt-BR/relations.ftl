# Medidas de relações (painel do país)
relations-title = Poder e relações
relations-power = Poder (CINC)
relations-power-value = { $cinc } do mundo · { $rank }º
relations-role = Papel
relations-role-leading = potência líder
relations-role-great = grande potência
relations-role-rising = potência em ascensão
relations-role-declining = potência em declínio
relations-role-small = potência menor
relations-trend = Parcela do PIB mundial, mudança em 10 anos
relations-trend-short = ainda sem 10 anos de contas
relations-threat = Ameaça (do próprio poder)
relations-lost = Território perdido (do próprio povo)
relations-share-military_spending = Gasto militar
relations-share-military_personnel = Pessoal militar
relations-share-steel = Aço
relations-share-energy = Energia
relations-share-population = População
relations-share-urban_population = População urbana
relations-pair = { $a }–{ $b } { $hostility }: { $terms }
relations-pair-none = { $a }–{ $b }: sem motivo de hostilidade.
relations-term = { $term } { $points }
relations-most-hostile = Os mais hostis a você
relations-term-territory = território
relations-term-minority = minoria
relations-term-regime = regime
relations-term-causes = causas
relations-term-arms_race = corrida armamentista
relations-term-war = guerra
relations-term-trade = comércio
relations-term-agreement = acordo
relations-term-common_enemy = inimigo comum
relations-term-deterrence = dissuasão
relations-term-claim = reivindicação
# Orçamento militar da IA (chave ai_budget)
relations-budget = Meta militar da IA
relations-budget-player = Meta militar (se fosse a IA)
relations-budget-value = { $target } do PIB
relations-budget-detail = Bens militares sobre o PIB: agora { $now }, piso { $floor } (a manutenção das forças).
relations-budget-why-threat = Pela ameaça: o piso é a manutenção das forças, e a ameaça soma até { $cap } do PIB.
relations-budget-why-peace-ceiling = No teto de paz ({ $cap } acima do piso): a ameaça passa da que o leva inteiro.
relations-budget-why-no-forces = Sem tropa nem encomenda de tropa, não há o que armar.
relations-budget-why-support = Em guerra, o apoio de { $support } segura a meta abaixo do teto de guerra de { $cap }.
relations-budget-why-war-ceiling = Em guerra, no teto de guerra de { $cap } do PIB.
relations-budget-pace = Sobe aos poucos: rearmar leva anos, a economia de guerra meses.
relations-budget-fund = Impostos extras e dívida pagam { $extra } do PIB desse gasto.
relations-budget-credit = O crédito segura o gasto: { $reach } do PIB é o que o orçamento alcança.
# Agravo do neutro pelo bloqueio (NB1)
relations-term-grievance = agravo pelo bloqueio
relations-term-memory = memória da guerra
relations-term-agenda = agenda do governo
relations-term-pretext = rancor por exigência sem casus belli
relations-term-rivalry = rivalidade de grandes potências
relations-grudge = Rancor dos outros por exigências sem casus belli
relations-casus-belli = Seu casus belli contra este país
relations-casus-belli-own = Seus casus belli
relations-casus-belli-line = { $country }: { $cause }
relations-peace = Paz que segura as crises da IA
relations-peace-in-force = { $country }: não abre crise contra você enquanto o acordo vale.
relations-peace-until = { $country }: não abre crise contra você até { $month }.
relations-grievances = Agravos pelo bloqueio
relations-grievance = { $neutral } contra { ART($against) }: { $value } ‰
relations-grievance-sunk = Navios mercantes afundados pelos submarinos neste mês: { $tonnes } t (+{ $added } ‰)
relations-grievance-note = O neutro cujo comércio com um país bloqueado é cortado acumula agravo contra quem bloqueia. Sem corte, o agravo cai { $decay } % ao mês. Mil por mil dão um termo inteiro de hostilidade.
relations-grievance-sunk-note = Os submarinos que atacam o comércio de um inimigo afundam também navios dos neutros que comerciam com ele; cada mil toneladas afundadas somam { $per } ‰ ao agravo do neutro contra quem afunda.

# FN18: o movimento revisionista que o território perdido alimenta.
relations-revisionism = Revisionismo
relations-revisionism-value = { $support } de apoio, pressão { $pressure }
relations-revisionism-cause = Cresce enquanto valer: { $cause }.
relations-cause-at-least = { $measure } de pelo menos { $limit }
relations-cause-at-most = { $measure } de no máximo { $limit }
relations-cause-and = {" "}e{" "}
relations-revisionism-grows = A causa vale: o apoio cresce a cada mês.
relations-revisionism-held = Não cresce agora: a condição que falta é { $measure }.
# IA15 e FN21: o impulso de rearmar da IA.
relations-drive = Impulso de rearmar
relations-drive-player = Impulso de rearmar (se fosse a IA)
relations-drive-revisionism = Dos quais { $part } vêm do revisionismo.
relations-drive-rule = Em janeiro a IA pede lei de conscrição mais forte acima de { $up } e mais fraca abaixo de { $down }; a partir de { $research } põe a ciência nova em armas.
relations-drive-war = Em guerra o impulso é o máximo.
# FN17: as encomendas de navios e aviões pela razão de ameaça.
relations-orders = Encomenda de navios e aviões
relations-orders-detail = Parte da sobra do ano que vira navios e aviões em janeiro. A sobra sobre as necessidades é { $room } do PIB por ano; sobre o teto de paz de { $cap } do PIB, dá a razão de ameaça de { $ratio }. Com a razão cheia, a IA encomenda { $full } da sobra.

# A memória da guerra.
relations-memory = Memória da guerra
relations-memory-line = Contra { ART($against) }: mortos { $losses } ‰ · povo sob o inimigo { $occupation } ‰
relations-memory-note = Quem viveu a guerra lembra os mortos e a terra ocupada; a lembrança cai com as mortes dessa geração. A maior das duas pesa na hostilidade, e a da ocupação alimenta o revisionismo. Mil por mil dão uma memória inteira.

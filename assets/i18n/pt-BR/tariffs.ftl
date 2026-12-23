# Aba Comércio do governo: a tarifa por bem e por parceiro (docs/trade.pt-BR.md, seção 13).
gov-tab-trade = Comércio
cmd-gov-tab-trade = Governo: tarifa por bem e por parceiro
    .short = Comércio
tariff-mean = Tarifa média { $rate }
tariff-mean-tip = A tarifa média é a média simples dos bens à venda neste ano, cada bem com o mesmo peso, antes dos acordos.
tariff-revenue = Receita aduaneira { $amount }
tariff-revenue-would = Receita aduaneira que haveria { $amount }
tariff-off = A tarifa que conta está desligada nesta partida: a tabela pesa só na escolha entre fornecedores, e nada vai ao Tesouro.
tariff-law = Lei: { $law }
tariff-basis = Cada bem paga a regra histórica (a lei de comércio em vigor, a partir da tarifa de 1925) ou a tarifa que o governo fixou. Os pontos de um parceiro somam-se à tarifa de cada bem, e os acordos em vigor limitam o resultado. A IA segue a regra histórica.
tariff-total-tip = Receita aduaneira: a soma da coluna Receita/ano, a importação líquida da semana passada × 52 vezes a tarifa de cada bem.
tariff-total-collected = Recebido pela alfândega: { $amount } por ano (semana passada × 52), de todos os parceiros, com a troca de variedades e os acordos em vigor.
tariff-total-partners = Pelas compras de cada parceiro em { $year }: { $amount }, já dentro dos acordos em vigor.
tariff-total-partners-so-far = Pelas compras de cada parceiro em { $year } até agora: { $amount }, já dentro dos acordos em vigor.
tariff-line = Tarifa por bem, com importação e receita por ano a preços-base de 1925. Passe o cursor sobre um valor para ver o cálculo.
tariff-col-good = Bem
tariff-col-rule = Regra
tariff-col-rate = Tarifa
tariff-col-net-imports = Importação líquida/ano
tariff-col-imports = Importação/ano
tariff-imports-tip = Por bem: a importação líquida da semana passada (o que o país comprou de fora menos o que vendeu), × 52, a preços de base. Um bem que o país exporta mais do que importa mostra um traço. Por parceiro: o que se comprou dele no ano.
tariff-col-revenue = Receita/ano
tariff-revenue-col-tip = A tarifa do bem sobre a importação líquida da coluna ao lado: o que ela cobraria num ano. A receita no topo é a soma desta coluna.
tariff-range = { $low } a { $high }
tariff-fixed-count = { $n } de { $of } { $n ->
    [one] fixado
   *[other] fixados
}
tariff-group-apply = Aplicar ao grupo:
tariff-apply = Aplicar
tariff-back-to-rule = Voltar à regra
tariff-rate-limits = De 0 % a 200 %, de um em um ponto percentual.
tariff-partners = Por parceiro
tariff-partners-basis = Os { $n } maiores vendedores ao país em { $year }, a preços de base, mais os que têm ajuste e os escolhidos pelo nome.
tariff-partners-basis-so-far = Os { $n } maiores vendedores ao país em { $year } até agora (o primeiro ano ainda não fechou), mais os que têm ajuste e os escolhidos pelo nome.
tariff-partners-none = Ainda sem compras de outro país; escolha um pelo nome para ajustar a tarifa.
tariff-col-partner = Parceiro
tariff-col-agreement = Acordo em vigor
tariff-col-points = Ajuste
tariff-col-effective = Tarifa efetiva
tariff-agreement-none = nenhum
tariff-points = { $sign }{ $n } { $n ->
    [one] ponto
   *[other] pontos
}
tariff-points-none = sem ajuste
tariff-points-tip = Pontos sobre a tarifa de cada bem para este parceiro: positivos, uma sobretaxa; negativos, uma preferência. De −100 a +100 pontos. A tarifa efetiva é a média dos bens, já dentro dos acordos em vigor.
tariff-limit-cap = O acordo limita a tarifa a { $rate }: a sobretaxa acima disso não vale.
tariff-limit-union = A união aduaneira não cobra tarifa deste parceiro: a sobretaxa não vale.
tariff-breach-cap = Passar de { $rate } com { ART($partner) } ({ $points }) quebra a cláusula de tarifa do acordo em vigor: a sua reputação geral de honrar acordos cai, { ART($partner) } { V($partner, "ganha", "ganham") } uma causa contra você e a cláusula deixa de valer entre os dois. Um ponto de restauração é gravado antes.
tariff-breach-union = Cobrar tarifa { DE($partner) } ({ $points }) quebra a união aduaneira do acordo em vigor: a sua reputação geral de honrar acordos cai, { ART($partner) } { V($partner, "ganha", "ganham") } uma causa contra você e a união deixa de valer entre os dois. Um ponto de restauração é gravado antes.
tariff-breach-confirm = Quebrar a cláusula
tariff-breach-cancel = Cancelar

## Embargo (decisão CT6), nas Agendas
embargo-open = Embargo comercial ({ $n } em vigor)
embargo-title = Embargo comercial
embargo-basis = Uma decisão rara: o embargo fecha todo o comércio com um país, nos dois sentidos, enquanto durar. Escolha o país pelo nome; a decisão pede confirmação.
embargo-impose = Impor embargo
embargo-on = Embargo { A($country) }
embargo-explain = Embargo { A($country) }: o comércio entre os dois fecha nos dois sentidos a partir da próxima semana.
embargo-trade = No ano passado o país vendeu { $sold } { A($country) } e comprou { $bought } { $article ->
    [o] dele
    [a] dela
    [os] deles
    [as] delas
   *[other] de lá
}.
embargo-trade-so-far = Neste ano, até agora, o país vendeu { $sold } { A($country) } e comprou { $bought } { $article ->
    [o] dele
    [a] dela
    [os] deles
    [as] delas
   *[other] de lá
}.
embargo-lifted-slowly = Levantado, o comércio volta devagar (cerca de seis meses para refazer a rede).
embargo-restore-point = Um ponto de restauração é gravado antes.
embargo-already = O país já mantém embargo { A($country) }.
embargo-yes = Impor o embargo
embargo-no = Cancelar
embargo-sent = Ordem enviada: o embargo { A($country) } vale a partir da próxima semana.
embargo-lift-sent = Ordem enviada: o embargo { A($country) } cai na próxima semana.
embargo-in-force = Embargos em vigor ({ $n })
embargo-none = Nenhum embargo em vigor, nem do país nem contra ele.
embargo-by-us = Nosso embargo { A($country) }
embargo-on-us = Embargo { DE($country) } contra nós
embargo-on-us-note = Só quem impôs pode levantar; o comércio entre os dois segue fechado.
embargo-lift = Levantar…
embargo-lift-explain = Levantar o embargo { A($country) }: o comércio volta devagar, cerca de seis meses para refazer a rede.
embargo-lift-yes = Levantar
embargo-lift-no = Manter
